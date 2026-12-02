# GATE-115 human decision package

**Current review package:** `.pm/GATE-115-review-package-2026-12-01.md` (reconciled SE/SA v0.2, current full compliance and human choices).

**Status:** CR-46 Option A approved; B11 recorded; Brian selected choice 2; SE/SA v0.2 reconciliation is PM-accepted; gate remains open for G2/G3 review  
**Baseline context:** B11 (CR-46 modifies B10)  
**Gate:** `chess-ama` (blocks `chess-a0r.3.12.28`)  
**Technical change:** `docs/engineering/gates/GATE-115-chess-domain-c-c-draw.md`  
**Critical process finding:** `chess-a0r.3.96`

## Human decision update — 2026-12-01

Brian's exact response: “GATE-115: I approve choice 2; doc this decision, continue the Phase 3 work, and let me know when I need to review the SE/SA work.” Recorded in Beads decision `chess-a0r.21.9`.

**Disposition:** return the current Option A proposals for reconciliation before G2. The SE DAT-7 contract is reopened first; after PM verification, the SA architecture will be reopened and revised against the accepted SE contract. GATE-115 remains open; this decision does not pass G2, approve implementation, accept risk, or close `.3.96`. Brian will be asked to review when both revised artifacts are delivered and the PM's compliance and cross-consistency checks are complete.

## Prior G2 re-presentation — answered by choice 2

**Historical snapshot:** the status and compliance findings in this section were written before SE/SA reconciliation. They are superseded by `.pm/GATE-115-review-package-2026-12-01.md`.

Brian answered the prior request by selecting choice 2: return the design for SE/SA reconciliation before G2.

### Current proposal

The SA recommends strict prevention of new c–c draw offers, legacy-tolerant replay of historical offers, and deterministic recovery by the existing suspend/resume path. The recovered suspension should emit the domain-generated `DrawDropped` before suspension/resumption, preserve the original complete journal bytes as an exact prefix, and expose no writable session until journal and Store state agree. The SE proposal supports that direction and defines measurable tests, but retains unresolved questions about `DrawDropped` on cleanly suspended input, move-count conventions, front-end outcome, and whether recovery scope ends at a final `DrawOffer` or covers later suffix records. The two proposals therefore do not yet define one fully aligned contract.

### PM compliance verdict

**NOT READY to pass on the current evidence.** Full pre-gate review found the recorded critical process violation `chess-a0r.3.96`: the earlier implementation `.3.12.28` preceded G2 approval. The finding remains open and its corrective evidence gate `chess-26s` remains pending; this history cannot be erased. There is also a material SE/SA scope mismatch about records following the legacy offer. No GATE-115 or risk acceptance is inferred from the prior CR-46 Option A approval.

| Check | Result | Evidence |
|---|---|---|
| Gate integrity / sequence (C1, C15) | **Critical violation recorded** | `.3.12.28` preceded the required G2 decision; finding `.3.96` and gate `chess-26s` remain open. |
| Baseline integrity (C3) | **No unapproved structural delta found in B11 diff** | `bd diff baseline-b11 HEAD` reports only `.21.3`, `.21.4` status changes and the `chess-ama` gate record update; CR-46/B11 is recorded. |
| Acceptance evidence (C5) | **Pass for the two new analysis tasks** | Both tasks are closed with artifact paths and acceptance evidence in their close reasons. |
| Independence (C6) | **Pass for this design package** | SE contract and SA architecture are separate work orders and artifacts; neither claims human approval. |
| Findings (C8) | **Open critical remains** | `.3.96` is not closed; `chess-26s` blocks its disposition pending implementation and verification evidence. |
| Human decisions (C9/C11) | **No G2 pass or risk acceptance recorded** | CR-46 Option A approval is limited to B11 and analysis; gate `chess-ama` is still open. |
| Open findings (C8) | **One Critical and one Major** | Critical `.3.96` is the process nonconformance; Major `.3.12.27` is the original UT-APP-05 c–c policy/replay defect. Both remain open and block the old implementation path. |
| Dependency hygiene / churn (C12/C16) | **No cycle or orphan; duplicate candidates are template similarities** | `bd dep cycles`, `bd orphans`, and `bd find-duplicates`; stale human-owned `.3.77` remains in progress with an expired lease and was not reclaimed. |
| Tracker lint | **Minor legacy warnings** | `bd lint`: 6 issues / 7 warnings, including `.3.12.23` and older epic/decision templates. |

### Choices

