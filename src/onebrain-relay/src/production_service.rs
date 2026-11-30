//! Production outer-carrier authentication and relay-control serving.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use ku_core::foundation::ed25519_strict::verify_ed25519_strict;
use ku_core::foundation::NodeId;
use ku_net::vnext_reachability_crypto::{
    possession_challenge_digest, possession_proof_signing_bytes,
};
use onebrain_protocol::{
    connectivity_signing_bytes, decode_connectivity_signaling, decode_mailbox_delivery_receipt,
    decode_mailbox_deposit_request, decode_mailbox_pull_request, decode_relay_control,
    encode_connectivity_signaling, encode_mailbox_delivery_ack, encode_mailbox_pull_page,
    encode_mailbox_stored_receipt, encode_relay_control, ConnectivitySignalingV1,
    ConnectivitySignatureRoleV1, HostAddressV1, ReachabilityEndpointV1, ReflexiveObservationV1,
    RelayAssociationV1, RelayConnectRequestV1, RelayControlV1, RelayPossessionProofV1,
    RelayWireFrameV1, RelayWireKindV1, MAX_RELAY_MAILBOX_WIRE_PAYLOAD_BYTES,
    RELAY_STREAM_PREFACE_MAILBOX_V1, RELAY_STREAM_PREFACE_OUTER_CONTROL_V1,
};
use rand::rngs::OsRng;
use rand::RngCore;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tokio_rustls::server::TlsStream;

use crate::{
    principal_node_id, ActiveOuterAdmission, AssociationBinding, AuthenticatedOuterClient,
    DurableRelayState, MailboxStore, OuterClientAuthenticator, OuterConnectionLimiter,
    RelayDataPlane, RelayDataPlaneError, RelayGlobalBudget, ReservationDecision, ReservationStore,
    DEFAULT_MAX_GLOBAL_MAILBOX_BYTES, DEFAULT_MAX_MAILBOX_SLOTS,
};

const IO_DEADLINE: Duration = Duration::from_secs(5);
const OUTER_EXPORTER_LABEL: &[u8] = b"EXPORTER-OneBrain-Relay-V1";
const MAX_RELAY_CONNECT_SEQUENCE_SCOPES: usize = 65_536;

type RelayConnectSequenceScope = ([u8; 32], [u8; 32], [u8; 32], [u8; 32]);

struct RelayConnectReplayGuard {
    max_scopes: usize,
    last_by_scope: BTreeMap<RelayConnectSequenceScope, (u64, u64)>,
}

impl RelayConnectReplayGuard {
    fn new(max_scopes: usize) -> Result<Self, RelayDataPlaneError> {
        if max_scopes == 0 {
            return Err(RelayDataPlaneError::Capacity);
        }
        Ok(Self {
            max_scopes,
            last_by_scope: BTreeMap::new(),
        })
    }

    fn validate(
        &mut self,
        scope: RelayConnectSequenceScope,
        sequence: u64,
        expires_at: u64,
        now: u64,
    ) -> Result<(), RelayDataPlaneError> {
        if expires_at <= now || sequence == 0 {
            return Err(RelayDataPlaneError::InvalidAssociation);
        }
        if self
            .last_by_scope
            .get(&scope)
            .is_some_and(|(_, retained_until)| *retained_until <= now)
        {
            self.last_by_scope.remove(&scope);
        }
        if let Some((last_sequence, _)) = self.last_by_scope.get(&scope) {
            return match last_sequence.checked_add(1) {
                Some(expected) if sequence == expected => Ok(()),
                _ => Err(RelayDataPlaneError::InvalidAssociation),
            };
        }

        // The node-side allocator starts at one for each exact reservation
        // pair. A fresh reservation epoch must not inherit the cursor from a
        // previous pair owned by the same initiator.
        if sequence != 1 {
            return Err(RelayDataPlaneError::InvalidAssociation);
        }
        if self.last_by_scope.len() >= self.max_scopes {
            self.last_by_scope
                .retain(|_, (_, retained_until)| *retained_until > now);
        }
        if self.last_by_scope.len() >= self.max_scopes {
            return Err(RelayDataPlaneError::Capacity);
        }
        Ok(())
    }

    fn record(&mut self, scope: RelayConnectSequenceScope, sequence: u64, expires_at: u64) {
        let retained_until = self
            .last_by_scope
            .get(&scope)
            .map_or(expires_at, |(_, retained_until)| {
                (*retained_until).max(expires_at)
            });
        self.last_by_scope.insert(scope, (sequence, retained_until));
    }
}

/// Releases one outstanding outer-auth challenge when its handshake ends.
///
/// Dropped on every exit path of an authentication attempt, including I/O
/// errors, timeouts and future cancellation when the connection task is torn
/// down. After a successful authentication the challenge is already consumed,
/// so the cancel is a no-op.
struct PendingChallengeGuard<'a> {
    authenticator: &'a Mutex<OuterClientAuthenticator>,
    nonce: [u8; 32],
    binding: [u8; 32],
}

impl<'a> PendingChallengeGuard<'a> {
    fn new(
        authenticator: &'a Mutex<OuterClientAuthenticator>,
        nonce: [u8; 32],
        binding: [u8; 32],
    ) -> Self {
        Self {
            authenticator,
            nonce,
            binding,
        }
    }
}

impl Drop for PendingChallengeGuard<'_> {
    fn drop(&mut self) {
        let mut authenticator = match self.authenticator.lock() {
            Ok(value) => value,
            Err(poisoned) => poisoned.into_inner(),
        };
        authenticator.cancel_challenge(&self.nonce, &self.binding);
    }
}

pub struct RelayProductionService {
    relay_signer: SigningKey,
    authenticator: Mutex<OuterClientAuthenticator>,
    reservations: Mutex<ReservationStore>,
    mailbox: Mutex<MailboxStore>,
    connections: Mutex<BTreeMap<[u8; 32], ConnectedClient>>,
    connect_sequences: Mutex<RelayConnectReplayGuard>,
    reflexive_sequences: Mutex<BTreeMap<NodeId, u64>>,
    data_plane: Mutex<RelayDataPlane>,
    limiter: OuterConnectionLimiter,
}

