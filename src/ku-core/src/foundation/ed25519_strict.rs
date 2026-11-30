//! Uniform strict Ed25519 signature verification (UPG-H2, D-076).
//!
//! `ed25519_dalek::Verifier::verify` / `VerifyingKey::verify` is the *lax*
//! cofactorless check: it accepts weak (small-order) public keys and
//! small-order `R` components, so a crafted signature under a weak key can
//! validate for arbitrary messages and different implementations may disagree
//! on validity. Every OneBrain production verification path must use this
//! module (or `VerifyingKey::verify_strict` directly with an UPG-H2 comment
//! where depending on ku-core is impossible) so all nodes accept exactly the
//! same signatures.
//!
//! The helpers return `ed25519_dalek::SignatureError` so call sites keep their
//! existing `map_err`/`?` error mapping unchanged.

use ed25519_dalek::{Signature, SignatureError, VerifyingKey};

/// Strictly verify `signature` over `message` under `key`.
///
/// Rejects weak (small-order) public keys explicitly, then applies
/// `VerifyingKey::verify_strict`, which additionally rejects small-order `R`
/// and non-canonical encodings.
pub fn verify_ed25519_strict(
    key: &VerifyingKey,
    message: &[u8],
    signature: &Signature,
) -> Result<(), SignatureError> {
    if key.is_weak() {
        return Err(SignatureError::new());
    }
    key.verify_strict(message, signature)
}

/// Byte-oriented form of [`verify_ed25519_strict`]: decodes the 32-byte public
/// key and 64-byte signature, then verifies strictly.
pub fn verify_ed25519_strict_bytes(
    public_key: &[u8; 32],
    message: &[u8],
    signature: &[u8; 64],
) -> Result<(), SignatureError> {
    let key = VerifyingKey::from_bytes(public_key)?;
    verify_ed25519_strict(&key, message, &Signature::from_bytes(signature))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey, Verifier};

    /// Compressed Edwards identity point: a small-order (weak) public key.
    const IDENTITY_POINT: [u8; 32] = {
        let mut bytes = [0u8; 32];
        bytes[0] = 1;
        bytes
    };

    /// Signature (R = identity, s = 0). Under a small-order key the lax
    /// cofactorless equation `[s]B == R + [k]A` holds for *every* message.
    fn crafted_small_order_signature() -> [u8; 64] {
        let mut sig = [0u8; 64];
        sig[..32].copy_from_slice(&IDENTITY_POINT);
        sig
    }

    #[test]
    fn weak_public_key_with_crafted_signature_is_rejected() {
        let key = VerifyingKey::from_bytes(&IDENTITY_POINT).expect("identity decodes");
        assert!(key.is_weak());
        let signature = Signature::from_bytes(&crafted_small_order_signature());
        for message in [&b"any message"[..], b"", b"another message"] {
            // Documents the gap UPG-H2 closes: lax verification accepts it.
            assert!(key.verify(message, &signature).is_ok());
            assert!(verify_ed25519_strict(&key, message, &signature).is_err());
            assert!(verify_ed25519_strict_bytes(
                &IDENTITY_POINT,
                message,
                &crafted_small_order_signature()
            )
            .is_err());
        }
    }

    #[test]
    fn valid_signature_still_verifies_and_tampering_fails() {
        let signing = SigningKey::from_bytes(&[7u8; 32]);
        let key = signing.verifying_key();
        let message = b"upg-h2 strict verification";
        let signature = signing.sign(message);
        assert!(!key.is_weak());
        assert!(verify_ed25519_strict(&key, message, &signature).is_ok());
        assert!(
            verify_ed25519_strict_bytes(&key.to_bytes(), message, &signature.to_bytes()).is_ok()
        );
        assert!(verify_ed25519_strict(&key, b"tampered", &signature).is_err());
        let other = SigningKey::from_bytes(&[8u8; 32]).verifying_key();
        assert!(verify_ed25519_strict(&other, message, &signature).is_err());
    }
}