1. **Approve the SA Option A design with conditions.** This authorizes implementation only after the human explicitly accepts that `.3.96` remains open for separate corrective evidence review. Conditions: reconcile the SE/SA suffix scope before coding; preserve and replay all valid history in the approved scope; prove the exact `DrawDropped`/suspend/resume sequence and source-byte prefix preservation; verify Store convergence, crash/retry behavior, front-end presentation, and supported downgrade before release. Resolving GATE-115 must not close `.3.96` or release-blocking evidence gate `chess-26s`.
2. **Return for reconciliation before G2.** Keep implementation blocked; direct SE/SA to produce one bounded contract covering clean suspension, recovered-move counting, valid suffix behavior, UI outcome, and byte preservation, then re-present the gate. The prior process violation remains recorded either way.
3. **Select strict replay plus Store-aware quarantine/parking.** Require a new detailed design for atomic Store/app parking, retry, rollback, and source preservation; this does not authorize implementation and may require a new G3 review if persistence changes.

**PM recommendation:** Choice 2, then re-present. Confidence: medium. The current proposals support Option A technically, but the scope disagreement and open critical process finding make a pass premature. This recommendation does not prevent Brian from choosing Option 1 with explicit acceptance of the stated conditions.

### Decision recording

Reply with **1**, **2**, or **3**, plus any conditions. Option 1 must explicitly acknowledge that `.3.96` remains open and that GATE-115 resolution is not its disposition. The PM will record Brian’s words and interpretation in Beads. No implementation dispatch, gate resolution, risk acceptance, commit, push, or remote sync is authorized by this package alone.

## Decision record and current position

Brian previously selected **B — Require a compatibility design first**; the read-only SE/SA analyses are complete. Brian then accepted the SA recommendation, recorded as CR-46 Option A. The local B11 baseline is recorded at branch `baseline-b11` and snapshot `.pm/baseline-b11.jsonl`. SE `.21.3` and SA `.21.4` have now closed with proposals. This does not pass GATE-115, approve the final design, authorize implementation, or resolve `chess-ama`. The implementation exists in the shared, unmerged worktree, but remains unaccepted. No retroactive approval is inferred.

## What changed and why this is at G2

The fix makes public `chess_domain::Policy::check` deny a synthetic c–c `DrawOffered` response with `DrawNotAvailable`, and replay rejects a c–c `DrawOffer` fact with the existing `WrongState` error. Architecture §4.4 prohibits c–c draws, but the public function's observable result changes for a supplied context, and an old journal with an illicit c–c `DrawOffer` now has a suffix that does not replay. The fresh System Architect review classified Q2=yes/G2 under SWE-001; the independent software review found no functional defect but did not approve the change.

The implementation and focused tests preceded the human G2 decision. The earlier PM work order treated this as G1; the fresh SA classification shows that dispatch was premature. Critical finding `.3.96` records this as a PM process nonconformance. That sequence will remain visible; no retroactive approval will be recorded.

## Initial G2 options (historical; Brian selected B)

| Choice | Consequence | Cost and risk |
|---|---|---|
| **A. Approve with conditions** | Approve the semantic correction in principle. PM drafts CR-46 to record the G2 change and baseline delta, and SE/SA define and review the handling of any existing journal containing an invalid c–c offer before release. Keep the present code unaccepted until the CR/new baseline, compatibility contract, independent review, and focused verification are complete. | Preserves the architecture rule and avoids silently accepting invalid c–c state. Requires change-control and compatibility work. Until that work is complete, an affected old journal may fail replay at the invalid fact; application-level preservation/quarantine behavior is not established. |
| **B. Require a compatibility design first (PM recommendation)** | Do not approve the change yet. Authorize an SE/SA analysis of at least two ways to preserve or quarantine affected journals while preventing new invalid c–c offers; include application recovery behavior, migration/rollback impact, and verification. Re-present GATE-115 with a CR-46 draft after that analysis. Keep code unaccepted and blocked. | Adds one analysis/review cycle and delays the fix. It gives you concrete legacy-journal behavior to review before deciding whether to approve the semantic change. No compatibility approach is assumed safe until reviewed. |
| **C. Defer or reject the change** | Keep the finding open and require the unapproved implementation to be reverted; preserve the UT-APP-05 failure as known work for a later approved change. | Avoids approving an unreviewed semantic change, but leaves the c–c policy gap and Phase 3 work blocked. Rework is required if the fix is pursued later. |

**Recommendation:** B, medium confidence. The focused code review passed, but the operational behavior for a pre-existing invalid journal was not traced through the application. A short compatibility analysis gives a complete basis for the G2 decision. Option A remains available if Brian explicitly accepts the stated journal risk and makes compatibility handling a release-blocking condition.

## Earlier process compliance snapshot (superseded by the G2 re-presentation above)

