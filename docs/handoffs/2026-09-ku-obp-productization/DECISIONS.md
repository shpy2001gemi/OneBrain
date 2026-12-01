# Decisions and claim boundary

## D-077 — RUSTSEC-2026-0620 triage confirmed as non-base

**Date:** 2026-12-01 (Asia/Saigon). **Status:** Accepted by owner.

**Context.** RUSTSEC-2026-0620 (published 2026-11-29) reports a defect in the
AVX-512 backend of `curve25519-dalek` 4.1.3. On the 4.x line that backend is
only selected on a nightly toolchain. The repository pins stable `1.100.0`
(`rust-toolchain.toml`), so no shipped binary contains it. Lane H recorded it
as P3 `documented-non-base` in `scripts/release/verify_base_provenance.py`,
and Base v1 three-OS CI `46463478778` went green on `ea5b813`.

**Decision.** The owner confirms the agent's triage. The real fix (upgrade to
`ed25519-dalek` 3 / `curve25519-dalek` ≥ 5.1) stays in UPG-CODE-04 (Phase 3);
it is not pulled forward into Lane H.

**Consequences.** Lane H `UPG-H1..H6` has no remaining owner item. Any new
nightly build that ships binaries must revisit this triage first. No
qualification claim changes.

## D-076 — Upgrade workstream: Idea → Spec → Code, scope tiers and Lane H hotfixes

**Date:** 2026-11-30 (Asia/Saigon). **Status:** Accepted by owner.

**Context.** A whole-project review on 2026-11-30 (main `f5b76f5`) scored:
Idea 6/10, Spec quality 5/10, Spec realism 3/10, Core 6/10, Code 5/10 and
Production 3–4/10. It found three groups of problems:

- **Goal conflicts:** README goals conflict with the current design. D-014 mints
  OBT for encode/verify work, which contradicts "rewards only after verifiable
  benefit". The single-key Concept Registry contradicts "No root authority".
- **Verified defects:**
  - the OBT settlement quorum is `2f+1` regardless of total weight;
  - Ed25519 is verified laxly in several places;
  - the CBOR decoder pre-allocates from declared lengths;
  - the default public API token `onebrain-dev-token` is used with no
    Host/Origin check;
  - no tracing subscriber is initialized;
  - binaries and `.redb` files are tracked in Git.
- **Overstated status:** claims such as "Prod-Readiness".

The owner approved the upgrade plan, which must run in the order
**(1) Idea → (2) Spec → (3) Code**, with owner gates G1/G2/G3.

**Decision (owner answers Q1–Q6, all recommended options):**

1. **Q1 Pilot community:** Vietnamese-speaking practical/technical communities
   (repair, agriculture, everyday know-how).
2. **Q2 Economics:** option A.
   - Remove P5 "Track A" OBT minting for encode/verify work; it supersedes that
     part of D-014.
   - Recognise that work as non-transferable, local/Lens-scoped
     **Contribution Credit**.
   - OBT may only follow Benefit → Attribution → RewardClaim → Finality. It
     stays Shadow Mode and non-transferable, and moves to the **Vision** tier.
3. **Q3 Registry governance:**
   - k-of-n threshold signing for the `core` namespace;
   - `community/*` namespaces;
   - local overlays;
   - inter-registry mappings and the right to fork.
4. **Q4 Lane H:** security/hygiene hotfixes H1–H6 run now, in parallel with
   Phase 1.
5. **Q5 Formal methods:** run TLC in CI for the three key models, extended to
   multi-node with loss and reordering (OBP-RP, feed checkpoint, settlement
   quorum).
6. **Q6 Vision-tier freeze:** OBT, BCI, glasses, bot and extension code receives
   bug fixes only, no new features.

**Scope tiers.**

| Tier | Contents | Commitment |
|---|---|---|
| Core | P1 KU, P2 OBP, P3 KQL, P8 Storage, P10 surfaces, P6 as assistant | Production quality for the pilot |
| Extended | P4 PoMV end-to-end, advanced P7 OBKG, Mobile, advanced Lens | Only after pilot evidence |
| Vision (non-normative) | Transferable P5 OBT, P9 BCI, glasses, interplanetary, extension, bot | Documentation only; code frozen |

**Consequences.**

- `MASTER_PLAN.md` gains the `UPG-*` workstream (Phase 1 `UPG-IDEA-01..12`,
  Phase 2 `UPG-SPEC-01..12`, Lane H `UPG-H1..H6`, Phase 3 `UPG-CODE-*`).
- `PROGRESS.md` remains the only live ledger.
- Status wording changes from "Prod-Readiness" to "implemented, unreviewed"
  until external review and field tests pass.
- This decision does not change D-050 Git authorization or the existing
  consent/trust/mobile contracts.
- It does not claim that any qualification gate has passed.

## D-075 — Second five-round autonomous continuation and cross-track switching rule

