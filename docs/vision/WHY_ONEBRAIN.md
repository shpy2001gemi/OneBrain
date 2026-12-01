# Why OneBrain? Positioning against existing systems (UPG-IDEA-02, I-01)

**Status:** Phase 1 working draft, 2026-12-01. Not yet approved at gate G1.
**Scope:** [D-076](../handoffs/2026-09-ku-obp-productization/DECISIONS.md),
[UPG workstream](../handoffs/2026-09-ku-obp-productization/MASTER_PLAN.md#upgrade-workstream-upg-d-076-idea--spec--code),
[goal matrix](GOAL_TRACEABILITY.md). This English file is authoritative until
the Vietnamese edition ships with the Idea Charter (UPG-IDEA-12).

> [!NOTE]
> Descriptions of other systems are a design-level summary written for
> positioning. They are not a benchmark and not a claim that OneBrain is better
> overall. External reviewers at G1 should correct any mischaracterisation.

## 1. One-sentence positioning

**OneBrain is need-driven knowledge exchange:** a person's question or
unfinished work (a *Need*) travels, with their consent and under a declared
privacy budget, to the peers who may hold a piece of the answer. Those peers
match it against their own local knowledge and decide what to disclose. The
asker receives explainable *proposals*, not truth, and decides what to adopt.

Most systems below move **content toward an index or audience**. OneBrain moves
**a bounded description of a need toward knowledge that stays where it lives**.

## 2. The problem it is positioned against

From the README "Origins" section, knowledge is lost mainly because:

1. **Capture is too costly** for small, everyday or unfinished knowledge.
2. **The asker cannot find the holder**, and the holder does not know who needs it.
3. **Existing channels reward complete, popular, searchable content**, and need
   a central platform that sees both questions and answers.

A credible OneBrain must therefore be useful to **one person with no network**
(capture and recall, I-02/I-03), must route **needs without exposing them to a
global index** (I-04), and must keep **evaluation local and plural** rather than
global (I-05/I-06).

## 3. Comparison

Legend: ✅ core strength · 🟡 partial or optional · — not a goal.

| System | Unit of data | Discovery model | Who sees the query/need | Local-first / offline | Structured meaning | Evaluation / reward model |
|---|---|---|---|---|---|---|
| **IPFS** | Content-addressed block/DAG (CID) | Content routing via DHT provider records, by CID | DHT nodes see which CIDs are requested and provided | 🟡 node works offline for pinned data | — bytes only | — (Filecoin is a separate storage market) |
| **Nostr** (+ Negentropy, NIP-77) | Signed JSON event | Clients query relays they choose; set reconciliation between relays/clients | Each relay sees the filters it receives | 🟡 client cache | 🟡 event kinds by convention | — (zaps are payments, not evaluation) |
| **AT Protocol** | Records in a signed personal repo, typed by Lexicon | Relays aggregate a firehose; AppViews index globally | AppViews/relays see public records and queries sent to them | — server-hosted PDS | ✅ Lexicon schemas, namespaced | 🟡 user-selectable feeds and labelers |
| **SSB / Hypercore** | Append-only signed log | Gossip among followed peers / topic swarms | Peers you replicate with | ✅ offline-first, partition-tolerant | — free-form messages | — |
| **Solid** | RDF resources in a user pod | Apps fetch from pods they are pointed to | The pod host | — server-hosted pod | ✅ Linked Data/RDF | — |
| **Nanopublications** | Assertion + provenance + publication-info graphs, content-hashed (Trusty URIs) | Server network and registries | Servers queried | — | ✅ RDF scientific claims | 🟡 provenance-based trust, no reward |
| **Obsidian** | Local Markdown note + links | None between users (sync/publish are optional services) | Nobody | ✅ fully local | 🟡 tags, links, properties | — |
| **Ocean / SourceCred** | Data assets + datatokens / contribution graph | Marketplace listing / project graph | Marketplace / project operators | — | — | ✅ market price / global "Cred" score + token |
| **OneBrain (target)** | KU at levels L0 Note → L2 Structured, content-addressed (BLAKE3 typed CIDs, canonical CBOR) | Need-driven: local first, then three consented rings under a privacy budget (I-04) | Only peers inside the declared ring, and only the fields the budget allows | ✅ core principle | ✅ concept CCIDs from a pluralistic Registry (I-06) | Local Epistemic Policy + subscribable Lenses; non-transferable Contribution Credit; no global score (I-05, I-09) |

### What each one teaches OneBrain

| System | Reuse (idea, not necessarily the wire format) | Do differently, and why |
|---|---|---|
| IPFS | Content-addressed identity: changing content creates a new identity. | Avoid a public DHT keyed by content: provider records reveal who holds and who wants what. Needs must not be keyed globally. |
| Nostr + Negentropy | Signed, self-certifying events; relays as untrusted store-and-forward; range-based set reconciliation to sync efficiently. | Relays must not need to read needs or private content; OBP relays carry sealed mailbox traffic only (S-08). |
| AT Protocol | Namespaced schemas (Lexicon) and user-chosen algorithms (feeds, labelers). | Lexicon-like namespaces inform `community/*` Registry namespaces (I-06); feeds/labelers inform Lenses (I-05). Avoid global AppView indexing as a requirement for discovery. |
| SSB / Hypercore | Append-only signed logs; offline-first gossip; partitions are normal. | SSB replicates by social graph; OneBrain routes by *need*, so peers do not need to replicate whole feeds to help. |
| Solid | User-controlled storage separated from applications; explicit access grants. | Pods are hosted servers; OneBrain nodes are local devices and keep useful function offline. |
| Nanopublications | Smallest citable claim; assertion separated from provenance; content-hashed IDs. This is the closest prior art to the KU. | Nanopubs target formal scientific RDF. OneBrain must accept everyday, unfinished and failed knowledge first (L0), and formalise progressively (I-03). |
| Obsidian | Single-player value first; fast capture; links and backlinks. | Obsidian has no protocol between people. OneBrain adds content identity, explicit sharing and need routing on top of the same "notes first" habit. |
| Ocean / SourceCred | Contributions can be recognised; data can be useful without being handed over (compute-to-data). | A global, transferable score or token invites gaming and pressures correctness. OneBrain keeps credit local and Lens-scoped (D-076 Q2) and has no global person score (MN-2). |

## 4. What OneBrain reuses instead of inventing

These are deliberate "do not reinvent" choices for Phase 2/3:

- **Identity and signatures:** Ed25519 with one strict verification path
  (UPG-H2); signed events and feeds as in SSB/Nostr.
- **Content addressing:** canonical CBOR (RFC 8949 deterministic encoding)
  and BLAKE3 typed CIDs, in the spirit of IPFS CIDs.
- **Transport:** QUIC with TLS 1.3; relays as untrusted store-and-forward;
  set reconciliation in OBP-RP.
- **Encryption:** an HPKE-based sealed mailbox (planned in S-08); no custom
  cryptography.
- **Schema governance patterns:** namespaced schemas and threshold signing
  (I-06), informed by AT Protocol Lexicons and nanopublication registries.
- **Evaluation patterns:** user-selected algorithms (AT Protocol feeds and
  labelers), applied to knowledge as Lenses (I-05).

An open G1 question (§7) is whether OBP should instead run *on top of* an
existing transport such as Nostr relays or AT Protocol repositories.

## 5. The capabilities that are unique to OneBrain

Only claims that no system above provides **as a combination** are listed.
Each one is a hypothesis to validate in the pilot, not a delivered feature.

### U-1. A Need is routed to the knowledge, not to an index

- A Need starts private and is matched locally first.
- With explicit consent, it can be published as an *Open Receptor*
  (invitation) into up to three rings of peers.
- A declared **privacy budget** limits hops, peers, the fields disclosed per
  ring and the time to live. Forwarders may narrow disclosure but never widen it.
- Peers match against their own data and answer with *offers*. They may stay
  silent; silence is not "no".
- Unfinished work can stay open as a Standing Need until a missing piece appears.
- Detailed in [Idea Charter § I-04](IDEA_CHARTER_V2.md#i-04-need-as-invitation-open-receptor).

### U-2. Everyday knowledge becomes structured knowledge without losing identity

- The same idea can start as a 30-second **L0 Note** and grow into an
  **L2 Structured** claim with concept CCIDs and units.
- Each step is a new content-addressed KU linked by `refines`, so earlier CIDs
  and citations stay valid.
- Two people describing the same trick are linked as `same-as-candidate`
  observations, not deduplicated away.
- Detailed in [Idea Charter § I-03](IDEA_CHARTER_V2.md#i-03-progressive-formalization).

### U-3. Meaning, authority, evaluation and reward are kept in separate planes

- What a concept means is governed by a pluralistic Registry: k-of-n `core`,
  `community/*` namespaces, local overlays, mappings and the right to fork.
- Which knowledge is good is decided by each node's Local Epistemic Policy and
  by Lenses it chooses to subscribe to.
- Credit is non-transferable and Lens-scoped and has no write path into the
  knowledge plane.
- AI may propose; only the user saves, publishes, adopts or withdraws.

The combination U-1 + U-2 + U-3 is the positioning claim. Each part on its own
has prior art (privacy-preserving search, progressive notes, plural
moderation); the combination does not have a deployed equivalent known to us.

## 6. Who it is for first

Per D-076 Q1, the pilot targets **Vietnamese-speaking practical and technical
communities** (repair, agriculture, everyday know-how). This group fits the
positioning because:

- much of their knowledge is tacit, local and under-documented (U-2);
- questions are often local and not public-searchable, for example "why are
  durian leaves yellowing after this week's rain in this soil?" (U-1);
- existing channels (Facebook groups, Zalo groups, forums) are centralised,
  hard to search later and keep questions and answers on one platform.

Personas and the golden journey are UPG-IDEA-03
(`docs/vision/PERSONAS_AND_GOLDEN_JOURNEY.md`, needs ≥ 5 real interviews).

## 7. Honest risks and open questions for G1

1. **Cold start.** Need routing is worthless without peers. Mitigation: single-
   player value first (L0 capture and local search), then small trusted rings.
   Validate with interviews; the Need → Adopt north-star is in I-12.
2. **Why not build on Nostr or AT Protocol?** Reusing their transport would cut
   work and gain users. The cost is weaker need privacy (relays/AppViews see
   filters) and no partition autonomy for AT Protocol. Proposed answer: keep
   OBP for need routing; evaluate a Nostr/AT bridge for *public* KUs only as an
   Extended-tier option after G3. **Owner and reviewers to decide.**
3. **Does the privacy budget hold against colluding peers?** Budgets bound
   honest forwarding only. Collusion and traffic analysis need a threat model in
   S-02 and S-07.
4. **Is progressive formalisation used in practice?** If users stay at L0,
   structured matching weakens. The pilot measures L0 → L1/L2 refinement rates
   (I-12).
5. **Complexity.** Ten pillars are too many to explain. The README v2 must lead
   with U-1..U-3 and move Vision-tier material to `docs/vision/` (UPG-IDEA-12).

## 8. Traceability

| Item | Goals served | Next spec |
|---|---|---|
| U-1 | TG-3, TG-6, SG-3, SG-6 | S-02, S-03, S-07, S-08 |
| U-2 | TG-1, SG-1, SG-2 | S-01 |
| U-3 | TG-5, TG-7, SG-4, SG-5, MN-1, MN-2, MN-4 | S-04, S-05, S-10 |