#[derive(Clone)]
struct ConnectedClient {
    client: AuthenticatedOuterClient,
    outbound: mpsc::Sender<RelayWireFrameV1>,
}

impl RelayProductionService {
    pub fn new(
        signer: SigningKey,
        max_reservations: usize,
        max_per_target: usize,
        durable: Arc<DurableRelayState>,
    ) -> Result<Self, RelayDataPlaneError> {
        let authenticator = OuterClientAuthenticator::new_durable(signer.clone(), durable.clone());
        let reservations = ReservationStore::new_durable(
            signer.clone(),
            max_reservations,
            max_per_target,
            durable.clone(),
        )
        .map_err(|_| RelayDataPlaneError::InvalidAssociation)?;
        let mailbox = MailboxStore::new_durable(
            signer.clone(),
            DEFAULT_MAX_MAILBOX_SLOTS,
            DEFAULT_MAX_GLOBAL_MAILBOX_BYTES,
            durable,
        )
        .map_err(|_| RelayDataPlaneError::Capacity)?;
        Ok(Self {
            relay_signer: signer.clone(),
            authenticator: Mutex::new(authenticator),
            reservations: Mutex::new(reservations),
            mailbox: Mutex::new(mailbox),
            connections: Mutex::new(BTreeMap::new()),
            connect_sequences: Mutex::new(RelayConnectReplayGuard::new(
                MAX_RELAY_CONNECT_SEQUENCE_SCOPES,
            )?),
            reflexive_sequences: Mutex::new(BTreeMap::new()),
            data_plane: Mutex::new(RelayDataPlane::new(RelayGlobalBudget::standard())),
            limiter: OuterConnectionLimiter::standard(),
        })
    }

    pub async fn serve_quic_connection(
        &self,
        connection: quinn::Connection,
    ) -> Result<(), RelayDataPlaneError> {
        let pending = self.limiter.begin(connection.remote_address().ip(), 1)?;
        let mut binding = [0u8; 32];
        connection
            .export_keying_material(&mut binding, OUTER_EXPORTER_LABEL, &[])
            .map_err(|_| RelayDataPlaneError::IdentityMismatch)?;
        let (mut send, mut recv) = timeout(IO_DEADLINE, connection.accept_bi())
            .await
            .map_err(|_| RelayDataPlaneError::Expired)?
            .map_err(|_| RelayDataPlaneError::Closed)?;
        let mut preface = [0u8; 1];
        timeout(IO_DEADLINE, recv.read_exact(&mut preface))
            .await
            .map_err(|_| RelayDataPlaneError::Expired)?
            .map_err(|_| RelayDataPlaneError::Closed)?;
        if preface != [RELAY_STREAM_PREFACE_OUTER_CONTROL_V1]
            && preface != [RELAY_STREAM_PREFACE_MAILBOX_V1]
        {
            return Err(RelayDataPlaneError::InvalidEnvelope);
        }
        let (client, active) = self
            .authenticate_split(&mut send, &mut recv, binding, pending)
            .await?;
        let client = client.bind_observed_socket(connection.remote_address());
        let (outbound, mut outgoing) = mpsc::channel(64);
        self.register_connection(client.clone(), outbound)?;
        let result = self
            .control_loop_quic(&connection, &mut send, recv, &client, &mut outgoing, active)
            .await;
        self.unregister_connection(client.outer_connection_binding());
        result
    }

    pub async fn serve_tcp_connection(
        &self,
        mut stream: TlsStream<TcpStream>,
        peer: std::net::SocketAddr,
    ) -> Result<(), RelayDataPlaneError> {
        let pending = self.limiter.begin(peer.ip(), 1)?;
        let mut binding = [0u8; 32];
        stream
            .get_ref()
            .1
            .export_keying_material(&mut binding, OUTER_EXPORTER_LABEL, None)
            .map_err(|_| RelayDataPlaneError::IdentityMismatch)?;
        let (client, active) = self
            .authenticate_single(&mut stream, binding, pending)
            .await?;
        let client = client.bind_observed_socket(peer);
        let (outbound, mut outgoing) = mpsc::channel(64);
        self.register_connection(client.clone(), outbound)?;
        let (read, mut write) = tokio::io::split(stream);
        let result = self
            .control_loop_tcp(read, &mut write, &client, &mut outgoing, active)
            .await;
        self.unregister_connection(client.outer_connection_binding());
        result
    }

    async fn authenticate_split<W, R>(
        &self,
        send: &mut W,
        recv: &mut R,
        binding: [u8; 32],
        pending: crate::PendingOuterAdmission,
    ) -> Result<(AuthenticatedOuterClient, ActiveOuterAdmission), RelayDataPlaneError>
    where
        W: AsyncWrite + Unpin,
        R: AsyncRead + Unpin,
    {
        let (request_id, challenge) = self.issue_challenge(binding)?;
        let _challenge_guard =
            PendingChallengeGuard::new(&self.authenticator, challenge.challenge_nonce, binding);
        write_wire(
            send,
            &RelayWireFrameV1::new(
                RelayWireKindV1::Control,
                request_id,
                encode_relay_control(&RelayControlV1::OuterClientChallenge(challenge))
                    .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?,
            )
            .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?,
        )
        .await?;
        let hello = read_wire(recv).await?;
        let client = self.finish_authentication(hello, request_id, binding)?;
        write_wire(
            send,
            &RelayWireFrameV1::new(RelayWireKindV1::Authenticated, request_id, binding.to_vec())
                .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?,
        )
        .await?;
        Ok((client, pending.promote()?))
    }

