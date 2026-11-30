# OneBrain goal traceability matrix (UPG-IDEA-01, D-076)

**Status:** Phase 1 working draft, 2026-11-30. Not yet approved at gate G1.
**Purpose:** trace every goal, constraint and principle that
[README.md](../../README.md) promises to:

- its current state in `main`;
- the gap that must be closed;
- the idea upgrade (`I-xx`) that closes it;
- the Phase 2 spec (`S-xx`) that will make it normative and testable.

**Scope:** governed by [D-076](../handoffs/2026-09-ku-obp-productization/DECISIONS.md)
and the [UPG workstream](../handoffs/2026-09-ku-obp-productization/MASTER_PLAN.md#upgrade-workstream-upg-d-076-idea--spec--code).
A Vietnamese translation is produced together with the Idea Charter
(UPG-IDEA-12). Until then this English file is authoritative.

## Legend

**Status**

| Symbol | Meaning |
|---|---|
| ✅ | Met in the product runtime |
| 🟡 | Partially met: contract exists, or the feature is opt-in/default-off, or it is only demonstrated in tests |
| 🔴 | Not met, or contradicted by the current design |
| ⚪ | Long-term vision; treated as a design constraint, not a deliverable |

**Tier (D-076)**

| Tier | Commitment |
|---|---|
| **C** | Core: production quality for the pilot |
| **E** | Extended: only after pilot evidence |
| **V** | Vision: non-normative; code frozen |

**Idea upgrades**

| ID | Upgrade |
|---|---|
| I-01 | Positioning |
| I-02 | Pilot community, personas, single-player value |
| I-03 | Progressive formalization (KU L0/L1/L2) |
| I-04 | Need as invitation, three-ring routing, Assembly sessions |
| I-05 | Local Epistemic Policy + Lenses |
| I-06 | Pluralistic Concept Registry governance |
| I-07 | AI role and autonomy boundaries |
| I-08 | Privacy, withdrawal, licence, moderation, legal |
| I-09 | Economics option A (Contribution Credit; OBT after Benefit) |
| I-10 | BCI and interplanetary as design constraints |
| I-11 | Project governance |
| I-12 | Success metrics |

**Phase 2 specs**

| ID | Spec |
|---|---|
| S-01 | KU_PROFILE_V2 |
| S-02 | NEED_INVITATION_PROFILE_V1 |
| S-03 | ASSEMBLY_SESSION_PROFILE_V1 |
| S-04 | LOCAL_EPISTEMIC_POLICY_V1 + LENS_PROFILE_V1 |
| S-05 | CONCEPT_REGISTRY_GOVERNANCE_V2 |
| S-06 | WITHDRAWAL_AND_MODERATION_V1 |
| S-07 | ABUSE_AND_ADMISSION_V1 |
| S-08 | OBP and mailbox security corrections |
| S-09 | CANONICAL_PROFILE_V1 corrections |
| S-10 | ECONOMIC_MODEL_V2 |
| S-11 | OBSERVABILITY_AND_OPERATIONS_V1 |
| S-12 | LOCAL_API_SECURITY_V1 |

## 1. Technical goals (README "Technical goals")

| ID | README goal | Status | Evidence in `main` | Gap to close | Tier | Upgrade | Spec | G3 acceptance (measurable) |
|---|---|---|---|---|---|---|---|---|
| TG-1 | Compact, content-addressed, presentation-independent KU | 🟡 | Canonical CBOR + typed BLAKE3 CIDs (`ku-core/src/foundation/canonical.rs`); `/ku` save/search/restart | Creating a KU needs either the LLM structured path (`model_qualified=false`) or a manual structured draft. There is no lightweight KU for "small" knowledge, and no licence or language fields | C | I-03, I-08 | S-01, S-09 | First KU in < 30 s without AI; L0→L1→L2 `refines` chain keeps the earlier CIDs stable |
| TG-2 | Typed, bounded, explainable KQL | 🟡 | `FIND → KnowledgeNeedIr` compiler (`ku-kql/src/vnext_compiler.rs`); `vnext_semantic_index` | No user-facing explanation model ("why this result") | C | I-05 | S-04 | Every KQL result carries a machine-readable explanation (matched concepts, evidence, Lens) |
| TG-3 | Peer discovery without a global index or full intent exposure | 🟡 | Bounded one-hop discovery behind opt-in `vnext-network-runtime` | No multi-hop routing model, privacy budget or publishable Need | C | I-04 | S-02 | A Need reaches ring 2/3 peers under a declared hop, peer and disclosure budget; a test proves no field beyond the budget leaves the node |
| TG-4 | Independent nodes, partition tolerance, convergence | 🟡 | OBP-RP reconciliation, journals, partition/reunion canaries | `consumer_nat_qualified=false`; no operated relays; ARCH-14 blocked | C | I-02 (pilot ops) | S-07, S-11 | Pilot over ≥ 2 physical networks with operated relays; reunion converges with no data loss |
| TG-5 | Separate semantics, authority, availability, reputation, rewards | 🔴 | A single Ed25519 key signs the Concept Registry, so semantic authority sits with one key holder | Pluralistic registry; reputation only relative to a local policy | C | I-05, I-06 | S-04, S-05 | No single key can change the meaning of an existing KU; no global person score exists in code (negative test) |
| TG-6 | Protect query intent, observations, private knowledge | 🟡 | Encrypted Vault, `LOCAL_ONLY`, consent firewalls, padded E2EE mailbox | No withdrawal model; mailbox TTL not authenticated; default public API token (fixed by UPG-H4) | C | I-08 | S-06, S-08, S-12 | Withdrawal honoured by honest peers; mailbox AAD covers TTL; local API rejects foreign Host/Origin |
| TG-7 | Knowledge graph that evolves with evidence, time, use | 🟡 | OBKG-002 five-plane projection (`ku-kql/src/vnext_obkg_projection.rs`) | No declared evaluation policy deciding how evidence changes edges | E | I-05 | S-04 | Two Lenses produce two explainable rankings over identical data |
| TG-8 | PoMV as a peer evidence layer | 🔴 | Use/Derivation/Outcome/Benefit contracts; distributed flow not end-to-end (README "PoMV" status) | No user incentive to record Use/Outcome; not integrated | E | I-05, I-09, I-12 | S-04 (+ later PoMV profile) | After G3: opt-in Use → Outcome recorded in the pilot for ≥ 10% of adopted KUs |
| TG-9 | Benefit → Attribution → RewardClaim → Finality; OBT only after verifiable benefit | 🔴 | D-014 / P5 Track A minted OBT for encode/verify work (superseded by D-076 Q2); quorum bug fixed by UPG-H1 | Economics redesign; Vision tier | V | I-09 | S-10 | No README/DECISIONS/P5 contradiction; Shadow Mode, non-transferable; quorum `q > (N+f)/2` covered by tests |
| TG-10 | Shared CLI, REST/WebSocket, Web, Desktop interfaces | ✅/🟡 | `/ku` parity across CLI, Web and Desktop; 163 vitest | Web is English-only; no signed release; no golden journey for the pilot | C | I-02, I-07 | S-11, S-12 | Bilingual golden journey; signed three-OS release installable by outsiders |

## 2. Social goals (README "Social goals")

| ID | README goal | Status | Gap to close | Tier | Upgrade | Spec | G3 acceptance |
|---|---|---|---|---|---|---|---|
| SG-1 | Reduce lost useful knowledge | 🔴 | No real users and no measurement | C | I-02, I-12 | S-11 (opt-in metrics) | Pilot: KUs per active user per week and reuse rate reported via opt-in local aggregates |
| SG-2 | Everyday knowledge recognised alongside professional knowledge | 🔴 | The flow favours strict structured claims | C | I-03 | S-01 | L0 Note-KU is first-class: searchable, shareable and refinable |
| SG-3 | Unfinished research finds people and data | 🔴 | A Receptor cannot be published as an invitation | C | I-04 | S-02, S-03 | The README "missing piece" scenario runs end to end in the pilot build |
| SG-4 | Personal AI under user control | ✅ | Keep `encode ≠ publish`, `proposal ≠ materialize ≠ adopt` | C | I-07 | S-01, S-02 (normative restatement) | Negative tests: AI cannot publish, adopt or withdraw without explicit user action |
| SG-5 | Open commons without a central gatekeeper | 🔴 | Single-key Registry; single maintainer; no per-KU licence | C | I-06, I-08, I-11 | S-05, S-01 | k-of-n `core` registry; ≥ 1 community namespace or Lens run by a non-maintainer; per-KU licence |
| SG-6 | Distributed brains coordinate on large problems | ⚪/🔴 | Assembly exists only at contract level | C (minimal) → E | I-04 | S-03 | A minimal Assembly session (create → join → fill → close) works between 2+ users |
| SG-7 | Prepare for the BCI era and multi-planet civilisation | ⚪ | Mislabelled as a "closed safety specification" | V | I-10 | — (vision docs) | Design constraints adopted in Core specs: delay-tolerant, partition-autonomous, consent-gated sensing, no auto-write |

## 3. "What OneBrain must not become" (README)

| ID | Constraint | Current risk | Upgrade | Spec | Enforcement (test or check) |
|---|---|---|---|---|---|
| MN-1 | Global source of truth controlled by one party | Single-key Concept Registry | I-06 | S-05 | Registry update without k-of-n signatures is rejected |
| MN-2 | Reduce human beings to a single score | Reputation or Sybil grouping drifting into a global score | I-05 | S-04 | NEG assertion + test: no API returns a cross-policy person score |
| MN-3 | Require exposing private data to participate | Low; Vault and `LOCAL_ONLY` defaults | I-08 | S-06 | Existing private-boundary tests retained |
| MN-4 | Token economy interfering with knowledge correctness | Track A rewarded "verify" work (superseded) | I-09 | S-10 | Reward plane has no write path to the knowledge plane (FW-07 test retained) |
| MN-5 | BCI promise exceeding scientific evidence | README called P9 a "safety specification closed" | I-10 | — | README/vision wording reviewed at G1 |

## 4. Core principles (README "Core principles")

| Principle | Status | Note / upgrade |
|---|---|---|
| Local-first | ✅ | Keep. I-03 makes it stronger: L0 KUs work with no AI and no network |
| No root authority | 🔴 | Concept Registry single key → I-06 / S-05 |
| Content-addressed | ✅ | Keep. Refinement creates new KUs linked by `refines` (I-03) |
| Validate before accept | 🟡 | Lax Ed25519 `verify` in several paths → UPG-H2 / S-08 |
| Unknown does not mean false | 🟡 | Make it normative in the LEP (S-04) |
| A proposal is not a decision | ✅ | Keep (I-07) |
| Consent cannot be inferred | ✅ | Keep. Extended to Need publication (S-02) and withdrawal (S-06) |
| Exposure is not use | ✅ | Keep |
| Rewards follow knowledge | 🔴 | D-014 Track A contradiction → D-076 Q2, I-09, S-10 |
| Partition autonomy | 🟡 | Field qualification pending (ARCH-14, D-063) |

## 5. README internal contradictions to remove (UPG-IDEA-12)

1. README line 81 says P4 M6B Outcome/Benefit is "implemented & verified".
   README line 394 says the distributed PoMV flow is "not yet integrated end
   to end". The two must be reconciled.
2. README line 531 says the extension, bot and glasses "remain scaffolds".
   README line 543 says they are "Implemented (`obc_surface1`)". Per D-076 they
   belong to the Vision tier and are frozen.
3. README line 226 ("rewards can only be created after evidence of real
   benefit") and line 277 conflict with D-014 Track A, which D-076 Q2 now
   supersedes.
4. "Software Prod-Readiness" wording must become "implemented in software, not
   externally reviewed or field-qualified".
5. README line 84 / P9 "safety specification closed" must become "safety design
   sketch, uncertified".
6. README line 511 "bounded formal models" stays only after TLC runs in CI
   (D-076 Q5).

## 6. Open items for gate G1

- [ ] Owner review of every 🔴 row: does the upgrade close it, or is it moved
  to the Vision tier explicitly?
- [ ] ≥ 5 pilot-community interviews (UPG-IDEA-03) that validate or change
  SG-1..SG-3 acceptance numbers.
- [ ] ≥ 2 external reviewers comment on this matrix and the Idea Charter.
- [ ] Owner sets the numeric G3 pilot thresholds. Proposed:
  - Need → Adopt ≥ 10%;
  - first KU < 1 min;
  - ≥ 30% week-2 return.
