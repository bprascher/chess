# CR-46 — Correct c–c draw behavior with legacy journal recovery

**Status:** Approved for local B11 baseline; detailed G2 gate remains open  
**Baseline modified:** B10; proposed local B11 after approval  
**Gate:** `chess-ama`; critical process finding `chess-a0r.3.96`  
**Preparation:** `chess-a0r.21`; SE trace `.pm/GATE-115-SE-recovery-trace.md`; SA alternatives `.pm/GATE-115-SA-compatibility-options.md`

## Authority and current state

Brian previously selected Option B on GATE-115, authorizing compatibility analysis and a revised CR draft. The two read-only analyses are complete. On 2026-12-01, Brian accepted the SA recommendation, recorded as CR-46 Option A: approve this CR and authorize local B11 with legacy-tolerant replay and deterministic app recovery as the design direction. This approves the change request and bounded SE/SA contract work only. The c–c semantic change and tests ran before the required G2 decision; that sequence is recorded in GATE-115 and critical finding `.3.96` and will not be rewritten.

## Problem and proposed delta

The proposed domain correction prevents new c–c draw offers and rejects an old c–c `DrawOffer` during replay. Current app resume propagates the domain replay error and drops the valid-prefix outcome; it does not provide the SDD's documented `JournalUnreadable{recovered_moves}` / void route. For a structurally complete journal, source-byte preservation is an inference from the inspected path, not directly verified. The UI/export outcome is unverified. DAT-7's “longest intact run” and the App/Domain SDD recovery wording need explicit alignment for semantically invalid facts.

CR-46 proposes to: (1) keep new c–c offers denied at public policy and command-emission boundaries; (2) select and specify legacy-journal behavior; (3) align requirements, App/Domain SDDs, and traceability; (4) implement only after the G2 decision and local B11; (5) independently review and verify source preservation, recovery outcome, valid h–h/h–c behavior, and downgrade/rollback behavior. Existing code remains unaccepted until this sequence is complete. If the approved delta excludes the existing code, it must be reverted through the selected corrective plan.

## Compatibility alternatives

| Option | Behavior | Cost / risk |
|---|---|---|
| **A. Strict writers, legacy-tolerant replay plus deterministic app recovery (SA recommendation)** | Keep denying new c–c offers; allow the old fact through replay; define an app recovery rule that never strands a non-actionable c–c offer, preserves prior journal bytes, and follows DAT-7 for an intact prefix. | Lower journal migration complexity and best event-log continuity. Requires a precise resolution of the invalid pending-offer state, likely app/domain behavior change; downgrade must retain compatible replay. SA confidence medium-low until suffix patterns and UI path are checked. |
| **B. Strict writers and replay, app quarantine/recovery** | Keep replay rejection; add a typed app recovery outcome and a verified no-overwrite preservation/parking flow for the journal and reconciled Store row before the user chooses export, compatible resume, or void. | Clear fail-closed behavior, but larger app/store coordination and atomicity work. The Store reconciles records before domain replay; quarantine alone does not resolve the active row/slot. Disk-full, collision, crash, and retry behavior must be designed and verified. |
| **C. Defer/revert** | Do not approve the semantic correction; revert the unaccepted change and tests, retain the defect as open, and defer correction to a later approved plan. | Avoids selecting an unproven compatibility path now, but leaves the policy defect. Does not close `.3.96` until rollback and audit evidence are independently verified. |

**PM recommendation:** A, conditional on the SE/SA work defining a deterministic and user-recoverable app outcome that preserves the old journal bytes and does not silently resume a stuck state. Confidence: medium-low. The SE trace shows the current app error path conflicts with documented prefix recovery, while the SA analysis finds B needs unresolved Store/app atomicity. If the `.21.3/.21.4` proposals cannot meet those constraints, return to Brian before implementation with B's concrete park/quarantine design or C; do not treat A as preselected by this recommendation.

## Deferred work breakdown