    async fn authenticate_single<S>(
        &self,
        stream: &mut S,
        binding: [u8; 32],
        pending: crate::PendingOuterAdmission,
    ) -> Result<(AuthenticatedOuterClient, ActiveOuterAdmission), RelayDataPlaneError>
    where
        S: AsyncRead + AsyncWrite + Unpin,
    {
        let (request_id, challenge) = self.issue_challenge(binding)?;
        let _challenge_guard =
            PendingChallengeGuard::new(&self.authenticator, challenge.challenge_nonce, binding);
        write_wire(
            stream,
            &RelayWireFrameV1::new(
                RelayWireKindV1::Control,
                request_id,
                encode_relay_control(&RelayControlV1::OuterClientChallenge(challenge))
                    .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?,
            )
            .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?,
        )
        .await?;
        let hello = read_wire(stream).await?;
        let client = self.finish_authentication(hello, request_id, binding)?;
        write_wire(
            stream,
            &RelayWireFrameV1::new(RelayWireKindV1::Authenticated, request_id, binding.to_vec())
                .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?,
        )
        .await?;
        Ok((client, pending.promote()?))
    }

    fn issue_challenge(
        &self,
        binding: [u8; 32],
    ) -> Result<([u8; 16], onebrain_protocol::RelayOuterClientChallengeV1), RelayDataPlaneError>
    {
        let mut nonce = [0u8; 32];
        let mut request_id = [0u8; 16];
        OsRng.fill_bytes(&mut nonce);
        OsRng.fill_bytes(&mut request_id);
        let challenge = self
            .authenticator
            .lock()
            .map_err(|_| RelayDataPlaneError::Closed)?
            .issue_challenge(nonce, binding, unix_now()?)
            .map_err(|_| RelayDataPlaneError::IdentityMismatch)?;
        Ok((request_id, challenge))
    }

    fn finish_authentication(
        &self,
        frame: RelayWireFrameV1,
        request_id: [u8; 16],
        binding: [u8; 32],
    ) -> Result<AuthenticatedOuterClient, RelayDataPlaneError> {
        if frame.kind() != RelayWireKindV1::Control || frame.request_id() != request_id {
            return Err(RelayDataPlaneError::IdentityMismatch);
        }
        let hello = match decode_relay_control(frame.payload())
            .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?
        {
            RelayControlV1::OuterClientHello(value) => value,
            _ => return Err(RelayDataPlaneError::IdentityMismatch),
        };
        self.authenticator
            .lock()
            .map_err(|_| RelayDataPlaneError::Closed)?
            .authenticate(hello, binding, unix_now()?)
            .map_err(|_| RelayDataPlaneError::IdentityMismatch)
    }

    async fn control_loop_quic<W, R>(
        &self,
        connection: &quinn::Connection,
        send: &mut W,
        recv: R,
        client: &AuthenticatedOuterClient,
        outgoing: &mut mpsc::Receiver<RelayWireFrameV1>,
        _active: ActiveOuterAdmission,
    ) -> Result<(), RelayDataPlaneError>
    where
        W: AsyncWrite + Unpin,
        R: AsyncRead + Unpin + Send + 'static,
    {
        let (incoming_tx, mut incoming_rx) = mpsc::channel(64);
        tokio::spawn(read_wire_loop(recv, incoming_tx));
        loop {
            tokio::select! {
                request = incoming_rx.recv() => {
                    let request = request.ok_or(RelayDataPlaneError::Closed)??;
                    if let Some(response) = self.handle_frame(request, client).await? {
                        write_wire(send, &response).await?;
                    }
                }
                datagram = connection.read_datagram() => {
                    let datagram = datagram.map_err(|_| RelayDataPlaneError::Closed)?.to_vec();
                    self.forward_opaque(client, datagram).await?;
                }
                frame = outgoing.recv() => {
                    let frame = frame.ok_or(RelayDataPlaneError::Closed)?;
                    if frame.kind() == RelayWireKindV1::OpaqueDatagram {
                        connection.send_datagram(frame.payload().to_vec().into())
                            .map_err(|_| RelayDataPlaneError::Closed)?;
                    } else {
                        write_wire(send, &frame).await?;
                    }
                }
            }
        }
    }

    async fn control_loop_tcp<R, W>(
        &self,
        read: R,
        write: &mut W,
        client: &AuthenticatedOuterClient,
        outgoing: &mut mpsc::Receiver<RelayWireFrameV1>,
        _active: ActiveOuterAdmission,
    ) -> Result<(), RelayDataPlaneError>
    where
        R: AsyncRead + Unpin + Send + 'static,
        W: AsyncWrite + Unpin,
    {
        let (incoming_tx, mut incoming_rx) = mpsc::channel(64);
        tokio::spawn(read_wire_loop(read, incoming_tx));
        loop {
            tokio::select! {
                request = incoming_rx.recv() => {
                    let request = request.ok_or(RelayDataPlaneError::Closed)??;
                    if request.kind() == RelayWireKindV1::OpaqueDatagram {
                        self.forward_opaque(client, request.payload().to_vec()).await?;
                    } else if let Some(response) = self.handle_frame(request, client).await? {
                        write_wire(write, &response).await?;
                    }
                }
                frame = outgoing.recv() => {
                    write_wire(write, &frame.ok_or(RelayDataPlaneError::Closed)?).await?;
                }
            }
        }
    }

    fn register_connection(
        &self,
        client: AuthenticatedOuterClient,
        outbound: mpsc::Sender<RelayWireFrameV1>,
    ) -> Result<(), RelayDataPlaneError> {
        let mut connections = self
            .connections
            .lock()
            .map_err(|_| RelayDataPlaneError::Closed)?;
        let binding = client.outer_connection_binding();
        if connections.contains_key(&binding) {
            return Err(RelayDataPlaneError::DuplicateAssociation);
        }
        connections.insert(binding, ConnectedClient { client, outbound });
        Ok(())
    }

    fn unregister_connection(&self, binding: [u8; 32]) {
        if let Ok(mut connections) = self.connections.lock() {
            connections.remove(&binding);
        }
        if let Ok(mut reservations) = self.reservations.lock() {
            reservations.release_connection(binding);
        }
        if let Ok(mut data_plane) = self.data_plane.lock() {
            data_plane.release_connection(binding);
        }
    }