On 2026-11-26 the owner instructed running five consecutive checkpoints
automatically and asked when work switches to another task track ("Tự động thực
hiện 5 lượt. Khi nào thì qua nhánh task khác ?"). Execution switches tracks
immediately when (1) CI on `main` reports a failure/flake, or (2) `KU-SEM-001`'s
remaining deterministic host-bounded `SEM-F03` mechanical repair surface
(`references: cycle`) finishes, moving into open `D-044`/`D-050` parity/hygiene
slices across Desktop (`08`/`09`/`20`), CLI (`06`/`09`/`20`) and Web (`07`/`20`)
without entering owner-gated tracks (`ARCH-10` mobile per `D-054`, `ARCH-14` new
VPS/NAT, `D-063` two physical machines, operator Registry release signing
`D-012`, `KU-ENC-003` formal qualification, live v2 host activation, or `M6`/`M7`).

- **Round 1 (CI Windows `base-v1-projections` QUIC loopback timeout):** GitHub
  Actions run `45834415573` (`8a06857`) failed on Windows at
  `vnext_distributed_pomv::tests::public_use_over_one_two_five_paths_is_counted_once_and_survives_restart`
  (`Elapsed(())` at the 10 s helper deadline while 209 `onebrain-node` tests ran
  concurrently with heavy redb compaction tests; local debug run alone takes
  ~10.4 s). Raised test-only loopback QUIC poll deadlines in
  `vnext_distributed_pomv.rs` (`wait_acknowledged`, `wait_event_sources`) and
  `vnext_distributed_kql.rs` from 10 s to 30 s (`10 ms` poll interval and all
  production/runtime budgets unchanged).
- **Round 2 (`KU-SEM-001` `references: cycle` bounded omission — 18th and final
  `SEM-F03` mechanical repair slice):** when claim `i` is flagged
  `references: cycle`, its cyclic `references` entries join the bounded
  `references` repair only when omitting all cyclic references of claim `i`
  clears `references: cycle` on that claim without adding any issue or losing
  source coverage (for example, when `via` stays covered by a symmetric
  `contrast` link or bound role); non-cyclic sibling references stay
  byte-identical and in order, partial cycle drops and substitutions are
  rejected, and claims whose omission would uncover `via` do not dispatch. With
  all 18 mechanical `SEM-F03` host repairs merged, remaining `KU-SEM-001` items
  require model evaluation or versioned contracts, so Rounds 3–5 switch tracks.
- **Round 3 (Track switch to Task 08/09/20 Desktop `/ku` parity, `t23`):**
  locked Desktop parity in `src/onebrain-desktop/tests/lifecycle.rs` across both
  stock local-only Desktop (`ku_start::provision_local`, `tauri://localhost`
  CORS, normal + degraded missing-Registry restart) and opt-in networked Desktop
  (`OneBrainNode` `VNextProductRuntime`) for `D-057` (new manual `LOCAL_ONLY`
  draft seeded from an accepted Public KU's statement text without adopting or
  mutating the Public KU), `D-058` (`describe_ccids` display-only reverse
  Registry lookup + `503` degraded refusal), `D-059` (`share_preview` read-back
  before/after confirm), and `D-062` (unexpired prepared Public KU share
  surviving full sender Desktop `Supervisor::shutdown()` + restart on a new
  process generation and ephemeral port before `Network`-lane fence and single
  confirmation). Native WebView click-through remains optional.
- **Round 4 (Task 06/09/20 CLI `/ku` read-only editor parity, `t24`):** added
  `onebrain ku summary` (`workspace_summary`) and `onebrain ku semantic
  --object-cid <64-hex>…` (`saved_semantic`, 1..64 CIDs) in
  `src/onebrain-cli/src/cli/ku.rs`, projecting the existing registered
  `POST /api/vnext/ku/editor` actions so CLI users have the same display-only
  workspace/share-network summary (`claims_network_completion: false`,
  `authorizes_reward: false`) and readable statement-text projection
  (`fidelity: "unassessed"`, `authorizes_reward: false`, unreadable CIDs fail
  closed like `get`) as `/ku` Web and Desktop, with no new route, DTO or wire
  field.
- **Round 5 (Task 07/16/20 Web `oxlint` React Hook and Fast Refresh CI hygiene,
  `t25`):** eliminated all 8 `oxlint` warnings in `src/onebrain-web` that emitted
  GitHub Actions warning annotations on every `foundation-contract` CI run by
  splitting `debugLog.ts` (`DebugEntry`, `subscribeDebug`, `logDebug`) out of
  `DebugConsole.tsx` so component files export only components, and fixing
  `react-hooks/exhaustive-deps` / cleanup ref-mutation patterns in
  `KuReviewDraft.tsx`, `Settings.tsx`, `useNotifications.ts` and `KqlEditor.tsx`
  without changing runtime behavior, DTOs, routes or UI text.

## D-074 — Five-round autonomous continuation and bounded SEM-F03 slice selection

On 2026-11-26 the owner instructed running five consecutive checkpoints and
automatically choosing the best bounded option whenever a choice is needed
("chạy liên tục 5 lượt . nếu cần phải lựa chọn, hãy tự chọn cái nào tốt nhất").
Each selected slice stays within the approved `KU_SEMANTIC_SELECTION_PROFILE_V2`
and MVP boundaries (deterministic host-derived finite local choices only, full
revalidation, no model run, no fidelity claim, user host stays v1, no consent,
trust, wire, DTO, mobile-authority or claim-boundary change).

- **Slice 1 (`ellipses: absent_or_ambiguous`):** a bound ellipsis whose `surface`
  or `borrowed` selector fails unique resolution while its bound `subject` or
  `argument` quote resolves uniquely in the claim scope joins the bounded
  `ellipses` repair with omission as its sole finite choice (keeping the bound
  role as an explicit quote with no reconstruction asserted; `role_binding`
  surface rebinds require `borrowed` to resolve uniquely; ellipses whose bound
  role quote itself does not resolve uniquely do not dispatch).
- **Slice 2 (`references: target_absent_ambiguous_or_self`):** a reference whose
  `to` selector does not resolve to one unique addressable target of the emitted
  `target_kind` in another claim joins the bounded `references` repair when
  finite local choices exist, narrowing `to.quote` only to a contiguous
  whitespace-bounded token run of the emitted `to.quote` itself (keeping any
  emitted `to.within`) that resolves uniquely outside any resolved `via` span to
  a single target of that `target_kind` in another claim (group/branch targets
  must belong to a bound, structurally valid OR group) without creating a
  reference `cycle`; unflagged `to`/`via`, `target_kind` and count stay fixed.
- **Slice 3 (`alternatives: group_ambiguous`):** an OR group whose emitted
  `group.quote` fails unique resolution in the claim scope (with
  `exclusivity: unspecified` and no incompatible conjunction/contrast cue) joins
  D-073's bounded `alternatives` quote-rebind repair when finite local choices
  exist, rebinding `group.quote` only to an exact bound `argument` of the same
  claim that is a contiguous whitespace-bounded token extension of the emitted
  `group.quote`, unowned by sibling groups, resolving `cue`, ordered disjoint
  `branches` and `borrowed` uniquely with no new issue or coverage loss.
- **Slice 4 (`alternatives: incompatible_or_cue` in mixed quotes):** a bound,
  uniquely resolved OR group flagged `incompatible_or_cue` whose `group.quote`
  also contains a lexical OR cue (`hoặc`/`or`) and whose ordered disjoint
  `branches` and any `borrowed` reconstructions resolve cleanly joins D-071's
  bounded `alternatives` cue repair when finite local choices exist, replacing
  `group.cue` only with an exact whitespace-bounded lexical OR token of
  `group.quote` that resolves uniquely inside `group.quote` strictly between
  adjacent branches with no branch overlap, new issue or coverage loss; group
  count, `quote`, `exclusivity`, `branches` and `borrowed` stay fixed (narrows
  only D-064's "quotes with an OR cue stay unrouted" clause for cleanly
  branch-split mixed quotes).
- **Slice 5 (`<qualifier>: predicate_overlap` reverse trim):** when a qualifier
  in `frequency`, `negation`, `condition`, `time`, `location`, `modality` or
  `approximation` contains the already-selected claim `predicate` at a leading
  or trailing whitespace boundary (and `predicate` itself has no trim choice),
  it dispatches a bounded repair on that qualifier role alone when finite local
  choices exist, trimming only the leading or trailing `predicate` at a
  whitespace boundary when the remaining substring resolves uniquely in the
  claim scope with no new issue or coverage loss; qualifier count, order,
  unflagged qualifiers, `predicate` and legacy uncovered-cue repairs stay
  unchanged; mid-span or sub-word overlaps do not dispatch.

## D-073 — Bounded bound-argument rebind for OR-group `argument_binding` (SEM-F03 narrow)

On 2026-11-26 the owner chose the recommended KU-SEM-001 item: alternatives issue
`argument_binding` (`group.quote` equals none of the claim's `arguments`)
dispatches the bounded `alternatives` repair when finite local choices exist. A
flagged group whose emitted `quote`, `cue`, ordered disjoint `branches` and any
`borrowed` reconstructions resolve cleanly may only rebind `group.quote` to an
exact bound `argument` of the same claim that is a contiguous whitespace-bounded
token extension of the emitted `group.quote`, is not already bound by another
group of the claim, and preserves unique `cue`, branch and `borrowed` resolution
with no new issue or coverage loss. Unflagged group quotes, group count, cues,
exclusivity, branches and borrowed text stay fixed; unbound quotes and sub-word
slices are rejected; full host revalidation applies. Groups without a valid
bound-argument rebind do not dispatch. Supersedes only the fixed-`quote` rule of
earlier `alternatives` repairs for flagged repairable groups. Deterministic tests
only; no model run, no fidelity claim, user host stays v1.

## D-072 — Bounded narrowing for an unresolved reference cue (SEM-F03 narrow)

On 2026-11-26 the owner chose the recommended KU-SEM-001 item: references issue
`cue_ambiguous` (`via` does not resolve uniquely in the claim scope) dispatches a
bounded `references`-only repair when finite local choices exist. A flagged
reference may only narrow `via.quote` to a contiguous whitespace-bounded token
run of the emitted `via.quote` itself that resolves uniquely in the same scope
(any emitted `via.within` kept) and overlaps no resolved `to` span. Unflagged
`via` selectors, reference count, `to` selectors and target kinds stay fixed;
tokens outside the emitted `via.quote`, target tokens and sub-word slices are
rejected; full host revalidation (no new issues, no coverage loss) applies.
References with no valid run (absent cue or repeated single-token cue) do not
dispatch. Deterministic tests only; no model run, no fidelity claim, user host
stays v1.

## D-071 — Bounded narrowing for an unresolved OR-group cue (SEM-F03 narrow)

On 2026-11-26 the owner chose the recommended KU-SEM-001 item: alternatives issue
`cue_ambiguous` (`group.cue` does not resolve uniquely inside `group.quote`)
dispatches the bounded `alternatives` repair when finite local choices exist. A
flagged group may only narrow `cue` to a contiguous whitespace-bounded token run
of the emitted `cue` itself that resolves uniquely inside `group.quote` and
overlaps no located branch span. Unflagged group cues, group count, quotes,
exclusivity, branches and borrowed text stay fixed; tokens outside the emitted
`cue`, branch tokens and sub-word slices are rejected; full host revalidation (no
new issues, no coverage loss) applies. Groups whose quote does not resolve, or
with no valid run (absent cue or repeated single-token cue), do not dispatch.
Supersedes only the D-061/D-064 rule that kept `cue` fixed, for flagged
repairable cues. Deterministic tests only; no model run, no fidelity claim, user
host stays v1.

## D-070 — Bounded narrowing for an unresolved comparison cue (SEM-F03 narrow)

On 2026-11-26 the owner chose the recommended KU-SEM-001 item: comparison issue
`cue_ambiguous` (`cue` does not resolve uniquely in the claim scope) dispatches
the bounded `comparisons` repair when finite local choices exist. A flagged
comparison may only narrow `cue` to a contiguous whitespace-bounded token run of
the emitted `cue` itself that resolves uniquely in the claim scope. Unflagged
cues, comparison count, properties, target kinds and targets stay fixed; tokens
outside the emitted `cue` and non-whitespace character slices are rejected; full
host revalidation (no new issues, no coverage loss) applies. Cues with no unique
local token run (absent cues or duplicate single-token cues) do not dispatch.
Supersedes only D-067's "`cue_ambiguous` does not dispatch" clause (and D-065's
fixed-cue rule for flagged repairable cues only). Deterministic tests only; no
model run, no fidelity claim, user host stays v1.

## D-069 — Bounded downgrade for an out-of-scope explicit comparison target (SEM-F03 narrow)

On 2026-11-26 the owner chose the recommended KU-SEM-001 item: comparison issue
`explicit_target_scope` (an explicit target that resolves but lies outside the
claim's evidence span or inside a term owned by another claim) dispatches the
bounded `comparisons` repair. The only finite choice is D-067's downgrade to
`target_kind: unspecified` with that target omitted; `target_unspecified` is the
sole new issue revalidation admits. The target is never re-scoped, substituted
or rebound; cues, other claims and in-scope comparisons stay fixed. Supersedes
only D-067's "`explicit_target_scope` stays unrouted" clause. Deterministic tests
only; no model run, no fidelity claim, user host stays v1.

## D-068 — Bounded omission for a self-referencing ellipsis (SEM-F03 narrow)

On 2026-11-26 the owner chose the recommended KU-SEM-001 item: ellipsis issue
`self_reference` (a bound ellipsis whose surface resolves to the very span it
borrows) dispatches the bounded `ellipses` repair. The only finite choice is
omitting that ellipsis; the bound subject/argument stays an explicit quote, no
surface or borrowed text is substituted, unflagged ellipses stay byte-identical
and in order, and full host revalidation (no new issues, no coverage loss)
applies. Self-references whose spans do not resolve uniquely do not dispatch.
Supersedes only D-066's "`self_reference` alone does not dispatch" clause.
Deterministic tests only; no model run, no fidelity claim, user host stays v1.

## D-067 — Bounded downgrade for an unresolved comparison target (SEM-F03 narrow)

On 2026-11-26 the owner chose the recommended KU-SEM-001 item: comparison issue
`target_absent_or_ambiguous` (explicit or implicit-candidate target that does not
resolve uniquely) dispatches the bounded `comparisons` repair. The only finite
choice is `target_kind: unspecified` with that target omitted; no target is
invented, substituted or re-resolved and cues stay fixed. Narrow revalidation
exception: the resulting `target_unspecified` is the only new issue admitted
(honest, still reviewable); no coverage loss. `cue_ambiguous` and
`explicit_target_scope` do not dispatch. Deterministic tests only; no model run,
no fidelity claim, user host stays v1.

## D-066 — Bounded repair for ellipsis role binding (SEM-F03 narrow)

On 2026-11-26 the owner chose the recommended KU-SEM-001 item: ellipsis issue
`role_binding` (surface is neither the claim subject nor an argument) dispatches
one bounded `ellipses` repair. A flagged ellipsis may only be omitted, or have its
surface rebound to an exact bound subject/argument that is a contiguous
whitespace-bounded token extension of the emitted surface and resolves uniquely
in the claim scope outside the borrowed span. Borrowed text is fixed; unflagged
ellipses stay byte-identical and in order; nothing is added; full host
revalidation (no new issues, no coverage loss) applies. `self_reference` alone
does not dispatch. Deterministic tests only; no model run, no fidelity claim, user
host stays v1.

## D-065 — Bounded repair for comparison binding errors (SEM-F03 narrow)

On 2026-11-26 the owner chose the recommended KU-SEM-001 item: comparison issues
`property_binding` and `unexpected_target` dispatch one bounded `comparisons`
repair. A flagged property may only be rebound to the exact claim predicate, and
only when the two are contiguous whitespace-bounded token extensions of one another
(unrelated properties do not dispatch). A target emitted with `target_kind:
unspecified` may only be omitted; `target_unspecified` stays visible. Count, cues
and target kinds are fixed; no target is added, substituted or marked explicit; full
host revalidation (no new issues, no coverage loss) applies. Deterministic tests
only; no model run, no fidelity claim, user host stays v1.

## D-064 — Bounded repair for a conjunction cue in an OR group (SEM-F03 narrow)

On 2026-11-26 the owner chose the recommended KU-SEM-001 item: `incompatible_or_cue`
(an OR group whose cue is `và`/`and`/`nhưng`/`but`) dispatches one bounded
`alternatives` repair whose only finite choice is omitting that whole group. The
exact group quote stays the claim's bound argument; no conjunction/contrast
operator is asserted. Kept groups stay byte-identical and in order; relabelling the
cue, partial branch removal or substituting a group is rejected, and full host
revalidation (no new issues, no coverage loss) applies. Groups whose quote also has
an OR cue, whose quote is not a bound argument, which do not resolve uniquely, or
which contain a resolved reference target do not dispatch. Narrow exception to the
"repairs cannot remove previous branches" rule for this case only. Deterministic
tests only; no model run, no fidelity claim, user host stays v1.

## D-063 — Opt-in private-LAN bind for the `/ku` share network (DEV-ONLY)

On 2026-11-26 the owner chose the recommended task 20 backlog item: let two real
machines on the same private network try the D-045 Public KU share. A normal host
may bind its `/ku` OBP-RP listener to a private LAN address only with a second
explicit opt-in (`--ku-network-allow-lan` / `network.allow_private_lan: true`) on
top of `--ku-network-bind` / `network_opt_in`. Allowed: loopback (unchanged) or,
with the LAN opt-in, an IPv4 RFC 1918 address (10/8, 172.16/12, 192.168/16) or an
IPv6 unique-local address (fc00::/7). Unspecified (`0.0.0.0`, `::`), public,
link-local, multicast and other addresses stay refused. Only a host whose live
share runtime was started with the LAN opt-in may prepare a share to a private-LAN
peer address; every other host (and the isolated `ku_peer_demo`) keeps the
loopback-only peer rule. The authenticated HTTP API/Web stay on `127.0.0.1`.
Hosts print a DEV-ONLY warning: devices on that LAN can reach the listener and
attempt OBP-RP handshakes; only explicitly confirmed Public KUs are sent. No NAT
traversal, relay, public-Internet exposure, firewall change, platform/network
qualification, consent, trust, wire or DTO change. Supersedes only the
"loopback-only" wording of the D-045 normal-host share network.

## D-062 — Prepared Public KU share survives normal-host restart

On 2026-11-26 the owner chose the recommended task 20 backlog item: persist the
normal host's prepared D-045 Public KU share so an unexpired preparation is not lost
on restart. `KuStore` seals only the prepare inputs plus a digest of the exact
returned preview in its journal (`ku_public_share_prepared_v1`) before returning the
preview; after restart `share_preview`/`share_confirm` re-derive it from the caller's
current saved view (access recheck) and accept it only when unexpired and
digest-identical. Expiry (900 s), the 16-item bound, single-use confirmation (durable
record deleted before confirming) and the explicit confirm gesture are unchanged;
restart never confirms or sends. Supersedes only the "restart discards it" wording of
the D-045/D-059 normal-host flow; the isolated peer demo stays in memory. No consent,
trust, wire, DTO or claim-boundary change.

## D-061 — Bounded repair for OR branch scope and order (SEM-F03 narrow)

On 2026-11-26 the owner chose the recommended KU-SEM-001 item: `branch_scope_or_order`
in an OR group dispatches one bounded `alternatives` repair when finite host-local
choices exist. When all branches already resolve uniquely and disjointly inside
`group.quote` outside `cue`, only permuting those existing branches (with their own
`borrowed` fields intact) into source byte order is allowed; when a branch surface
fails unique resolution inside `group.quote`, overlaps `cue`, or overlaps another
branch, only flagged branches may replace `surface` with one unique whitespace-bounded
token run inside `group.quote` outside `cue` (and outside fixed sibling spans).
Group/branch counts, `quote`/`cue`/`exclusivity`, and unflagged surfaces or
reconstructions stay byte-identical; repaired groups must pass left-to-right
non-overlapping validation and full host revalidation, while unrepairable duplicate
or ambiguous-cue groups do not dispatch. Deterministic tests only; no model run,
no fidelity claim, user host stays v1.

## D-060 — Bounded repair for borrowed text outside other branches (SEM-F03 narrow)

On 2026-11-25 the owner chose the recommended KU-SEM-001 item: borrowed text in
an OR group that is not taken from another branch dispatches one `alternatives`
repair. The owner's example (`Máy dùng pin hoặc điện`, predicate `dùng` borrowed
into branch `điện`) surfaces as `borrowed_ambiguous` (text outside the group), so
both that code and `borrowed_outside_other_branch` route here. For
each flagged branch the host derives finite choices: drop `borrowed` (the branch
keeps only its exact surface) or one whitespace-bounded token run of another
branch surface that resolves uniquely inside that branch. Group/branch counts,
surfaces, quote/cue/exclusivity and every unflagged reconstruction stay
byte-identical; the model chooses, the host enforces and fully revalidates.
Deterministic tests only; no model run, no fidelity claim, user host stays v1.

## D-059 — Read-only prepared-preview read-back (`share_preview`) before CLI confirm

On 2026-11-25 the owner chose the recommended option for the task 20 backlog item
"prepared-preview lookup at confirm": add one read-only editor action
`share_preview { prepared_id }` that returns the exact stored `share_prepared`
preview of a live prepared share (rechecking caller access to the saved KU;
expired/unknown → `prepared_share_missing`; never consumes, enqueues or sends).
`onebrain ku share confirm` prints that preview before asking for the typed
prepared_id (`onebrain ku share preview` exposes it alone). Existing DTOs and the
`/ku` Web flow stay unchanged. No consent, delivery, trust or claim-boundary change.

## D-058 — Display-only reverse Registry lookup (`describe_ccids`)

On 2026-11-25 the owner chose the recommended option for the task 20 backlog item
"reverse lookup CCID→label": add one read-only editor action
`describe_ccids { ccids: [≤64 hex] }` that returns the canonical name from the
host's active Registry (or `null`). Existing DTOs stay unchanged. `/ku` Web shows
the label next to CCIDs and the CLI adds `onebrain ku describe`. The spec addendum
states it is display-only: not verification, fidelity, adoption or reward. No
Registry trust, distribution or claim-boundary change.

## D-057 — `/ku` Web may seed a new manual private draft from a received Public KU

On 2026-11-20 the owner chose option (p) with its stated boundary: on `/ku` Web a
button on an accepted Public KU (receiver local public store) may prefill a **new**
manual private draft, only for the supported shape of one predicate with one text
literal. Only the text literal is copied; the Public predicate CCID is shown as a
hint and the matching Registry candidate is marked, but the user still picks their
own host-admitted private `source_ref`, enters a label, explicitly selects a
concept, previews and explicitly saves. The result is a separate `LOCAL_ONLY` KU
with `fidelity=unassessed`; nothing is auto-adopted, the Public KU is not changed,
no provenance link to it is recorded and no reward is authorized. No host/API,
Registry or claim-boundary change.

## D-056 — Opt-in DEV-ONLY synthetic Registry for first-run contributor bootstrap

On 2026-11-19 the owner chose task 20.C first-run (one bootstrap command with
prerequisite checks and readable errors) and then the recommended Registry
option: add an explicit `--dev-demo-registry` mode that creates, outside the
repository, a tiny synthetic signed and activated Concept Registry (water, liquid
and a few other concepts) signed by a fresh OS-random DEV signer that is held in
memory and discarded. It is labeled DEV-ONLY: not operator Registry trust, CCIDs
incompatible with real releases, and saved KUs are demo data. The bootstrap also
creates secrets, a sample private source and host config so `/ku` runs from a
fresh clone. Without that flag the default still requires an independently
trusted, operator-supplied real Registry. This narrows the earlier "no bundled
fake Registry" statement to the real-host path only; no Registry is committed,
and real Registry distribution, trust and production gates are unchanged.

## D-055 — Mechanical mobile authority repin for the ARCH-11 blob-store move

On 2026-11-09 ARCH-11 slice 3 (`2149c8f`) moved `blob_storage.rs`/`blob_layout.rs`
from `ku-kql` into the new `onebrain-blob-store` crate. The hash-pinned mobile
technical architecture linked `../../src/ku-kql/src/blob_storage.rs`, so the mobile
validator failed on a broken local link. The owner chose the recommended option:
change only that link to `../../src/onebrain-blob-store/src/blob_storage.rs` and
repin the document sha256 plus `authority_set_sha256` in
`mobile_build_contract_v1.json` and `mobile_build_evidence_v1.json`. No mobile
architecture semantics, guard, work package or evidence claim changed.

## D-054 — ARCH-10 pauses after the boundary map; MVP Web follow-up resumes

On 2026-11-08 the agent mapped what keeps `ku_product`/`base_runtime` out of a
mobile-safe core ([MASTER_PLAN — ARCH-10 boundary map](MASTER_PLAN.md#arch-10-mobile-safe-core--boundary-map-2026-11-08-proposal-awaiting-owner)):
one 33-module dependency cycle and six cut edges (E1–E6), roughly 6–7 bounded
slices before `onebrain-mobile-core` can reuse the KU/Base runtime under the
unchanged guard. The owner chose the recommended option: ARCH-10 is **Deferred**
after slice 1 (`0b6d8d0`) and the map. Work returns to the paused task 20 `/ku`
Web D-045 follow-up under the D-044 MVP priority. The map stays as the starting
point when ARCH-10 resumes; resuming, or relaxing the mobile guard, needs a new
owner direction. No code, guard, mobile authority or claim boundary changes.

## D-053 — ARCH-10 starts with the shared archive; full node reuse waits for a mobile-safe core

On 2026-11-08 the agent ran the mobile preflight for ARCH-10 and found a real
conflict. D-051 §2 asks `onebrain-mobile-core` to reuse the node core instead of
its own draft/archive code. The pinned mobile authority does not allow that yet:
implementation plan §2.3 permits only a narrow dependency graph, and evidence
`MOB-02-RUST-DEPENDENCY-ISOLATION` (`verify_mobile_rust_dependency_graph.py`)
forbids `onebrain-node`, `ku-ai`, `ku-net`, `onebrain-protocol` and `tokio`.
After ARCH-09 the default `onebrain-node` build still pulls `ku-ai`, `ku-net`,
`ku-encoder`, `ku-mediator`, `onebrain-protocol` and `tokio`. The owner chose the
recommended option:

1. **Do now:** `onebrain-mobile-core` drops its mobile-only `archive.rs`
   (`OBARV001`) and uses the shared `onebrain-archive` crate (`OBARV002`; v1 is
   accepted for authenticated inspection only). Mobile work package `MOB-03`,
   IDs `MOB-DAT-006/007/008`. No screen, component or pattern change. The guard
   stays unchanged.
2. **Keep:** mobile `draft.rs` stays mobile-owned. It is the Limited-mode
   encrypted raw-draft/share-spool store (`MOB-CAP-001/002`) and has no
   canonical node equivalent.
3. **Later:** mobile reuse of the KU product/Base runtime (`MOB-ENC-001..004`)
   waits for a further-split core crate that does not pull `tokio`, `ku-net`,
   `ku-ai` or `onebrain-protocol`. This stays a recorded follow-up step of
   ARCH-10. Changing the mobile guard instead would need a new owner decision,
   an ADR and new manifest/evidence digests.

This does not change mobile authority documents, product scope, qualification,
consent or private/save/share boundaries.

## D-052 — Mixed-version legacy/vNext concurrency applies to legacy-compat opt-in nodes

On 2026-10-18 the owner delegated the open ARCH-02 question: “bạn hãy quyết định
thay tôi”. The frozen
[MIXED_VERSION_RUNTIME_ROLLBACK_PROFILE_V1](../../specs/vnext/MIXED_VERSION_RUNTIME_ROLLBACK_PROFILE_V1.md)
§1 says the legacy TCP/JSON listener and the vNext QUIC listener MUST run
concurrently and that vNext failure/rollback MUST NOT disable legacy TCP, local KQL
or offline knowledge access. The agent decision is:

1. **Scope.** §1 governs a node operating in mixed-version mode, i.e. one whose
   operator explicitly enabled legacy compatibility (`legacy_tcp_listener` =
   `loopback`/`all_interfaces`, CLI `--legacy-seed-compat --legacy-tcp-listener`).
   A node without that opt-in has no N-1 peer to stay compatible with, so it keeps
   the unauthenticated legacy listener closed (ARCH-02 default `disabled`, D-051).
   Reason: an always-on unauthenticated listener contradicts the D-051 security
   priority, while the profile's purpose is safe coexistence/rollback for nodes
   that actually serve legacy peers.
2. **Invariants kept for opted-in nodes.** Both listeners run concurrently on real
   sockets; vNext failure, kill or `rollback_vnext_runtime` never changes the
   legacy setting or closes the legacy listener; the N-1 wire corpus stays
   byte-exact; legacy records gain no vNext authority. Existing evidence:
   `legacy_tcp_and_vnext_quic_exchange_concurrently_on_real_loopback` (legacy
   exchange still works after vNext rollback) and
   `frozen_n_minus_one_tcp_json_corpus_is_byte_exact`.
3. **Invariants kept for every node.** Local KQL and offline knowledge access never
   depend on any network listener or vNext lane state.
4. **Not changed.** The frozen file and its hash stay unchanged; this entry is the
   interpretation record. A future revision belongs in a new profile version.
   Making the legacy listener default-on again, or letting vNext state toggle it,
   requires a new owner decision. Deployments/harnesses that still need N-1 peers
   must set the opt-in explicitly; no live host was rechecked for this entry.

This resolves the open owner question recorded with ARCH-02. No code, wire format,
qualification, consent or mobile change.

## D-051 — Architecture review priorities, shared mobile runtime and KQL direction

On 2026-10-18 the owner reviewed the
[architecture review](outputs/ARCHITECTURE_REVIEW_2026-10-18.md) and answered its
three open questions: “ưu tiên 1 và 2”, mobile “dùng chung”, and for KQL “bạn hãy
lựa chọn tốt nhất”, asking that the result be recorded in the MASTER_PLAN backlog.

1. **Priority.** ARCH-01 (relay outer-auth challenge/nonce lifecycle) and ARCH-02
   (fence the unauthenticated legacy TCP/JSON listener) come before further task 20
   D-045 Web follow-ups. The paused Web step stays recorded and resumes afterwards.
2. **Shared runtime for mobile.** Mobile reuses the same Rust service
   implementations as CLI/Web/Desktop (KU product service, Base runtime, archive,
   OBP runtime modules) through a desktop-agnostic node core instead of
   reimplementing them in `onebrain-mobile-core`. The node core must not pull in the
   desktop HTTP/WS server, Tauri state, desktop paths/budgets, the Ollama provider or
   a permanently listening listener, consistent with the mobile architecture reuse
   boundary (no mobile-only fork of canonical behavior). This requires splitting
   `onebrain-node` first (ARCH-09). Mobile implementation is not authorized by this
   entry; it still follows `src/onebrain-mobile/AGENTS.md`, the mobile build contract
   validator and MOB work-package/spec updates.
3. **KQL direction (delegated; agent choice).** The legacy textual KQL is frozen as
   a local, read-only, honestly labelled query surface: it is corrected but not
   extended. The single vNext investment path is to give `vnext_semantic_index`
   (with the existing exact matcher) a real consumer as the persistent structured
   index behind KU product search. The other unconsumed vNext KQL modules and
   `graph_storage` move behind an `experimental` cargo feature (kept, not deleted),
   and their spec status becomes “library-only, not wired”. `/api/vnext/kql/needs`
   is labelled hash-derived until a bounded FIND→NeedIR compiler exists.
   Distributed/multipath KQL stays with M6.

This changes ordering and direction only. No qualification, networking default,
consent, private/save/share or mobile build claim changes. Items are recorded as
ARCH-01..14 in [MASTER_PLAN](MASTER_PLAN.md#architecture-remediation-backlog-d-051).

## D-050 — Publish Registry diagnostics; standing merge/push authorization

On 2026-10-04 the owner authorized merge/push of the reviewed Registry package
and its handoff updates into main, and stated: “tôi luôn cho phép merge/push,
không cần hỏi lại.” This is standing Git authorization for OneBrain work:
agents should integrate scoped, checked work and its coordination updates
without asking for merge/push approval again. It supersedes D-010's separate
owner-instruction requirement and historical per-package no-publication limits
for this Git operation. Preserve unrelated dirty/untracked/unmerged work and
verify actual remote state; publication must still be recorded accurately.
Product/runtime/trust/consent/mobile authority and qualification claims retain
their existing contracts. Git permission does not alter those contracts.

Registry merge `2b14b231bf59c9254b620149f349ea18fe5b9cc8` has parents `3de6a11`
and `6bc146c`; its tree exactly matches the reviewed tip and contains only the
five reviewed files, including implementation/guide `645c6bc`. Main was pushed
and directly verified on origin at 15:29 Asia/Saigon. The accompanying docs
closure records this owner direction and synchronizes the parent checklist,
checkpoint/ledger/overview and root AGENTS.md. Post-merge vNext/whitespace and
exact tree/parents PASS; focused runtime results are reused without code changes.
All 18 incoming files were restored/retained byte-for-byte before closure edits;
task23, 15 untracked paths and the exact 108 preparation additions remain outside
integration commits. Qualification `4a8f29d`, source branches and detached worktree
are retained. Broader Registry acquisition/composition and first-run remain open.

## D-049 — Merge and publish the reviewed new-dataset secrets helper

On 2026-10-04 the owner explicitly authorized merging the reviewed helper package
into main and pushing origin. Merge `ea92e8a693d33d7cc16cc8f3bea910773bb7ccdd`
has parents `04906dd` and `f3780c7`; its tree exactly matches the reviewed tip.
It integrates helper `b73e684` and scoped integration review `f3780c7`. The merge
was pushed and directly verified on origin/main. The accompanying docs closure
records this instruction and synchronizes checkpoint/checklist/ledger/overview.

This closes only task 20.C's initial Vault-key/API-token creation helper and its
existing guide/CONTRIBUTING/review records. OS randomness and exclusive creation
serve a new dataset; existing custody is retained. Windows ACLs remain operator
managed and pair writes non-transactional, with no cleanup/resume/rotation.
Registry provisioning, normal host composition and product sharing remain backlog.
Runtime, private/save/share and model/NAT qualification are unchanged. All 17
incoming files were restored byte-for-byte before closure edits; task23, 108-line
preparation additions and 15 untracked paths remain outside integration commits.
Qualification `4a8f29d`, source branches and detached worktree are retained.

## D-048 — Merge and publish the reviewed manual provisioning package

On 2026-10-04 the owner explicitly authorized merging `ac83f2a..4d01775`
into main and pushing origin. Merge `403bbbb8258ca48a46b95a5009a54f660962b89b`
has parents `ac83f2a` and `4d01775`; its tree exactly matches the reviewed tip.
The merge was pushed and verified directly on origin/main. The accompanying
docs closure records this instruction and synchronizes task/checkpoint/overview.

This integrates task 20's three manual provisioning diagnostic follow-ups:
request-file/JSON, source/output setup and later governance/source writes, plus
their scoped guide/review/handoff records. Partial custody is retained and retry
requires a new destination; writes remain non-transactional. It does not complete
broader Registry/secret provisioning, normal host composition or product sharing.
Consent, private/save/share and qualification flags remain unchanged. All 17
incoming dirty/untracked paths were restored byte-for-byte before closure edits;
task 23, its 108-line preparation history and all 15 untracked paths remain outside
integration commits. Qualification `4a8f29d` and source branches are retained.

## D-047 — Merge and publish the reviewed first-run fixes

On 2026-10-03 the owner explicitly directed merging `f2c0baf` and `1c4c78a`
into main, pushing origin, and preserving all uncommitted preparation, untracked
files and the qualification branch. Merge `cbb7d58606b721a3a9d729d9626e88ba2664e676`
has parents `49e529f` and `1c4c78a`; its tree exactly matches the reviewed tip.
The merge was pushed and verified directly on origin/main. The accompanying
docs closure records this instruction and synchronizes task/checkpoint/overview.

This integrates only the five reviewed Registry/config/token/Vault-key/source
diagnostic and empty-catalog slices within task 20. It does not complete broader
Registry/secret provisioning, normal host composition or product share projection.
The existing private/save/share boundaries and qualification flags remain intact.
ENC-003 preparation and its branch at `4a8f29d` remain outside the merge;
the first-run source branch at `1c4c78a` is retained.

## D-046 — Accept, merge and publish the concept MVP tasks 09/20

On 2026-10-02 the owner explicitly accepted the bounded MVP for KU-QA-001 and
INT-KU-OBP-001 and directed merging commits `8de723d` and `0b050a4` into main,
pushing origin, and preserving preparation and the qualification branch.
Merge `8d064c4dd3c3b35c4838b606d6e6dc455af5f0f4` has parents `689efd5` and
`0b050a4`; its tree exactly matches the reviewed MVP tip. The merge was pushed
and verified directly on `origin/main`. The accompanying closure commit records
this owner decision and updates the existing task ledger/checkpoint/overview.

Tasks 09/20 are Merged within D-044/D-045's Windows local/manual/operator-demo
scope. Existing focused happy-path/build/test results are reused; the post-merge
vNext validator passes. This does not grant model/NAT/platform/production
qualification, default rollout or mobile implementation. Registry/host onboarding,
product share projection and source/author/fidelity proof remain contributor
follow-ups. ENC-003 preparation artifacts and the qualification branch at
`4a8f29d` remain intact and outside the MVP merge; the MVP branch is also retained.

## D-045 — Explicit Public KU experiment for task 20

On 2026-10-01 the owner explicitly accepted the proposed boundary in
[task 20.A](tasks/20-INT-KU-OBP-001.md#a--integration-seam-and-proposed-disclosure-boundary-2026-10-01):
prepare a new Public object from an authorized saved semantic root, require a
separate exact confirmation before durable outbound transfer, retain the private
KU/source, and inspect matching Public bytes/CID with transport-only provenance.
This is a bounded experiment under D-044. It does not promote the old private
ObjectCID, disclose its source/provenance journal, grant author/fidelity/adoption/
Use/reward authority or change model/NAT qualification. No default rollout,
new Feed event or wire schema is authorized. The task section is the reviewed
experimental disclosure contract; its implementation state remains in PROGRESS.

## D-044 — Runnable concept MVP first; one plan and one progress ledger

On 2026-09-28 the owner directed updating unfinished work across main, unmerged
branches and unpublished changes; avoiding fragmented subtask documents; and
shipping a working open-source MVP to test whether the idea is feasible. A
single maintainer should establish the shared architecture and a useful example
that contributors can extend. Exhaustive tests and formal evidence collection
must not prevent that first demonstration.

This decision supersedes the execution priority and MVP acceptance requirements
in D-021, D-043, the previous MASTER_PLAN and tasks 09/20/23 where they made
KU-ENC-003 strict qualification a prerequisite of the concept MVP:

- Move KU-ENC-003 to **Deferred**, retaining its real technical/input gaps and
  `model_qualified=false`. Reviewer provenance, blind holdout/run locks, multiple
  model families, statistical grading and resource qualification remain criteria
  for future qualification claims, not prerequisites for an experimental demo.
- Start with KU-QA-001's small runnable local journey, then INT-KU-OBP-001's
  two-node demonstration and contributor entry path. Reuse the accepted D-023
  experimental model lane with a few public/developer-owned examples and honest
  draft/needs-review states. Do not require a second model, independent reviewer,
  physical lab or signed evidence bundle to complete these MVP tasks.
- A manual/resolved draft remains the reliable save path. Demonstrate model
  proposals separately where canonical lowering is unavailable; do not present
  an unassessed draft as a validated/saved KU. Fix only concrete demo blockers.
- Use one primary host/surface and a small focused smoke set. Reuse existing
  component tests for other surfaces; defer exhaustive platform/NAT/soak/fault
  matrices. Basic preservation of saved data, explicit save/share and accurate
  success/error states remain part of a useful demo.
- MASTER_PLAN owns scope, dependency order and the contributor backlog;
  PROGRESS owns current state, branch/worktree inventory and results. Existing
  task files own bounded acceptance. README/NEXT_CONVERSATION are short pointers.
  Put substeps inside their parent task; do not create a new plan/report/prompt
  file for each attempt, branch or conversation. Reuse an existing task output
  only when results cannot fit a short ledger entry.
- D-010's mandatory branch-per-task, clean-main start, push-before-progress and
  merge-before-dependent-work rules are relaxed for local MVP implementation.
  Reuse suitable work in place and record its exact base/dependency. Preserve
  dirty/unmerged work. A branch is an implementation location, not a new roadmap.
  Actual commit/publication/merge state must still be recorded accurately; this
  planning request does not itself publish, merge, delete branches or alter hosts.

No protocol/SEM/authority or runtime policy is changed by this decision. Existing
source consent, private data boundaries and node-owned services stay in use.
Qualification flags remain honest and networking remains opt-in. Mobile work is
deferred from this desktop/local MVP and retains its separate build contract.
Do not ask the owner to approve this same prioritization again.

Earlier dated decisions below retain their historical scope. Current execution
is governed by this decision and the updated MASTER_PLAN/task acceptance.

## D-043 — Accept and merge KU-DESK-001

On 2026-09-24 the owner approved the reviewed Desktop tip `bf3edb1` and
explicitly directed merging `codex/ku-desk-001-workflow` into main and pushing
main under D-010, while retaining the review branch. Merge
`6449446c3e538b8c97dbed2fdfb15c138e68a0c8` was pushed and verified on
`origin/main`; the retained branch remains at `bf3edb1` on origin. Post-merge
Windows lifecycle tests passed 8/8 default and 10/10 feature-enabled, and the
feature Desktop build and vNext contract validator passed.

This acceptance closes KU-DESK-001 only. It does not qualify live WebView,
real OS sleep, macOS/Linux lifecycle or model quality. KU-ENC-003 remains
Blocked and `model_qualified=false`; no KU-QA-001 or INT-KU-OBP-001
acceptance, default OBP networking, mobile work, remote host action or branch
deletion follows from this decision.

## D-042 — Accept and merge OBP-MIG-001

On 2026-09-24 the owner stated “tôi sẽ đồng ý duyệt tất cả những đề xuất của
bạn, bao gồm review” after the published OBP-MIG-001 review checkpoint and its
pending D-010 Git closure were presented. This accepts the task 19 review and
authorizes its proposed merge/publication. The validated retained branch
`codex/obp-mig-001-retire-legacy-seed` was merged as
`0604b55aab6341a65eb1e782e85d8eb812351aa1`. Record publication only
after `origin/main` contains that merge and its handoff closure.

This acceptance is limited to OBP-MIG-001. It does not activate default OBP
networking, retire legacy data/configuration or trust, change any live host,
claim consumer-NAT qualification, approve mobile work, or authorize future
task merges. Keep the task branch for rollback and audit.

## D-041 — Close functional QA and advance past consumer NAT qualification

On 2026-09-24 the owner instructed: “hãy làm những việc cần làm để hoàn thành
qualification consumer NAT . nếu 3 vps không đủ thì bỏ qua luôn để mà làm tiếp
hoàn thành task hiện tại để làm task kế tiếp”. The two-VPS admission already
establishes that the available VPS cannot demonstrate ordinary consumer NAT;
there is also no supported product host assembly on them. Do not spend another
run or weaken the scenario oracle to call them consumer hosts. Skip this
qualification gate for the current task, while retaining the unrun scenarios
and an explicit `consumer_nat_qualified=false` claim.

This instruction closes OBP-QA-001 under the approved D-039/D-040 functional
criteria and directs progression to its dependent task. Under D-010, finish
the validated QA branch, publish it, merge it into main and then start
OBP-MIG-001 on its declared branch. Record actual Git results only after they
exist. The separate exact-candidate Linux P5 qualification remains intact.
No default networking, model tuning, platform qualification or remote-state
change is authorized by skipping consumer NAT.

## D-040 — Accept OBP-QA-001 functional review

On 2026-09-24 the owner stated “tôi duyêt review” after the D-039 functional
acceptance result and test scope were presented. This accepts the OBP-QA-001
functional review. Task 18 remains in `Review` until a separate Git closure
instruction and actual closure occur. No commit, merge, push, qualification
promotion or start of OBP-MIG-001 follows from this review acceptance.

The result retains its stated limits: the two-consumer-network scenarios and
native platform observations did not run, while the separate Linux P5 V2
qualification on `c453f3e` remains valid. Networking stays default-off, and
the three-host staging, runs and durable state remain preserved.

## D-039 — Accept functional QA without strict external evidence

On 2026-09-23 the owner decided: “code, test tính năng hoạt động đúng thiết kế
là được, không cần nghiêm ngặt evident.” For OBP-QA-001, correct code and
functional tests of the accepted design are sufficient for review. The strict
two-consumer-network scenario collection in acceptance v1 is no longer a task
completion prerequisite. Record the actual test result and scope plainly;
local or VPS tests must not be described as ordinary consumer-NAT evidence.

The separate exact-candidate Linux P5 three-host qualification remains valid
and retains its own authority rules. This decision changes no protocol,
node-owned service ownership, default-off networking, tuning or platform claim.
Keep old staging and runs. OBP-MIG-001 remains unstarted in this continuation.
See [functional acceptance v2](outputs/OBP_QA_001_FUNCTIONAL_ACCEPTANCE_V2.md).

## D-038 — Use two existing VPS for the product scenario attempt

On 2026-09-23, after being told the available three P5 machines are VPS rather
than ordinary consumer hosts, the owner directed: “hãy dùng 2 trong 3 vps .
3 vps đso đang ở mạng độc lập với nhau”. This selects the existing independent
VPS networks for a scoped product staging attempt without requesting new SSH
approval. It does not itself provide a node-owned product host assembly, Linux
native Desktop lifecycle support or measurements of ordinary consumer NAT.
The [remote admission result](outputs/OBP_QA_001_VPS_PRODUCT_ADMISSION_20260923.md)
records those gates. Keep P5 qualification distinct, the accepted scenario
oracles unchanged, default networking off and OBP-MIG-001 unstarted.

## D-037 — Approve descriptor-history correction; prioritize real happy case

On 2026-09-23 the owner accepted the concrete correction proposal and said
“đồng ý duyệt. Mục tiêu mau chóng chạy happy case.” This extends task 18 to the
shared verified-history admission path, probe/P5 input bindings and focused
regressions in [the additive profile](../../specs/vnext/P5_DESCRIPTOR_HISTORY_ADMISSION_V1.md).
Continue necessary local candidate preparation and previously authorized scoped
three-host execution toward the happy case. Preserve failed runs and durable
floors. No Git push/merge, default networking, tuning, mobile or task 19.
Happy-case evidence must remain distinct from full qualification. Existing
SSH/sudo, D-036 placement reuse and same-key policy approvals remain in force.

## D-036 — Retain the owner-accepted three-physical-host placement evidence

On 2026-09-23 the owner explicitly clarified:
“trước đso đã chốt và gửi kèm thông tin 3 vps chạy trên 3 máy vật lý khác nhau rồi,
bạn không cần phải lấy lại bằng chứng đó. Tôi đã quyết định nội dung này.”

The existing three VPS placement on three separate physical machines is an
owner-accepted fact for this continuation. Reuse the previously supplied placement
information and retained evidence; do not require another provider contact,
placement collection or owner confirmation. This supersedes handoff language
treating new physical-placement evidence as an unresolved external prerequisite.

Keep original evidence bytes, dates and provenance. This decision is not a new
provider-issued document, a new measurement or provider-document verification.
Retain `owner-telephone-verified-provider-document-pending`; bind the accepted
evidence through the canonical V2 authority path for the current candidate.
Do not weaken a verifier or relabel old probes as current evidence.

Host-b clock correction, exact installed-generation/public exports, fresh relay
successor descriptors and possession probes, complete signed V2 admission and
actual session/fault/cleanup evidence remain technical work. The separate
two-consumer-network product scenarios remain unexecuted. No qualification,
default rollout, tuning, Git publication or OBP-MIG-001 follows from this decision.

## D-035 — Accept relay renewal correction and create QA candidate

On 2026-09-23 the owner answered “tôi đồng ý duyệt” to the reviewed
OBP-QA-001 relay renewal correction and explicit request to create a new commit
candidate on `codex/obp-qa-001-nat-canary`, rebuild and prepare fresh V2 authority.
This authorizes committing the retained QA package and correction on that branch.
Do not ask again for that review, candidate commit, D-029, SSH execution or the
same-key September 23–30 policy renewal. Keep old staging and attempts intact.
No merge, remote Git publication, default rollout or task 19 is included.
Signed session/faults still require the complete fresh exact-candidate V2 gate.

## D-034 — Merge and publish OBP-DESK-001

After accepting Desktop review under D-033, the owner explicitly instructed
“merge và push nhé”. This authorizes committing the complete reviewed local
OBP-DESK-001 changes, merging the retained Desktop branch into main and publishing
both branches. Record the actual merge only after it exists. D-033's pending Git
closure condition is satisfied by this instruction.

Preserve the original workspace and all retained branches. Advance the handoff
to OBP-QA-001, Planned, after the merge; do not start QA during this closure.
The accepted implementation limits remain. No live-host change, networking
activation, model tuning, mobile, qualification or default rollout is authorized.

## D-033 — Accept OBP-DESK-001 review

The owner stated “tôi đồng ý duyệt review” after the local Desktop implementation,
verification results and explicit platform limits were presented. This accepts
the reviewed OBP-DESK-001 implementation and its registered Desktop projection.
No further approval of the same implementation or D-029 transport is required.

The accepted scope uses one shared node-owned service, local credential handoff,
Windows lifecycle fencing, explicit process restart and durable client recovery.
The stated native WebView, real sleep/network-switch, other-OS and NAT qualification
limits remain. API/node/CLI and the live host remain unchanged.

This message approves review; it does not explicitly request commit, publication,
merge, branch deletion or next-task implementation. Under D-010 and the current
handoff, retain the local changes and record owner acceptance while the task stays
Review until an actual authorized merge exists. OBP-QA-001 remains Planned.
No networking activation, model tuning, mobile or default rollout is authorized.

## D-032 — Accept OBP-WEB-001 review and close the task

The owner stated “tôi đã duyệt review” after the completed Web implementation
and evidence were presented, then directed continuation after usage reset.
This accepts OBP-WEB-001 and its closure through commit, merge and publication.
Preserve the reviewed implementation and retained task branches. Record the
actual merge in PROGRESS once it exists; hand off OBP-DESK-001 as Planned.
This closure does not implement Desktop, activate networking, change the live
host or models, qualify platforms, or enable default rollout. D-029 remains
satisfied without another transport approval.

> Authority: owner-approved workstream direction, 2026-09-05.
> This file controls planning and product wording; it does not supersede a
> frozen protocol contract or founder directive.

The owner clarification in D-011 through D-014 was recorded on 2026-09-05
after this package was created. It revises the requested product direction.
D-014 explicitly requests a change to the earlier benefit-only OBT issuance
direction. It is not a claim that the frozen contracts or production ledger
already implement that change; the exact conflicting references and required
contract work are recorded in the KU authority audit.

## D-001 — Resume KU now

KU review and local product work may start immediately. OBP is not an
architectural blocker for local KU creation, validation, persistence, search,
inspection or revision.

## D-002 — Stabilize rather than redesign OBP

Authenticated sessions, scoped inventory, deterministic reconciliation,
persisted journals, multi-carrier behavior, outbound-first routing and the
permissionless relay are treated as implemented foundation components.

Changes to their canonical wire, authority or privacy semantics require a
specific defect, incompatibility or approved contract revision. Product work
must consume these boundaries instead of inventing parallel networking rules.

## D-003 — Productize OBP in a separate lane

The remaining desktop product gap is orchestration:

- node-owned Reachability Manager lifecycle;
- trusted-local bootstrap source configuration;
- bounded discovery and refresh;
- outbound relay reservations and target advertisements;
- automatic route selection, failover and durable outbox delivery;
- product API plus CLI/Web/Desktop presentation;
- product-level two-node NAT and outage acceptance.

This work remains opt-in/default-off until its gates pass.

## D-004 — Seeder and relay terminology

Allowed wording:

> Anyone can self-host a compatible vNext relay/rendezvous service. Bootstrap
> sources are replaceable discovery hints, not identity or knowledge roots of
> trust.

Forbidden wording:

- “`onebrain-seed` is the production vNext seeder.”
- “A seed or relay cannot be malicious.”
- “Inclusion in a directory makes a relay trusted.”

`onebrain-seed` is a legacy TCP/JSON prototype. The supported vNext direction
is `onebrain-relay`, signed bootstrap manifests, signed relay/peer invitations,
authenticated PEX, rendezvous/DHT records and local cache.

## D-005 — Exact malicious-infrastructure claim

Allowed wording:

> A malicious seed, mirror or relay can deny service, return bounded junk,
> delay, drop, duplicate, reorder or censor traffic and observe available
> metadata. It cannot by itself impersonate an expected NodeID, alter accepted
> canonical content undetected, terminate the inner authenticated OBP session
> as the target, or acquire content/feed/policy/knowledge authority.

No document or UI may promise absolute Sybil prevention, global traffic-analysis
resistance or guaranteed availability.

## D-006 — Bootstrap and seed independence

A new Internet node may initially use DNS, a public IP, signed bootstrap
manifest, manual invitation, file, URL or QR to locate a first source. DNS/IP
is location only; source/relay/peer identity is verified independently.

After admission of other sources, nodes may learn routes from authenticated
PEX, rendezvous/DHT records, cached descriptors, provider leases and signed
reachability advertisements. Loss of the first bootstrap source must not alter
identity or local usefulness.

A completely new node with no address, cache, invitation, nearby peer or
reachable bootstrap path cannot discover a disconnected network. Product copy
must state that limitation honestly.

## D-007 — NAT and bidirectional connection

Ordinary nodes must not require a public IP, port forwarding, UPnP, router/NAT
changes or inbound firewall configuration. Both peers may create outbound
reservations to permissionless relays and obtain a bidirectional authenticated
OBP carrier.

The public endpoint requirement belongs to relay operators. An offline or
suspended target without a live reservation cannot promise immediate delivery;
work remains a durable pending intent. The optional ciphertext mailbox remains
a separate pending gate.

## D-008 — Shared product surfaces

CLI, local Web and Desktop must project one node-owned KU/OBP service contract.
They may have different presentation, but may not implement different authority,
consent, lifecycle, completion or error semantics.

## D-009 — Release boundary

The repository has production-reference evidence under the Base owner waiver,
not an unrestricted claim that every product/platform lane is production-ready.
Strict Base qualification, default enablement, general operator rollout,
Windows/macOS outbound-first qualification, mobile and browser lanes remain
separate decisions.

## D-010 — Merge and branch policy for this workstream

D-044 supersedes the mandatory branch/push/merge sequencing below for local MVP
work. D-050 now grants standing merge/push authorization; do not request it again.
Branch deletion still requires its own scope.
The original policy is retained here as historical context.

Each task uses its declared `codex/` branch. Completion means the branch is
validated and pushed with an updated handoff ledger. Merge and local branch
deletion require explicit owner instruction. Accepted tasks are merged before
dependent tasks branch, unless `MASTER_PLAN.md` explicitly permits parallel
work.

## D-011 — Deterministic identity after semantic normalization

The owner explicitly selected: "Cùng ngữ nghĩa chuẩn hóa → cùng CID".
AI and rule-based extraction must converge to the same semantic content
identity when their normalized semantic representation is identical under the
same versioned canonical profile. This is not a promise that arbitrary models
interpret the same natural-language text identically.

Registry standardization alone is insufficient. The product contract must
name the semantic identity boundary, supported normalization rules, unresolved
concept behavior and cross-encoder conformance evidence. Source/model/node/run
provenance remains separate from semantic identity. Existing generic ObjectCID
bytes, which include disclosure, references and other envelope fields, must
not silently acquire a different meaning. Existing alternative interpretations
and original immutable bytes remain preserved.

## D-012 — Regular Registry releases and node-assisted distribution

The owner requires a standard Concept Registry updated regularly, obtainable
from publisher servers and other nodes. The target must retain signed immutable
releases, exact release verification, CCID stability, atomic activation and
offline usability with an already active valid release.

The large release currently has distribution policy
`MIRROR_OR_OFFLINE_ONLY_NO_OBP_GOSSIP`. Peer-assisted package/chunk transport,
release discovery, update cadence, delta compatibility and historical release
reproducibility need explicit contract coverage before implementation. A peer
or mirror supplies bytes; it does not acquire release-signing or KU authority.
No particular update interval or network transport is approved by this entry.

## D-013 — Delegated encode and independent verify work

The owner requires nodes without a local AI encoder to request encoding from
capable nodes, and capable nodes to opt into automatically discovering and
claiming eligible encode/verify work. A local rule-based route remains useful
within its supported domain.

The target consumes the capability Definition/Manifest/Offer/Permit/Execution
separation and blind fidelity attempts. Worker participation does not imply
unrestricted source access or publication. Job ownership, bounded claims,
expiry/reassignment, restart recovery and signed work evidence need a product
contract; legacy encoding gossip is not accepted as its vNext implementation.

## D-014 — Direct OBT issuance for accepted encode/verify work

The owner explicitly selected: "Phát hành OBT trực tiếp từ encode/verify".
The requested reward trigger is accepted encoding or verification work, without
waiting for a later BenefitEvent. Do not replace this requirement with a
fee/bounty or a benefit-contingent ContributionReceipt.

This changes the earlier benefit-only issuance direction in Research Baseline
§1.5, §3.1 and §3.5, and requires a versioned canonical economic amendment to
the current no-reward boundaries in FID-001 §6, FID-002 §6 and FID-003 §5.
The owner has resolved the direction; the issuance mechanism remains to be
specified. No additional confirmation of this same choice is required.

Acceptance evidence must feed a separate reward-authorization/ledger boundary;
a returned result or signature is not itself mint authorization. Define work
admission, accepted correct verification (including evidenced mismatch),
duplicate-work/replay handling, correlated-worker abuse, bounded issuance,
disputes and partition-safe settlement before enabling payouts. Exact amounts,
formula, supply policy and finality mechanism remain open, not inherited from
legacy raw-text-length or agreement-bonus rules.

OBT must still not become KU truth, fidelity, discovery or adoption authority.
Local KU operations remain usable when rewards are unavailable. This direction
does not enable a production wallet/network lane or authorize rewriting legacy
history. KU-REV-001 records the amendment and gaps; implementation requires
explicitly scoped specification and implementation tasks beyond that audit.

## D-015 — KU product contract accepted

After review of KU-CON-001 at `b5956e8e3d27598d118c0529ac416e54549b981e`,
the owner answered "đồng ý" on 2026-09-05. This accepts KU-PC-A, KU-PC-B and
KU-PC-C in [the KU product profile](../../specs/vnext/KU_PRODUCT_WORKFLOW_PROFILE_V1.md)
and the merge of the reviewed task.

- KU-PC-A: separate SemanticContentCID under `semantic-content/1`, with the
  exact finite normalization and private provenance separation in profile §2;
  existing ObjectCID and legacy bytes retain their meanings.
- KU-PC-B: the shared local workflow, 11 operations and 18 bounded DTOs,
  private save and explicit prepare/confirm/reconcile semantics.
- KU-PC-C: immutable predecessor/successor artifacts with a private local
  revision journal, preserving concurrent successors without replicated
  supersession authority.

Domain registration, golden equality/separation vectors, generated Base
payload registration and compatibility history remain required technical
gates before runtime dispatch. Acceptance does not allocate unspecified
numeric IDs, routes or WS events or enable an implementation/rollout lane.
D-012–D-014 retain their separate required distribution, work and economic
specification dependencies. Do not ask the owner to approve KU-PC-A/B/C again.

## D-016 — KU-RUN-001 registration scope accepted

On 2026-09-05 the owner answered "đồng ý" to the concrete registration scope
extension recorded in PROGRESS.md at `9fb94dd`. KU-RUN-001 now includes the
approved semantic domain and golden vectors, generated Base KU payload/DTO
registration, append-only history and compatibility revision, and corresponding
validator changes, followed by the original runtime implementation and gates.
No further approval of these prerequisite changes is needed. Existing task
exclusions and default-off network policy remain in effect.

The owner also reports owning the Internet domain `onebrain.live`. This is
infrastructure context for later separately scoped hosting/discovery work;
it does not change the cryptographic `semantic-content/1` domain or authorize
DNS, deployment, listener or rollout changes in KU-RUN-001.

## D-017 — Shared local encoder framework and KU-RUN acceptance

On 2026-09-06 the owner approved the completed KU-RUN-001 task and requested
research plus task coverage for a shared local/personal-AI encoding framework.
The owner described the earlier move from model-controlled tools to structured
extraction followed by workflow-controlled execution, with improved observed
speed. That observation is owner history, not a fresh measured benchmark.

AI proposes concepts, relations and grounded structured fields. Workflow owns
tool selection/calls, Registry lookup, validation, compilation and persistence.
The framework must support different models and resource-limited platforms
without loosening semantic or authority rules. Exact normalized-semantic
identity remains D-011; equal raw text across different models is a convergence
target to measure, not a newly approved canonical equivalence rule.

The [research and overlap map](outputs/KU_ENCODER_FRAMEWORK_RESEARCH.md)
identifies a shared framework gap beyond KU-RUN-001 and beyond completed
AI-001/AI-003/FID components. Add KU-ENC-001/002/003 for contract, shared runtime
and qualification; reuse MOB-06 for mobile providers and physical-device
evidence. Supplement API and cross-surface tasks rather than duplicating their
semantics. Research candidate schemas, budgets and thresholds still need the
normal contract task; this decision does not freeze unspecified fields.

KU-RUN-001 acceptance is recorded against implementation `b608a82` and handoff
tip `0d50550`. The owner did not explicitly request merge or branch deletion in
this message, so both remain pending. This follow-up changes research/backlog
documentation only, not the accepted runtime or mobile implementation.

## D-018 — Encoder framework direction and task sequence accepted

After the research/backlog checkpoint `e513552`, the owner answered
"tôi đồng ý". This accepts the proposed shared framework direction and the
KU-ENC-001 → KU-ENC-002 → KU-ENC-003 sequence, including reuse of MOB-06 and
the updated API/QA dependencies. Do not request approval of that direction
again. KU-ENC-001 now has an accepted design brief; its precise schema,
compiler coverage and measurable qualification thresholds remain its outputs.

The accepted boundary is grounded model proposals with workflow-owned tools,
Registry resolution, validation and canonical compilation. Exact identity is
guaranteed for equal validated semantics under the same profile; cross-model
raw-text convergence is measured. Limited hardware does not relax these rules.

This acceptance does not explicitly instruct a merge, branch deletion,
deployment or mobile implementation. The prepared KU-RUN branch remains
available for the explicit merge step required by the handoff instructions.

## D-019 — KU-ENC-001 contract accepted after owner review

The owner stated "tôi đã review và đồng ý" after the KU-ENC-001 handoff at
`e4c1bb6`, accepting reviewed contract commit `a6f0a00`. This accepts the
[shared extraction framework](../../specs/vnext/KU_EXTRACTION_FRAMEWORK_PROFILE_V1.md),
its six closed DTO schemas, vi/en prompts, supported/unsupported semantic
surface, source/Registry bindings, compile rules, resource/lifecycle policy,
private evidence contract, corpus and predeclared qualification gates.

Do not request approval of this contract or the D-018 direction again.
The accepted bundle is preserved byte-for-byte; its creation-time
`contract-review` metadata is superseded for approval status by this decision.
Production integration remains KU-ENC-002 and measured model/resource
qualification remains KU-ENC-003, with existing mobile ownership unchanged.

This message accepts the reviewed task. It does not explicitly instruct a
merge or branch deletion under D-010. Keep the task in Review with owner
acceptance recorded until its merge exists on main; the earlier explicit
merge instruction applied to KU-RUN-001.

## D-020 — KU-ENC-002 accepted and closed

After reviewing implementation `16408c6` and handoff tip `a687600`, the owner
stated: "tôi đẫ review và đồng ý. hãy hoàn thành task này, task kế tiếp tôi sẽ
mở conversation mới để thực hiện ."

This accepts KU-ENC-002 and directs completion of the current task, including
its merge and handoff closure. Fresh focused tests and contract gates passed;
merge `dc04b71b48b27588800b682ef1e71d4506945db1` is on `origin/main`.
The accepted [implementation evidence](outputs/KU_ENC_002_IMPLEMENTATION.md)
retains its explicit source-planner, unit/review-authority and qualification
limits. Acceptance does not qualify a real model/device or enable default rollout.

KU-ENC-003 is the next planned task. The owner will open its new conversation;
do not start qualification, create that branch or dispatch another task during
this closure. No branch deletion was requested.

## D-021 — Prioritize an early open-source concept / MVP

The owner stated that the project needs a concept/MVP soon so contributors can
see it and participate; the initial author should not attempt to perfect the
whole system alone. This is a delivery-priority direction, not acceptance of
unmeasured encoder quality or a change to canonical semantics.

Use a small, runnable local KU journey as the first product milestone. The
existing dependency graph already permits KU-API-001 after KU-RUN-001 and
KU-ENC-002, followed by KU-WEB-001. KU-ENC-003 is a qualification dependency of
KU-QA-001, not an entry dependency of API/Web implementation. Keep qualification
work from unnecessarily blocking that product path. The initial demonstration
can expose supported no-LLM/manual draft work and honest unresolved states;
arbitrary-text AI readiness requires the existing qualification evidence.

Suggested demonstration: create a local draft, preview and validate it, save
explicitly, then search and inspect the saved KU. Provide runnable instructions,
known limits and bounded contribution opportunities. Defer additional product
surfaces and broad capability claims from this first demonstration, without
marking their tasks complete or changing their eventual acceptance criteria.

The owner also reports two newly collected workbooks, each with 100 sources,
and supplied only their column headers. Both have matching machine field names
in `Nguon` and `Nhan_truoc_encode`; explanatory text differs by language. The
new workbook contents, independence, reviewer status and locked hashes have
not been inspected. Keep them separate from the development examples and
annotation exercises already reviewed in this task.

This checkpoint records the priority and available product path. It does not
start another implementation task, close KU-ENC-003, enable a model, merge a
branch or deploy a product.

Owner follow-up: the owner answered "tôi đồng ý" to starting KU-API-001, then
KU-WEB-001. KU-API-001 is authorized now; dependent Web work follows the accepted
API merge. The qualification branch is retained separately; no merge, deployment
or default AI enablement is authorized by this direction.

## D-022 — KU-API-001 accepted and merged; Web handoff next

The owner reviewed implementation `29c34d1` and handoff tip `423b7b8`, then
stated: "tôi đã review và đồng ý. hãy thực hiện. sau đó cập nhật tài liệu hand
off để tôi làm task kế ở conversation mới".

This accepts KU-API-001 and authorizes its merge and handoff closure. Fresh
API tests, generated Base projections, format and global contract checks pass.
Merge `3eba370df1df91627595e0acbf7645d94ea75276` is pushed to `origin/main`.
The accepted implementation retains its documented host-intake and real-model
qualification limits; no default rollout or model qualification is implied.

KU-WEB-001 is next under D-021. Leave it Planned for the owner's new
conversation, using branch `codex/ku-web-001-workflow` from updated main. Do
not begin Web implementation during this closure. Preserve the separate
KU-ENC-003 branch and private holdouts. No branch deletion was requested.

## D-023 — Experimental local Ollama MVP approved

The owner answered “tôi đồng ý bổ sung” to the concrete Ollama amendment at
`4a0a1bf`. KU-WEB-001 now includes text intake, installed-model selection
(initially `qwen3:8b`) and actual shared-workflow inference before full KU-ENC-003
quality qualification. Retain `model_qualified: false`, opt-in host activation,
technical resource/tokenizer/custody/validation/recovery controls and explicit
private save. This supersedes the blanket pre-qualification REST inference ban
only for this experimental host lane. It does not qualify a tuple or approve
mobile, default rollout, publication, merge, branch deletion or holdout use.
No further approval of this same exception is needed.

### D-023 follow-up — semantic guidance, longer experimental deadline and async direction

On 2026-09-07 the owner approved preserving detailed semantic analysis guidance
and examples for multiple related propositions, then requested a higher timeout.
The local experimental host uses a bounded 10-minute aggregate deadline, with
standard token/work/memory controls and unchanged qualification thresholds.
The owner also described the eventual product direction: consented KU encoding
and sharing run asynchronously so the user need not wait on the page. This is a
follow-up design requirement, not evidence that a durable background queue or
publication consent is implemented. Encoding consent and authorized publication
must remain separately enforced. The current local host retains explicit save
and no publication. No new task, merge, default rollout or holdout use is implied.

### D-023 follow-up — autonomous development tests and model portability

On 2026-09-08 the owner requested agent-run development tests for “Nước thường
sôi ở 100oC ở gần mặt nước biển” and “Xe oto cá nhân thường có 4 bánh”, without
repeated Web builds/manual owner testing. The owner prioritizes portable prompts,
instructions and task architecture for personal models of varying speed/ability,
with later AI-assisted verification of approximate proposals. This authorizes
bounded local development experiments and shared workflow fixes, not labeling
approximate/unverified proposals as canonical or Registry-resolved KU. Preserve
source, uncertainty and scope through later verification. The review-proposal
experiment is documented separately and does not silently expand the accepted
Candidate/SEM mapping, model admission, publication or qualification surface.

### D-023 follow-up — staged review drafts approved

On 2026-09-08 the owner approved the proposed implementation of semantic drafts,
host-owned identifiers/anchors/numeric mechanics, checked field-level repairs and
durable background jobs, with agent-run development tests before Web activation.
The additive [review-draft profile](../../specs/vnext/KU_REVIEW_DRAFT_PROFILE_V1.md)
records the scope and lifecycle. Drafts and reviewer suggestions remain private
unaccepted producer output. This approval does not collapse draft readiness into
canonical KU readiness or enable automatic publication/reward authority.

### D-023 follow-up — shared semantic selection and host mechanics

On 2026-09-09 the owner approved reducing model work to semantic selections,
host-owned JSON/defaults/anchors/numeric parsing, targeted repairs and separate
verification, explicitly requiring the common architecture to govern every
platform. The [shared selection contract](../../specs/vnext/KU_SEMANTIC_SELECTION_PROFILE_V1.md)
records the boundary and unassessed draft state. This authorizes the common
implementation and development tests; it does not qualify models, implement
mobile, authorize publication or change canonical KU/SEM semantics.

### D-023 follow-up — KU-SEM-001 private representation v2

On 2026-09-20 the owner approved the
[representation proposal](outputs/KU_SEM_001_REPRESENTATION_PROPOSAL.md) and
implementation: alternatives, ellipsis/reference, comparison and explicit versus
inferred provenance in a separately versioned private draft. Shared Rust semantics,
durable node lifecycle and unassessed status remain mandatory. V1 records remain
readable; unavailable old commitments cannot resume under changed code. This does
not approve canonical changes or bypass inspected headless evidence before host
activation. The active [v2 contract](../../specs/vnext/KU_SEMANTIC_SELECTION_PROFILE_V2.md)
records the bounded initial surface and unresolved cases.

## D-027 — Merge the retained baseline and continue routing

On 2026-09-21 the owner instructed “vây hãy merge rồi làm tiếp” in response
to the task-004 merge prerequisite. This authorizes committing the complete
retained KU/Web/CLI and OBP-001..003 working-tree baseline and merging it into
local main, then continuing OBP-PROD-004 on its task branch in the original
workspace. The previous no-commit/no-merge restriction is superseded for this
baseline. No remote push, live-host/network activation, model tuning or model
qualification is implied. Task 004 remains bounded by its existing contract;
public API work remains a subsequent task.

## D-025 — Accept OBP composition and authorize local lifecycle implementation

On 2026-09-20 the owner accepted the concrete OBP-PROD-001 proposal and replied
“Chấp nhận, triển khai tại local chưa merge” to the explicit contract-review and
task-002 merge-prerequisite question. OBP-PROD-002 may therefore be implemented
and tested on the complete original dirty tree before merge. This supersedes
its `001 merged` prerequisite for this local continuation. No commit, push,
merge, production activation or network opt-in was authorized. Frozen wire
contracts and the deferred discovery/routing/API task boundaries still apply.

## D-026 — Authorize local discovery orchestration before lifecycle merge

On 2026-09-20 the owner answered “Cho phép 003 local, chưa merge” after
reviewing the task-003 `OBP-PROD-002 merged` prerequisite. OBP-PROD-003 may
be implemented and tested on the complete original dirty tree before task 002
is merged. This exception is limited to task 003. Preserve all uncommitted
work, opt-in networking, frozen wire/authority semantics and the live host.
No commit, push, merge, model tuning or live networking activation is authorized.
Automatic routing and public API remain later tasks with their own prerequisites.

## D-024 — Accept the semantic foundation and advance product framework work

On 2026-09-20 the owner stated that this part is sufficient for now, prioritized
quickly building the framework for other functions, and asked for a new-conversation
handoff. Remaining defects/upgrades will be shared with open-source contributors.
This accepts the implemented KU-SEM-001 foundation for this development stage and
defers further fidelity tuning; it does not assert the failed cases are fixed.

Advance the continuation pointer to KU-CLI-001, the next dependency-ready planned
KU surface. Follow the [new-conversation handoff](NEXT_CONVERSATION.md); retain
[semantic gaps](outputs/KU_SEM_001_CONTRIBUTOR_BACKLOG.md) for later contributors.
Do not repeatedly request approval to move on or make semantic perfection a gate
for unrelated framework work. Preserve the complete original dirty working tree;
the older clean-main start rule does not apply to this continuation baseline.
No merge, push, publication, host activation, qualification or canonical change
is implied. KU-SEM-001 remains an accepted local implementation with deferred
quality work, not a merged task or a qualified model.


## D-028 — Merge routing and publish the retained baseline

On 2026-09-21 the owner explicitly instructed “Merge 004 và push tất cả luôn.”
This authorizes committing all retained task-004 changes in the original
workspace, merging OBP-PROD-004 into local main, and pushing main and the routing
branch to origin, including the complete D-027 baseline through task 003.
The original baseline at 3216f1d must remain an ancestor. This supersedes the
previous no-push restriction for this publication. It does not authorize model
tuning, live-host changes, networking activation or default rollout. OBP-API-001
becomes dependency-ready after the actual task-004 merge; no API implementation
is part of this merge/publication action.


## D-029 — Accept OBP local API transport

On 2026-09-21 the owner replied “chấp nhận đề xuất” to the concrete
OBP_LOCAL_API_PROFILE_V1 proposal and its REST/WS transport review request.
This accepts the six routes, unchanged 13 operation mappings, host capabilities,
input-reference boundary, durable command/reconciliation contract and separately
scoped aggregate WS projection. Implement OBP-API-001 on its existing local branch
and original retained workspace. No further approval of this transport is needed.
The accepted scope does not enable networking, change the live host or models,
authorize default rollout, mobile implementation or merge this task.


## D-030 — Merge and publish OBP-API-001

On 2026-09-22, after continuation verification at `c4aafb9`, the owner instructed
"merge và push tất cả". This authorizes merging the complete reviewed API branch
and publishing main plus all retained task changes. Implementation `de04a57`
merged without conflicts as `7d37a3066a561a38867352b3fab2e08387940ba6`.
The API branch is retained; no branch deletion was requested.

OBP-API-001 is Merged. Advance the handoff to OBP-CLI-001, Planned; CLI/Web API
merge prerequisites are satisfied. This closure does not start either task,
activate networking, change the live host/models, implement mobile or enable rollout.

## D-031 — Accept and close OBP-CLI-001

On 2026-09-22, after the local CLI implementation and evidence were presented,
the owner stated "tôi duyệt tất cả. hãy tiếp tục". This accepts the complete
reviewed OBP-CLI-001 work and directs its closure through commit, merge and
publication under the workstream policy. Preserve the original workspace and
retained branches. Record the actual merge in PROGRESS after it exists.

The accepted CLI scope is the 13 existing API operations plus metadata reconcile,
with host-issued input references/capabilities and exact confirmation/recovery
boundaries. No new raw intake, protocol operation, live-host activation, model
tuning, networking opt-in, mobile implementation or default rollout is included.
The next handoff pointer is OBP-WEB-001, Planned; this closure implements no Web UI.
