# Chess B14 baseline record

**Status:** Recorded locally in Beads on 2026-12-02 (America/Chicago)  
**Source baseline:** B13  
**Approver:** Brian Prascher  
**Approval:** “I approve CR-50” (Option A)  
**Baseline pointer:** `baseline-b14`  
**Snapshot:** `.pm/baseline-b14.jsonl`  
**Current program baseline:** B14

## Approved change

CR-50 (`chess-a0r.3.103`) adds two bounded architecture tasks, estimated at 270 minutes total (4.5 hours):

1. System Architect verifies actual Store startup/persistence behavior and refines the GATE-115 recovery-intent feasibility and crash protocol (`.103.1`).
2. A fresh independent System Architect invocation reviews that refinement (`.103.2`).

Both tasks are open in dependency order. Approval gate `chess-y84` is resolved by Brian's recorded decision `.3.105`.

## Gate constraints

- GATE-115 G2 `chess-ama` remains open for later human review.
- Corrective acceptance gate `chess-26s` remains open; Critical finding `.3.96` is not waived or closed.
- Any G3 classification and approval remains a separate human decision before implementation if the durable manifest/state transition remains in scope.
- This baseline authorizes only the bounded architecture tasks. It does not authorize implementation or pass any GATE-115 gate.

## Recording and synchronization

- B13-stamped issues in the approved scope were advanced to B14; program metadata now sets `baseline_current=B14`.
- Local Beads version-control commit and `baseline-b14` pointer were created. The JSONL snapshot was exported locally.
- `.pm/CR-50-GATE115-design-rework-2026-12-02.md` now records `BASELINED B14`.
- No Git commit, Git push, or remote Dolt sync was performed.