    async fn handle_frame(
        &self,
        request: RelayWireFrameV1,
        client: &AuthenticatedOuterClient,
    ) -> Result<Option<RelayWireFrameV1>, RelayDataPlaneError> {
        match request.kind() {
            RelayWireKindV1::Control => self.handle_control(request, client).map(Some),
            RelayWireKindV1::ConnectRequest => self.handle_connect(request, client).await.map(Some),
            RelayWireKindV1::ReflexiveObservation => {
                self.handle_reflexive_observation(request, client).map(Some)
            }
            RelayWireKindV1::OpaqueDatagram => {
                self.forward_opaque(client, request.payload().to_vec())
                    .await?;
                Ok(None)
            }
            RelayWireKindV1::MailboxDeposit => {
                self.handle_mailbox_deposit(request, client).map(Some)
            }
            RelayWireKindV1::MailboxPullRequest => {
                self.handle_mailbox_pull(request, client).map(Some)
            }
            RelayWireKindV1::MailboxDeliveryReceipt => {
                self.handle_mailbox_delivery_ack(request, client).map(Some)
            }
            _ => Err(RelayDataPlaneError::InvalidEnvelope),
        }
    }

    fn handle_mailbox_deposit(
        &self,
        frame: RelayWireFrameV1,
        client: &AuthenticatedOuterClient,
    ) -> Result<RelayWireFrameV1, RelayDataPlaneError> {
        let now = unix_now()?;
        if client.expires_at().saturating_add(30) < now {
            return Err(RelayDataPlaneError::Expired);
        }
        let req = decode_mailbox_deposit_request(frame.payload())
            .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?;
        let receipt = self
            .mailbox
            .lock()
            .map_err(|_| RelayDataPlaneError::Closed)?
            .deposit(req, now)
            .map_err(|_| RelayDataPlaneError::Capacity)?;
        let payload = encode_mailbox_stored_receipt(&receipt)
            .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?;
        RelayWireFrameV1::new(
            RelayWireKindV1::MailboxStoredReceipt,
            frame.request_id(),
            payload,
        )
        .map_err(|_| RelayDataPlaneError::InvalidEnvelope)
    }

    fn handle_mailbox_pull(
        &self,
        frame: RelayWireFrameV1,
        client: &AuthenticatedOuterClient,
    ) -> Result<RelayWireFrameV1, RelayDataPlaneError> {
        let now = unix_now()?;
        if client.expires_at().saturating_add(30) < now {
            return Err(RelayDataPlaneError::Expired);
        }
        let req = decode_mailbox_pull_request(frame.payload())
            .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?;
        let page = self
            .mailbox
            .lock()
            .map_err(|_| RelayDataPlaneError::Closed)?
            .pull(req, now)
            .map_err(|_| RelayDataPlaneError::IdentityMismatch)?;
        let payload =
            encode_mailbox_pull_page(&page).map_err(|_| RelayDataPlaneError::InvalidEnvelope)?;
        RelayWireFrameV1::new(
            RelayWireKindV1::MailboxPullPage,
            frame.request_id(),
            payload,
        )
        .map_err(|_| RelayDataPlaneError::InvalidEnvelope)
    }

    fn handle_mailbox_delivery_ack(
        &self,
        frame: RelayWireFrameV1,
        client: &AuthenticatedOuterClient,
    ) -> Result<RelayWireFrameV1, RelayDataPlaneError> {
        let now = unix_now()?;
        if client.expires_at().saturating_add(30) < now {
            return Err(RelayDataPlaneError::Expired);
        }
        let receipt = decode_mailbox_delivery_receipt(frame.payload())
            .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?;
        let ack = self
            .mailbox
            .lock()
            .map_err(|_| RelayDataPlaneError::Closed)?
            .acknowledge_delivery(receipt, now)
            .map_err(|_| RelayDataPlaneError::IdentityMismatch)?;
        let payload =
            encode_mailbox_delivery_ack(&ack).map_err(|_| RelayDataPlaneError::InvalidEnvelope)?;
        RelayWireFrameV1::new(
            RelayWireKindV1::MailboxDeliveryReceipt,
            frame.request_id(),
            payload,
        )
        .map_err(|_| RelayDataPlaneError::InvalidEnvelope)
    }

    fn handle_reflexive_observation(
        &self,
        frame: RelayWireFrameV1,
        client: &AuthenticatedOuterClient,
    ) -> Result<RelayWireFrameV1, RelayDataPlaneError> {
        if frame.payload().len() != 40 {
            return Err(RelayDataPlaneError::InvalidEnvelope);
        }
        let reservation_id: [u8; 32] = frame.payload()[..32]
            .try_into()
            .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?;
        let network_epoch = u64::from_be_bytes(
            frame.payload()[32..]
                .try_into()
                .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?,
        );
        if network_epoch == 0 {
            return Err(RelayDataPlaneError::InvalidEnvelope);
        }
        let reservation = self
            .reservations
            .lock()
            .map_err(|_| RelayDataPlaneError::Closed)?
            .get(reservation_id)
            .cloned()
            .ok_or(RelayDataPlaneError::InvalidAssociation)?;
        if reservation.canonical.target_node_id != client.client_node_id()
            || reservation.bound_outer_connection != client.outer_connection_binding()
        {
            return Err(RelayDataPlaneError::ConnectionMismatch);
        }
        let observed = client
            .observed_socket()
            .ok_or(RelayDataPlaneError::ConnectionMismatch)?;
        if observed.port() == 0 {
            return Err(RelayDataPlaneError::InvalidEnvelope);
        }
        let now = unix_now()?;
        let mut sequences = self
            .reflexive_sequences
            .lock()
            .map_err(|_| RelayDataPlaneError::Closed)?;
        let sequence = sequences
            .get(&client.client_node_id())
            .copied()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(RelayDataPlaneError::Capacity)?;
        let host = match observed.ip() {
            std::net::IpAddr::V4(value) => HostAddressV1::Ipv4(value.octets()),
            std::net::IpAddr::V6(value) => HostAddressV1::Ipv6(value.octets()),
        };
        let mut value = ReflexiveObservationV1 {
            format: 1,
            relay_node_id: principal_node_id(self.relay_signer.verifying_key().as_bytes()),
            target_node_id: client.client_node_id(),
            reservation_id,
            observed_endpoint: ReachabilityEndpointV1 {
                host,
                port: observed.port(),
            },
            network_epoch,
            sequence,
            issued_at: now,
            expires_at: now.saturating_add(30).min(reservation.canonical.expires_at),
            relay_signature: [0; 64],
        };
        if value.expires_at <= now {
            return Err(RelayDataPlaneError::Expired);
        }
        value.relay_signature = self
            .relay_signer
            .sign(
                &connectivity_signing_bytes(
                    &ConnectivitySignalingV1::ReflexiveObservation(value.clone()),
                    ConnectivitySignatureRoleV1::ReflexiveRelay,
                )
                .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?,
            )
            .to_bytes();
        sequences.insert(client.client_node_id(), sequence);
        let payload =
            encode_connectivity_signaling(&ConnectivitySignalingV1::ReflexiveObservation(value))
                .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?;
        RelayWireFrameV1::new(
            RelayWireKindV1::ReflexiveObservation,
            frame.request_id(),
            payload,
        )
        .map_err(|_| RelayDataPlaneError::InvalidEnvelope)
    }

