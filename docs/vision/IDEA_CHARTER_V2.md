# OneBrain Idea Charter v2 (UPG Phase 1)

**Status:** Phase 1 working draft, 2026-12-01. Not yet approved at gate G1.
Sections I-03 and I-04 are drafted. The other sections are reserved for their
`UPG-IDEA-*` task and must not be treated as decided.
**Scope:** [D-076](../handoffs/2026-09-ku-obp-productization/DECISIONS.md),
[UPG workstream](../handoffs/2026-09-ku-obp-productization/MASTER_PLAN.md#upgrade-workstream-upg-d-076-idea--spec--code),
[goal matrix](GOAL_TRACEABILITY.md), [positioning](WHY_ONEBRAIN.md).
English is authoritative until the Vietnamese edition (UPG-IDEA-12).

**How to read this charter.** It states *ideas and acceptance criteria*, not
wire formats. Every MUST-like statement here becomes a normative, test-mapped
requirement only in the Phase 2 spec named in each section. Words such as
"Need", "Receptor", "Assembly" and "Mapping" keep their meaning from the README
"Foundational concepts" section.

## Contents

| Section | Idea upgrade | Task | State |
|---|---|---|---|
| I-01 | Positioning | UPG-IDEA-02 | Draft in [WHY_ONEBRAIN.md](WHY_ONEBRAIN.md) |
| I-02 | Pilot community, personas, golden journey | UPG-IDEA-03 | Not started (needs interviews) |
| [I-03](#i-03-progressive-formalization) | Progressive formalization | UPG-IDEA-04 | **Draft** |
| [I-04](#i-04-need-as-invitation-open-receptor) | Need as invitation, three rings, privacy budget, Assembly session | UPG-IDEA-05 | **Draft** |
| I-05, I-06 | Local Epistemic Policy and Lenses; Registry governance | UPG-IDEA-06/07 | Planned in `TRUST_GOVERNANCE_MODEL.md` |
| [I-07](#i-07-ai-role-reserved) | AI role | UPG-IDEA-08 | Reserved |
| I-08 | Privacy, withdrawal, licence, moderation, legal | UPG-IDEA-09 | Planned in `LEGAL_AND_SAFETY_MODEL.md` |
| I-09 | Economics option A | UPG-IDEA-10 | Planned in `ECONOMIC_MODEL_V2.md` |
| [I-10, I-11](#i-10-and-i-11-design-constraints-and-governance-reserved) | BCI/interplanetary as constraints; project governance | UPG-IDEA-11 | Reserved |
| [I-12](#i-12-metrics-reserved) | Metrics and README v2 | UPG-IDEA-12 | Reserved |

---

## I-03. Progressive formalization

**Goals served:** TG-1, SG-1, SG-2 ([matrix](GOAL_TRACEABILITY.md)).
**Phase 2 spec:** S-01 `KU_PROFILE_V2`.
**Acceptance (UPG-IDEA-04):** a first KU can be created in under 30 seconds
without AI.

### Problem

Today a saved KU must be a structured `SemanticFrameSet`. It comes either from
the experimental LLM path (`model_qualified=false`) or from a manual structured
draft. That is right for checkable claims but too costly for the knowledge the
README cares about most: a tire trick, a soil observation, a failed attempt, a
half-formed hypothesis. Knowledge that is too costly to capture is lost.

### Idea

A KU can exist at one of three **formalization levels**. A level describes how
much structure the content has. It says nothing about truth or quality.

| Level | Name | Required content | Optional content | Created by | Machine use |
|---|---|---|---|---|---|
| **L0** | Note | Free text body, language tag, disclosure (`LOCAL_ONLY` by default), licence (default from user settings) | Title, attachments (blob CIDs), creation context | User alone, no AI, no Registry, works offline | Local full-text search; can be shared and refined |
| **L1** | Tagged | Everything in L0, plus a **kind** and ≥ 1 tag | Free-form tags; Registry concept CCIDs where resolvable; conditions (place, season, tool, version) | User, optionally helped by AI suggestions the user accepts | Tag and concept filters; coarse matching for Needs in ring 2/3 |
| **L2** | Structured | `SemanticFrameSet` statements/quantities with concept CCIDs and units (today's vNext KU) | Evidence references, `derived-from` sources | Manual structured draft, or a reviewed AI draft | Typed KQL, Receptor/Affordance matching, OBKG projection |

The **kind** set for L1 is small and closed in v2, so that matching stays
simple: `how-to`, `observation`, `hypothesis`, `failure`, `question`,
`reference`. Extending it is a Registry change (I-06), not a code change.

### Rules

1. **The level is derived from content, not declared.** A validator computes
   the level from the fields that are present. A user or peer cannot label an
   L0 note as L2.
2. **Refinement creates a new KU.** Moving from L0 to L1 or from L1 to L2
   produces a new content-addressed KU with a `refines → <earlier CID>` link.
   The earlier KU and its CID never change, so citations, shares and Needs
   that referenced it stay valid. This follows the core principle
   "content-addressed".
3. **Refinement can be done by anyone, including another person.** The
   refining KU carries its own author. The original author's KU is unchanged
   and the `refines` link is the attribution.
4. **Duplicates are observations.** When two KUs appear to describe the same
   thing, a `same-as-candidate` link may be *proposed* by the user, a peer or
   AI. It never merges, deletes or hides either KU. Accepting it is a local
   decision under the node's Local Epistemic Policy (I-05). This keeps the
   README principle "duplicate knowledge still has value".
5. **Higher level does not mean more trusted.** Lenses (I-05) may weigh levels
   differently, but no global rule ranks L2 above L0.
6. **AI proposes; the user saves.** AI may suggest tags, a kind or an L2 draft
   for an existing KU. Nothing is saved, shared or linked until the user
   confirms it, the same as today's `encode ≠ publish` boundary (SG-4, I-07).
7. **Existing KUs stay valid.** Every current vNext KU is read as L2 under
   S-01. Existing CIDs and frozen test vectors do not change. L0/L1 need a new
   profile version, not a rewrite.

### Example (pilot community, D-076 Q1)

1. **L0, offline, about 20 s.** A bicycle mechanic in Hà Nội types "Tháo lốp xe
   đạp không cần cần nạy: xả hết hơi, bóp hai mép lốp vào rãnh giữa vành rồi
   kéo bằng tay." Language `vi`, `LOCAL_ONLY`. A KU with CID `A` is saved.
2. **L1, later.** She adds kind `how-to`, tags `xe đạp`, `lốp`, `không dụng cụ`,
   and condition "lốp bố thép, vành 700c". New KU `B` with `refines → A`.
3. **L2, optional.** A friend familiar with the Registry turns the conditions
   and steps into structured statements with concept CCIDs. New KU `C` with
   `refines → B`, authored by the friend.
4. Another mechanic's similar note `D` gets a `same-as-candidate` link to `B`.
   Both stay visible; together they are two observations of one technique.

### Relation to current code

- L2 = the current `/ku` canonical KU (`ku-core` `SemanticFrameSet`, ARCH-06).
- L0/L1 objects, the level validator, and the `refines` and
  `same-as-candidate` link types are new in S-01. The OBKG edge vocabulary
  already includes extension and derivation edges that S-01 must align with.
- Full-text search over L0 needs a local index beside `vnext_semantic_index`
  (UPG-CODE-02).

### Open questions for G1

- Should L0 allow attachments only (photo or voice note with no text)? This
  matters for low-literacy users and field use; interviews (UPG-IDEA-03) decide.
- Default licence: CC-BY-4.0 or CC0 for public KUs? Decided with I-08.

---

## I-04. Need as invitation (Open Receptor)

**Goals served:** TG-3, TG-6, SG-3, SG-6.
**Phase 2 specs:** S-02 `NEED_INVITATION_PROFILE_V1`, S-03
`ASSEMBLY_SESSION_PROFILE_V1`; abuse limits in S-07; transport security in S-08.
**Acceptance (UPG-IDEA-05):** the README "missing piece" scenario is expressed
end to end with system objects (see the table below).

### Problem

A Receptor already describes a typed "missing position". Private and Standing
Needs exist locally (`ku-kql` `vnext_private_need`, `vnext_standing_need`), and
bounded one-hop discovery runs behind the opt-in `vnext-network-runtime`. But a
Need cannot be **published as an invitation** with clear limits. There is no
model for how far it travels, what it reveals, how others answer, or how
several people work on it together.

### Objects

| Object | Meaning | Default |
|---|---|---|
| **Need** | Something the user wants to know or complete. It may contain Receptors (typed slots) or just an L0/L1 description. | Private; matched only against the local store (ring 0) |
| **Open Receptor** | A Need the user has *explicitly* published as an invitation, together with its privacy budget, expiry and contact route. Signed by the user. | Not created unless the user confirms it |
| **Privacy budget** | Limits attached to an Open Receptor: rings allowed, max hops, max peers reached, fields disclosed per ring, time to live. | Ring 1 only, 1 hop, summary fields only, 7 days |
| **Offer** | A peer's reply: "I may have a piece" with a summary, a KU preview or a contact invitation. Sent through the sealed mailbox. | Summary first; payload only when the asker requests it and the peer agrees |
| **Assembly session** | A temporary workspace where several participants fill the slots of one Need. | Opened only by the Need owner |
| **Withdrawal** | The owner closes or withdraws the Open Receptor; honest peers stop forwarding and drop it. | Always available to the owner |

### Three rings

Ring 0 is always the user's own node and is not network routing. Routing then
expands, one ring at a time, only as far as the budget allows:

| Ring | Who | Typical disclosure | Discovery basis |
|---|---|---|---|
| 0 | The user's own node and Personal Mesh devices | Everything; nothing leaves the user | Local KQL and full-text search |
| 1 | Direct contacts the user has added (known NodeIds) | Full Need text, if allowed | Direct OBP session or mailbox |
| 2 | Communities the user has joined (`community/*` namespaces or groups with their own relays) | L1 kind, tags/concepts and a short summary; no free text unless allowed | Community relay or peers subscribed to the namespace |
| 3 | The wider network reached by forwarding from ring 2 peers | Concept CCIDs and kind only | Forwarding under the hop and peer limits |

### Budget rules

1. **Consent cannot be inferred.** Publishing an Open Receptor and widening its
   rings are separate, explicit user actions. AI may draft a Need and suggest a
   budget; it cannot publish one (I-07).
2. **Forwarders can only narrow.** A peer that forwards an Open Receptor may
   remove fields or reduce limits. It must never add fields or raise limits.
   The signed budget lets the next peer check this.
3. **Budget is counted.** Hop count and expiry are part of the signed,
   authenticated envelope (mailbox TTL in AAD, S-08). Peers drop expired or
   over-hop Needs.
4. **Peers decide locally.** Each peer matches against its own data under its
   own policy and may stay silent. **Silence is not "no"** (principle "unknown
   does not mean false").
5. **Offers are proposals.** An Offer is shown to the asker as a candidate with
   provenance. Materialising it into the local store and adopting it remain
   separate user actions (principle "a proposal is not a decision").
6. **Limits on honest behaviour only.** The budget bounds what honest peers do.
   Colluding peers and traffic analysis are covered by the threat model in
   S-02 and the per-peer quotas in S-07, not by this idea.

### Assembly session (minimal)

A minimal session must work between two or more users (SG-6 acceptance):

1. **Create.** The Need owner opens a session from an Open Receptor. The slots
   are its Receptors; an L0 Need has one slot.
2. **Join.** Invited peers (usually those who sent Offers) accept, with an
   explicit consent scope: what they share into the session and for how long.
3. **Fill.** Participants attach KUs or Mapping proposals to slots. Everything
   attached is a proposal, visible to session members only.
4. **Close.** The owner and the contributors each adopt what they want into
   their own stores. A result KU may be created with `derived-from` links to
   every contribution, which is the attribution. The session then dissolves.
   Contribution Credit is recorded locally and per Lens (I-09); no token is
   minted.

Today `ku-core` has `ReceptorPlacement` and `FrontierAssemblyManifest`, and
`ku-kql` has assembly search behind the `experimental` feature. S-03 must
define the session lifecycle and membership on top of them.

### End-to-end: the README "missing piece" scenario

A researcher at a Mekong Delta agricultural institute suspects that a durian
leaf-yellowing pattern after heavy rain is linked to soil salinity. She lacks
field observations. Farmers in her region have observations as L0/L1 notes.

| # | Step | System objects |
|---|---|---|
| 1 | The researcher writes her hypothesis | L1 KU, kind `hypothesis`, `LOCAL_ONLY` |
| 2 | She describes what is missing | Need with one Receptor: "observation of leaf yellowing within 7 days after > 50 mm rain, with soil type" |
| 3 | Local matching finds nothing (ring 0) | Local KQL result: empty, Need stays a Standing Need |
| 4 | She publishes an invitation to her co-op network | Open Receptor, budget: rings 1–2, 2 hops, ring 2 sees kind + concepts + summary, 30 days; signed |
| 5 | A farmer's node matches locally | Farmer's L1 KU, kind `observation`, tags `sầu riêng`, `vàng lá`, `sau mưa`; local Receptor/Affordance match |
| 6 | The farmer chooses to answer | Offer with a summary sent through the sealed mailbox; the KU stays private |
| 7 | The researcher asks for detail; the farmer agrees | Explicit share of the KU as a `PUBLIC` object to the researcher (today's D-045 flow) |
| 8 | Two more farmers answer; she opens a session | Assembly session: create → join (3 farmers) → fill (3 observation KUs attached to the slot) |
| 9 | She adopts the observations and refines her hypothesis | Adopted KUs in her store; new L2 KU `refines →` the hypothesis, `derived-from →` the three observations |
| 10 | She closes the session and the invitation | Session closed; Open Receptor withdrawn, so honest peers drop it; Contribution Credit recorded locally for the three farmers |

No central index saw the Need. Peers outside rings 1–2 saw nothing. Every
transfer was either a proposal or an explicit share, and the farmers' original
KUs and CIDs are unchanged.

### Relation to current code

- Ring 0 and Standing Needs: `ku-kql/src/vnext_private_need.rs`,
  `vnext_standing_need.rs`.
- Ring 1, one hop: bounded discovery behind `vnext-network-runtime`
  (`onebrain-node/src/vnext_outbound_product/discovery.rs`).
- Offers: the padded E2EE mailbox (`ku-net/src/vnext_mailbox_client.rs`,
  `onebrain-relay` mailbox store). It needs HPKE and an authenticated TTL (S-08).
- Explicit share: the D-045 / D-062 / D-063 Public KU flow.
- New in S-02/S-03: the Open Receptor envelope, privacy budget, Offer object,
  ring 2/3 forwarding, withdrawal and the session lifecycle.

### Open questions for G1

- Default budget values (ring 1, 1 hop, 7 days) are proposals; interviews and
  owner review should set them.
- Should ring 3 exist in the pilot at all, or wait for pilot evidence (Extended)?
- How does a community (ring 2) admit members without a central gatekeeper?
  Linked to I-06 and S-07.

---

## I-07. AI role (reserved)

Reserved for UPG-IDEA-08: BotPrincipal as a peer and VI/EN parity. Constraint
already used above: AI never publishes, adopts or withdraws on a user's behalf.

## I-10 and I-11. Design constraints and governance (reserved)

Reserved for UPG-IDEA-11.

## I-12. Metrics (reserved)

Reserved for UPG-IDEA-12. Candidate north-star: Need → Adopt rate. Candidate
I-03/I-04 measures: time to first KU, L0 → L1/L2 refinement rate, share of Open
Receptors that receive ≥ 1 Offer.