**Pre-gate result: VIOLATIONS — 1 critical process finding.**

| Check | Result | Evidence / action |
|---|---|---|
| C1/C15 gate integrity and sequence | **Critical violation** | `.3.12.28` implementation and tests ran before the required human G2 decision. Fresh SA review `.3.12.30` classified Q2=yes. Finding `.3.96` records the PM dispatch error; this gate remains open. |
| C3 baseline integrity | **Not ready** | `bd diff baseline-b10 HEAD` reports 40 issue changes. The specific GATE-115 semantic change was not covered by a G2 approval/CR before implementation; `.3.96` requires an explicit corrective path and no history rewriting. Other baseline deltas need routine follow-up classification. |
| C5 acceptance evidence | **Minor hygiene** | `bd lint` reports 6 issues / 7 warnings, including `.3.12.23` missing a Steps to Reproduce section and legacy epic/decision templates. |
| C6 independence | Pass for this change | SW implementation `.28`, independent SW review `.29`, and fresh SA review `.30` are separate tasks/invocations. Neither reviewer approved the human G2 gate. |
| C8 findings | Open and tracked | Major implementation finding `.3.12.27` remains open. Critical process finding `.3.96` remains open. No Major finding was closed as accepted risk. |
| C11 human-only actions | Pass | SA returned G1 approval; no agent or PM passed a human gate or accepted risk. |
| C12 plan/dependency hygiene | Minor exceptions | `bd dep cycles` and `bd orphans` are clean. `bd find-duplicates` reports 15 generic review-template similarities; no overlapping active deliverables were established. |
| C13 claim hygiene | Open human-owned lease | PM task `.3.77` is assigned to Brian with an expired lease. It was not reclaimed because the shared worktree may be in use by another model. The current SA task `.30` reported its result and is being reconciled. |
| Open gates | Awaiting human | Existing `chess-4wb` (AnalysisWorker G2) and `chess-n3k` (Phase 4 exit) remain open; new GATE-115 gate is `chess-ama`. CR-44 Option A approval did not resolve the separate G2 gate `chess-4wb`. |

The phase dispatch stop remains in force while GATE-115 awaits Brian's decision. Other Phase 3 execution remains stopped. Human acceptance gate `chess-26s` follows verification of the corrective path. No Git commit, push, or remote Beads sync was performed.

## CR-46 decision and baseline record

Read `.pm/CR-46-chess-domain-cc-draw-legacy-compatibility.md` for the approved change request and deferred work graph. Brian selected the SA-recommended direction: strict new writers with legacy-tolerant replay and deterministic app recovery, subject to SE/SA contract work and the separate human G2 gate.

| Choice | Outcome | Cost / risk |
|---|---|---|
| **A. Legacy-tolerant replay (selected direction)** | Baseline B11 is recorded; SE/SA define deterministic app recovery, then Brian reviews the G2 design before implementation. | Best event-log continuity, but only works if the legacy pending-offer state can be recovered without stranding a game. |
| **B. Strict replay plus quarantine** | Not selected; remains a fallback if A cannot meet recovery criteria. | More explicit fail-closed behavior, with higher Store/app coordination and atomicity cost. |
| **C. Defer/revert** | Not selected. | Would preserve the defect and require a separately approved rollback path. |

GATE-115 G2 gate `chess-ama` remains open. Its SE/SA dependencies `.21.3` and `.21.4` are closed; it blocks `.21.5` implementation. Corrective evidence gate `chess-26s` blocks human disposition of `.3.96` until `.21.7` is complete.

Only CR-46 is included in B11. CR-45, CR-47, and CR-48 remain unapproved B10 proposals. Baseline approval does not resolve any later G2/G3 or acceptance gate.

## Other pending Phase 3 human items

Other human items remain open and are not resolved by this package:

- `chess-4wb` / `.pm/CR-44-App-A-core-lifecycle-sequencing.md`: separate AnalysisWorker G2 decision. PM recommendation in the package is approve with conditions; the prior approval of CR-44 Option A only approved the change request/baseline, not this gate.
- `chess-a0r.22` / `.pm/CR-45-interrupted-store-set-aside.md`: approve/return/defer the CR-45 draft. The newer interrupted-set-aside finding disposition is resolved as Option A, but the CR itself is not approved.
- `chess-19w` / `.pm/CR-47-analysis-used-gameend-latch.md`: approve/return/defer the CR-47 draft. Finding Option A authorized the draft only.
- `chess-i82` / `.pm/CR-48-ut-app-16-think-ms-canonicalization.md`: approve/return/defer the CR-48 draft. Finding Option B authorized the draft only.