    async fn handle_connect(
        &self,
        frame: RelayWireFrameV1,
        initiator: &AuthenticatedOuterClient,
    ) -> Result<RelayWireFrameV1, RelayDataPlaneError> {
        let request = match decode_connectivity_signaling(frame.payload())
            .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?
        {
            ConnectivitySignalingV1::RelayConnectRequest(value) => value,
            _ => return Err(RelayDataPlaneError::InvalidEnvelope),
        };
        let now = unix_now()?;
        self.validate_connect_request(&request, initiator, now)?;

        let (initiator_reservation, target_reservation) = {
            let reservations = self
                .reservations
                .lock()
                .map_err(|_| RelayDataPlaneError::Closed)?;
            (
                reservations
                    .get(request.initiator_reservation_id)
                    .cloned()
                    .ok_or(RelayDataPlaneError::InvalidAssociation)?,
                reservations
                    .get(request.target_reservation_id)
                    .cloned()
                    .ok_or(RelayDataPlaneError::InvalidAssociation)?,
            )
        };
        if initiator_reservation.canonical.target_node_id != request.initiator_node_id
            || initiator_reservation.bound_outer_connection != initiator.outer_connection_binding()
            || target_reservation.canonical.target_node_id != request.target_node_id
        {
            return Err(RelayDataPlaneError::ConnectionMismatch);
        }
        let target = self
            .connections
            .lock()
            .map_err(|_| RelayDataPlaneError::Closed)?
            .get(&target_reservation.bound_outer_connection)
            .cloned()
            .ok_or(RelayDataPlaneError::Closed)?;
        if target.client.client_node_id() != request.target_node_id {
            return Err(RelayDataPlaneError::IdentityMismatch);
        }

        let expires_at = request
            .expires_at
            .min(initiator_reservation.canonical.expires_at)
            .min(target_reservation.canonical.expires_at)
            .min(initiator.expires_at())
            .min(target.client.expires_at());
        if expires_at <= now {
            return Err(RelayDataPlaneError::Expired);
        }
        let sequence_scope = (
            *request.initiator_node_id.as_bytes(),
            *request.target_node_id.as_bytes(),
            request.initiator_reservation_id,
            request.target_reservation_id,
        );
        // Keep replay validation, association registration, and cursor commit
        // in one critical section. Concurrent requests for the same exact
        // reservation scope cannot both validate against the same cursor.
        let mut connect_sequences = self
            .connect_sequences
            .lock()
            .map_err(|_| RelayDataPlaneError::Closed)?;
        connect_sequences.validate(sequence_scope, request.sequence, expires_at, now)?;
        let mut association_id = [0u8; 32];
        OsRng.fill_bytes(&mut association_id);
        let mut association = RelayAssociationV1 {
            format: 1,
            relay_node_id: principal_node_id(self.relay_signer.verifying_key().as_bytes()),
            initiator_node_id: request.initiator_node_id,
            target_node_id: request.target_node_id,
            initiator_reservation_id: request.initiator_reservation_id,
            target_reservation_id: request.target_reservation_id,
            association_id,
            issued_at: now,
            expires_at,
            relay_signature: [0; 64],
        };
        association.relay_signature = self
            .relay_signer
            .sign(
                &connectivity_signing_bytes(
                    &ConnectivitySignalingV1::RelayAssociation(association.clone()),
                    ConnectivitySignatureRoleV1::RelayAssociationRelay,
                )
                .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?,
            )
            .to_bytes();
        self.data_plane
            .lock()
            .map_err(|_| RelayDataPlaneError::Closed)?
            .register(AssociationBinding::new(
                association_id,
                request.initiator_reservation_id,
                request.target_reservation_id,
                initiator.outer_connection_binding(),
                target.client.outer_connection_binding(),
                expires_at,
            )?)?;
        connect_sequences.record(sequence_scope, request.sequence, expires_at);
        let request_notification = RelayWireFrameV1::new(
            RelayWireKindV1::ConnectRequest,
            frame.request_id(),
            frame.payload().to_vec(),
        )
        .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?;
        let payload =
            encode_connectivity_signaling(&ConnectivitySignalingV1::RelayAssociation(association))
                .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?;
        let notification = RelayWireFrameV1::new(
            RelayWireKindV1::Association,
            frame.request_id(),
            payload.clone(),
        )
        .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?;
        // The target must independently validate the exact signed connect
        // request before it can admit the following relay association. The
        // relay forwards both canonical objects; it does not become peer
        // identity authority by creating the association.
        target
            .outbound
            .try_send(request_notification)
            .map_err(|_| RelayDataPlaneError::Capacity)?;
        target
            .outbound
            .try_send(notification)
            .map_err(|_| RelayDataPlaneError::Capacity)?;
        RelayWireFrameV1::new(RelayWireKindV1::Association, frame.request_id(), payload)
            .map_err(|_| RelayDataPlaneError::InvalidEnvelope)
    }