Planning estimates only. All tasks remain deferred until CR approval and B11. The G2 gate remains human-controlled; classification must be revisited if detailed design crosses additional interface or stored-state thresholds.

| Item | Owner | Deliverable / acceptance | Estimate | Dependency |
|---|---|---|---:|---|
| `.21.3` Define DAT-7 and app recovery contract for semantic-invalid suffix | Systems Engineer | Controlled-change proposal for intact-prefix, invalid suffix, user outcome, byte preservation and verification criteria; trace DAT-7/RULE-5/NFR-2 and app/domain SDD mismatches. | 120 min | CR approval / B11 |
| `.21.4` Complete compatibility architecture and gate classification | System Architect | Select among A/B/C technical designs with app/store interfaces, failure atomicity, migration/downgrade, rollback, and G2/G3 classification; incorporate UNV-1..4 or state blockers. | 180 min | CR approval / B11; parallel with `.21.3` |
| **Human G2 gate** | Brian | Decide whether to approve the semantic change and selected compatibility design after `.21.3/.21.4`; unresolved conditions remain blocking. | Gate wait | `.21.3`, `.21.4` |
| `.21.5` Implement approved domain and app recovery contract | Software Engineer | Implement only approved B11 design; include command-path guard and actual resume/recovery outcome; prove original journal preservation and valid h–h/h–c behavior. | 360 min | G2 approval |
| `.21.6` Independently review compatibility implementation | Software Engineer, fresh Reviewer invocation | Review replay semantics, source preservation, Store consistency, failure cases, rollback/downgrade and focused tests; report residual risks. | 150 min | `.21.5` |
| `.21.7` Verify requirement trace and corrective process closure evidence | Systems Engineer | RVTM and integration evidence for selected contract; map tests to criteria and provide evidence needed to disposition `.3.96` without rewriting history. | 120 min | `.21.6` |
| **Human acceptance gate** | Brian | Decide whether GATE-115 passes and whether critical process finding corrective evidence is sufficient. | Gate wait | `.21.7` |

Estimated agent effort: 930 minutes (15.5 hours), excluding human gates; critical path `.21.3/.21.4` in parallel → G2 → `.21.5` → `.21.6` → `.21.7` → human acceptance. Contingency: 25% (232.5 minutes) for Store/app recovery and downgrade unknowns. Re-estimate after design alternatives are resolved.

## Risks and unresolved evidence

- Historical suffix distribution is unknown; verify fixtures/source availability and do not claim prevalence.
- Current UI/export mapping for `ResumeAppError::Replay` is unverified.
- Store reconciliation occurs before domain replay; quarantine/void must not leave the row and journal inconsistent.
- Exact file-byte preservation on the failing path is inferred and requires a byte/hash integration test.
- Downgrade behavior for affected journals is not specified.

## Decision record

**Selected: Option A.** Brian accepted the SA recommendation on 2026-12-01. This authorizes local B11 recording and opens the bounded SE/SA contract tasks. It does not pass GATE-115, approve final detailed design, authorize implementation, or close `.3.96`.

**Baseline recorded:** B11 at Beads branch `baseline-b11`; snapshot `.pm/baseline-b11.jsonl`. The baseline diff against `baseline-b11` is clean. Ready first: `.21.3` (Systems Engineer, 120 minutes) and `.21.4` (System Architect, 180 minutes), in parallel. Existing human G2 gate `chess-ama` waits on both tasks and blocks implementation `.21.5`; final corrective evidence gate `chess-26s` follows `.21.7` and blocks disposition of `.3.96`.

The unselected paths were:

- **B.** Strict replay plus quarantine as an alternate direction; not selected.
- **C.** Defer or reject CR-46 and handle the existing unaccepted code separately; not selected.

The three other B10 CR proposals remain outside B11: CR-45, CR-47, and CR-48 are unapproved. No Git commit, push, merge, or remote Beads sync is proposed.