    fn validate_connect_request(
        &self,
        request: &RelayConnectRequestV1,
        initiator: &AuthenticatedOuterClient,
        now: u64,
    ) -> Result<(), RelayDataPlaneError> {
        if request.format != 1
            || request.initiator_node_id != initiator.client_node_id()
            || request.target_node_id == request.initiator_node_id
            || request.issued_at > now.saturating_add(30)
            || request.expires_at.saturating_add(30) < now
            || request.sequence == 0
        {
            return Err(RelayDataPlaneError::InvalidAssociation);
        }
        let signature = Signature::from_bytes(&request.initiator_signature);
        let key = VerifyingKey::from_bytes(&initiator.client_public_key())
            .map_err(|_| RelayDataPlaneError::IdentityMismatch)?;
        verify_ed25519_strict(
            &key,
            &connectivity_signing_bytes(
                &ConnectivitySignalingV1::RelayConnectRequest(request.clone()),
                ConnectivitySignatureRoleV1::RelayConnectInitiator,
            )
            .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?,
            &signature,
        )
        .map_err(|_| RelayDataPlaneError::IdentityMismatch)
    }

    async fn forward_opaque(
        &self,
        sender: &AuthenticatedOuterClient,
        payload: Vec<u8>,
    ) -> Result<(), RelayDataPlaneError> {
        let delivered = self
            .data_plane
            .lock()
            .map_err(|_| RelayDataPlaneError::Closed)?
            .accept_fragment(sender.outer_connection_binding(), &payload, unix_now()?)?;
        let Some(delivered) = delivered else {
            return Ok(());
        };
        let target = self
            .connections
            .lock()
            .map_err(|_| RelayDataPlaneError::Closed)?
            .get(&delivered.recipient_connection())
            .cloned()
            .ok_or(RelayDataPlaneError::Closed)?;
        // Preserve the association authority across the shared outer carrier.
        // A client may have several simultaneous inner sessions over one
        // reservation, so delivering only the opaque inner bytes would make
        // safe client-side demultiplexing impossible.
        let mut payload = Vec::with_capacity(32 + delivered.payload().len());
        payload.extend_from_slice(&delivered.association_id());
        payload.extend_from_slice(delivered.payload());
        let frame = RelayWireFrameV1::new(RelayWireKindV1::OpaqueDatagram, [1; 16], payload)
            .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?;
        target
            .outbound
            .try_send(frame)
            .map_err(|_| RelayDataPlaneError::Capacity)
    }

    fn handle_control(
        &self,
        request: RelayWireFrameV1,
        client: &AuthenticatedOuterClient,
    ) -> Result<RelayWireFrameV1, RelayDataPlaneError> {
        if request.kind() != RelayWireKindV1::Control {
            return Err(RelayDataPlaneError::InvalidEnvelope);
        }
        let control = decode_relay_control(request.payload())
            .map_err(|_| RelayDataPlaneError::InvalidEnvelope)?;
        let now = unix_now()?;
        let response = match control {
            RelayControlV1::Reserve(value) => {
                match self
                    .reservations
                    .lock()
                    .map_err(|_| RelayDataPlaneError::Closed)?
                    .reserve(value, client, now)
                    .map_err(|_| RelayDataPlaneError::InvalidAssociation)?
                {
                    ReservationDecision::Granted(value) => RelayControlV1::Granted(value),
                    ReservationDecision::Denied(value) => RelayControlV1::Denied(value),
                }
            }
            RelayControlV1::Keepalive(value) => {
                self.reservations
                    .lock()
                    .map_err(|_| RelayDataPlaneError::Closed)?
                    .keepalive(value.clone(), client, now)
                    .map_err(|_| RelayDataPlaneError::InvalidAssociation)?;
                RelayControlV1::Keepalive(value)
            }
            RelayControlV1::Revoke(value) => {
                self.reservations
                    .lock()
                    .map_err(|_| RelayDataPlaneError::Closed)?
                    .revoke(value.clone(), client, now)
                    .map_err(|_| RelayDataPlaneError::InvalidAssociation)?;
                RelayControlV1::Revoke(value)
            }
            RelayControlV1::PossessionChallenge(value) => {
                if value.relay_node_id
                    != principal_node_id(self.relay_signer.verifying_key().as_bytes())
                    || value.issued_at > now.saturating_add(30)
                    || value.expires_at.saturating_add(30) < now
                {
                    return Err(RelayDataPlaneError::IdentityMismatch);
                }
                let binding = client.outer_connection_binding();
                let mut proof = RelayPossessionProofV1 {
                    challenge_digest: possession_challenge_digest(&value),
                    connection_binding_digest: binding,
                    signature: [0; 64],
                };
                proof.signature = self
                    .relay_signer
                    .sign(&possession_proof_signing_bytes(&value, binding))
                    .to_bytes();
                RelayControlV1::PossessionProof(proof)
            }
            _ => return Err(RelayDataPlaneError::InvalidEnvelope),
        };
        RelayWireFrameV1::new(
            RelayWireKindV1::Control,
            request.request_id(),
            encode_relay_control(&response).map_err(|_| RelayDataPlaneError::InvalidEnvelope)?,
        )
        .map_err(|_| RelayDataPlaneError::InvalidEnvelope)
    }
}

async fn write_wire<W>(stream: &mut W, frame: &RelayWireFrameV1) -> Result<(), RelayDataPlaneError>
where
    W: AsyncWrite + Unpin,
{
    let bytes = frame.encode();
    let length = u32::try_from(bytes.len()).map_err(|_| RelayDataPlaneError::Oversize)?;
    timeout(IO_DEADLINE, async {
        stream.write_all(&length.to_be_bytes()).await?;
        stream.write_all(&bytes).await?;
        stream.flush().await
    })
    .await
    .map_err(|_| RelayDataPlaneError::Expired)?
    .map_err(|_| RelayDataPlaneError::Closed)
}

async fn read_wire<R>(stream: &mut R) -> Result<RelayWireFrameV1, RelayDataPlaneError>
where
    R: AsyncRead + Unpin,
{
    let mut prefix = [0u8; 4];
    timeout(IO_DEADLINE, stream.read_exact(&mut prefix))
        .await
        .map_err(|_| RelayDataPlaneError::Expired)?
        .map_err(|_| RelayDataPlaneError::Closed)?;
    let length = u32::from_be_bytes(prefix) as usize;
    if length == 0 || length > MAX_RELAY_MAILBOX_WIRE_PAYLOAD_BYTES + 26 {
        return Err(RelayDataPlaneError::Oversize);
    }
    let mut bytes = vec![0; length];
    timeout(IO_DEADLINE, stream.read_exact(&mut bytes))
        .await
        .map_err(|_| RelayDataPlaneError::Expired)?
        .map_err(|_| RelayDataPlaneError::Closed)?;
    RelayWireFrameV1::decode(&bytes).map_err(|_| RelayDataPlaneError::InvalidEnvelope)
}

async fn read_wire_loop<R>(
    mut stream: R,
    sender: mpsc::Sender<Result<RelayWireFrameV1, RelayDataPlaneError>>,
) where
    R: AsyncRead + Unpin,
{
    loop {
        // An authenticated outer carrier is intentionally long-lived.  The
        // regular `read_wire` deadline is appropriate while authenticating a
        // new peer, but applying it while waiting for the next control frame
        // tears down healthy reservations whenever the carrier is idle for
        // five seconds.  Wait indefinitely for a new frame prefix and retain
        // the bounded deadline only after a peer has announced a payload.
        let frame = read_persistent_wire(&mut stream).await;
        let stop = frame.is_err();
        if sender.send(frame).await.is_err() || stop {
            break;
        }
    }
}

async fn read_persistent_wire<R>(stream: &mut R) -> Result<RelayWireFrameV1, RelayDataPlaneError>
where
    R: AsyncRead + Unpin,
{
    let mut prefix = [0u8; 4];
    stream
        .read_exact(&mut prefix)
        .await
        .map_err(|_| RelayDataPlaneError::Closed)?;
    let length = u32::from_be_bytes(prefix) as usize;
    if length == 0 || length > MAX_RELAY_MAILBOX_WIRE_PAYLOAD_BYTES + 26 {
        return Err(RelayDataPlaneError::Oversize);
    }
    let mut bytes = vec![0; length];
    timeout(IO_DEADLINE, stream.read_exact(&mut bytes))
        .await
        .map_err(|_| RelayDataPlaneError::Expired)?
        .map_err(|_| RelayDataPlaneError::Closed)?;
    RelayWireFrameV1::decode(&bytes).map_err(|_| RelayDataPlaneError::InvalidEnvelope)
}

fn unix_now() -> Result<u64, RelayDataPlaneError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_secs())
        .map_err(|_| RelayDataPlaneError::Expired)
}

#[cfg(test)]
mod tests {
    use super::*;
    use onebrain_protocol::{
        reachability_signing_bytes, relay_control_signing_bytes, ReachabilityObjectV1,
        ReachabilitySignatureRoleV1, RelayControlSignatureRoleV1, RelayOuterClientHelloV1,
        RelayReservationV1, RelayReserveRequestV1, RelayTransportV1,
    };

    fn authenticated_client_for_test(
        relay_key: &SigningKey,
        client_key: &SigningKey,
        binding: [u8; 32],
        nonce: [u8; 32],
    ) -> AuthenticatedOuterClient {
        let mut authenticator = OuterClientAuthenticator::new(relay_key.clone());
        authenticator.issue_challenge(nonce, binding, 100).unwrap();
        let mut hello = RelayOuterClientHelloV1 {
            format: 1,
            relay_node_id: principal_node_id(relay_key.verifying_key().as_bytes()),
            client_node_id: principal_node_id(client_key.verifying_key().as_bytes()),
            client_public_key: *client_key.verifying_key().as_bytes(),
            challenge_nonce: nonce,
            outer_connection_binding: binding,
            issued_at: 100,
            expires_at: 130,
            client_signature: [0; 64],
        };
        hello.client_signature = client_key
            .sign(
                &relay_control_signing_bytes(
                    &RelayControlV1::OuterClientHello(hello.clone()),
                    RelayControlSignatureRoleV1::OuterHelloClient,
                )
                .unwrap(),
            )
            .to_bytes();
        authenticator.authenticate(hello, binding, 110).unwrap()
    }

    fn reservation_request_for_test(
        relay_key: &SigningKey,
        client_key: &SigningKey,
        reservation_id: [u8; 32],
        sequence: u64,
    ) -> RelayReserveRequestV1 {
        let mut request = RelayReserveRequestV1 {
            format: 1,
            relay_node_id: principal_node_id(relay_key.verifying_key().as_bytes()),
            target_node_id: principal_node_id(client_key.verifying_key().as_bytes()),
            reservation_id,
            transport_scope: vec![RelayTransportV1::TlsTcp443],
            sequence,
            issued_at: 100,
            expires_at: 130,
            target_reservation_signature: [0; 64],
            target_request_signature: [0; 64],
        };
        let unsigned = RelayReservationV1 {
            format: 1,
            relay_node_id: request.relay_node_id,
            target_node_id: request.target_node_id,
            reservation_id,
            transport_scope: request.transport_scope.clone(),
            issued_at: request.issued_at,
            expires_at: request.expires_at,
            target_signature: [0; 64],
            relay_signature: [0; 64],
        };
        request.target_reservation_signature = client_key
            .sign(
                &reachability_signing_bytes(
                    &ReachabilityObjectV1::RelayReservation(unsigned),
                    ReachabilitySignatureRoleV1::ReservationTarget,
                )
                .unwrap(),
            )
            .to_bytes();
        request.target_request_signature = client_key
            .sign(
                &relay_control_signing_bytes(
                    &RelayControlV1::Reserve(request.clone()),
                    RelayControlSignatureRoleV1::ReserveRequestTarget,
                )
                .unwrap(),
            )
            .to_bytes();
        request
    }

    fn connect_scope(
        initiator: u8,
        target: u8,
        initiator_reservation: u8,
        target_reservation: u8,
    ) -> RelayConnectSequenceScope {
        (
            [initiator; 32],
            [target; 32],
            [initiator_reservation; 32],
            [target_reservation; 32],
        )
    }

    #[test]
    fn connect_replay_scope_restarts_at_one_for_fresh_reservations() {
        let mut guard = RelayConnectReplayGuard::new(8).expect("bounded replay guard");
        let first = connect_scope(1, 2, 3, 4);
        let fresh = connect_scope(1, 2, 5, 6);

        assert_eq!(guard.validate(first, 1, 200, 100), Ok(()));
        guard.record(first, 1, 200);
        assert_eq!(guard.validate(fresh, 1, 200, 100), Ok(()));
        guard.record(fresh, 1, 200);
        assert_eq!(guard.validate(first, 2, 200, 100), Ok(()));
        assert_eq!(guard.validate(fresh, 2, 200, 100), Ok(()));
    }

    #[test]
    fn connect_replay_scope_rejects_replay_and_noncanonical_first_sequence() {
        let mut guard = RelayConnectReplayGuard::new(8).expect("bounded replay guard");
        let scope = connect_scope(1, 2, 3, 4);

        assert_eq!(
            guard.validate(scope, 2, 200, 100),
            Err(RelayDataPlaneError::InvalidAssociation)
        );
        assert_eq!(guard.validate(scope, 1, 200, 100), Ok(()));
        guard.record(scope, 1, 200);
        assert_eq!(
            guard.validate(scope, 1, 200, 100),
            Err(RelayDataPlaneError::InvalidAssociation)
        );
        assert_eq!(guard.validate(scope, 2, 200, 100), Ok(()));
    }

    #[test]
    fn connect_replay_scopes_are_bounded_and_expiry_reclaims_capacity() {
        let mut guard = RelayConnectReplayGuard::new(1).expect("bounded replay guard");
        let first = connect_scope(1, 2, 3, 4);
        let second = connect_scope(1, 2, 5, 6);

        assert_eq!(guard.validate(first, 1, 200, 100), Ok(()));
        guard.record(first, 1, 200);
        assert_eq!(
            guard.validate(second, 1, 300, 150),
            Err(RelayDataPlaneError::Capacity)
        );
        assert_eq!(guard.validate(second, 1, 300, 201), Ok(()));
    }

    #[test]
    fn production_disconnect_reclaims_reservation_for_same_target_rehydrate() {
        let relay_key = SigningKey::from_bytes(&[51; 32]);
        let client_key = SigningKey::from_bytes(&[52; 32]);
        let directory = tempfile::tempdir().unwrap();
        let durable =
            Arc::new(DurableRelayState::initialize(&directory.path().join("relay.redb")).unwrap());
        let service = RelayProductionService::new(relay_key.clone(), 1, 1, durable).unwrap();
        let first_binding = [53; 32];
        let first = authenticated_client_for_test(&relay_key, &client_key, first_binding, [54; 32]);
        let (outbound, _incoming) = mpsc::channel(1);
        service
            .register_connection(first.clone(), outbound)
            .unwrap();
        assert!(matches!(
            service.reservations.lock().unwrap().reserve(
                reservation_request_for_test(&relay_key, &client_key, [55; 32], 1),
                &first,
                110,
            ),
            Ok(ReservationDecision::Granted(_))
        ));

        service.unregister_connection(first_binding);
        assert!(service.reservations.lock().unwrap().is_empty());

        let second = authenticated_client_for_test(&relay_key, &client_key, [56; 32], [57; 32]);
        assert!(matches!(
            service.reservations.lock().unwrap().reserve(
                reservation_request_for_test(&relay_key, &client_key, [58; 32], 2),
                &second,
                110,
            ),
            Ok(ReservationDecision::Granted(_))
        ));
    }

    #[tokio::test]
    async fn authenticated_control_carrier_survives_idle_read_deadline() {
        let (mut client, mut server) = tokio::io::duplex(4096);
        let reader = tokio::spawn(async move { read_persistent_wire(&mut server).await });

        tokio::time::sleep(IO_DEADLINE + Duration::from_millis(100)).await;
        assert!(
            !reader.is_finished(),
            "an idle authenticated carrier must remain available for later commands"
        );

        let frame =
            RelayWireFrameV1::new(RelayWireKindV1::Control, [7; 16], vec![1, 2, 3]).unwrap();
        let bytes = frame.encode();
        client
            .write_all(&(bytes.len() as u32).to_be_bytes())
            .await
            .unwrap();
        client.write_all(&bytes).await.unwrap();

        let received = reader.await.unwrap().unwrap();
        assert_eq!(received.kind(), RelayWireKindV1::Control);
        assert_eq!(received.request_id(), [7; 16]);
        assert_eq!(received.payload(), frame.payload());
    }

    #[tokio::test]
    async fn abandoned_outer_handshakes_do_not_exhaust_pending_challenges() {
        let relay_key = SigningKey::from_bytes(&[61; 32]);
        let directory = tempfile::tempdir().unwrap();
        let durable =
            Arc::new(DurableRelayState::initialize(&directory.path().join("relay.redb")).unwrap());
        let service = RelayProductionService::new(relay_key, 4, 4, durable).unwrap();
        let source = std::net::IpAddr::from([127, 0, 0, 1]);
        for index in 0..70u8 {
            let (mut client, mut server) = tokio::io::duplex(4096);
            // The client reads the signed challenge and then disappears
            // without ever sending its hello.
            let abandon = tokio::spawn(async move {
                let mut prefix = [0u8; 4];
                client.read_exact(&mut prefix).await.unwrap();
                let mut frame = vec![0u8; u32::from_be_bytes(prefix) as usize];
                client.read_exact(&mut frame).await.unwrap();
            });
            let admission = service.limiter.begin(source, 1).unwrap();
            let result = service
                .authenticate_single(&mut server, [index; 32], admission)
                .await;
            abandon.await.unwrap();
            assert!(result.is_err(), "abandoned handshake {index} must fail");
            assert_eq!(service.authenticator.lock().unwrap().pending_len(), 0);
        }
        assert!(service.issue_challenge([200; 32]).is_ok());
    }
}
