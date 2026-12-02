# Chess B12 baseline record

**Status:** Recorded locally on 2026-12-01 (America/Chicago) after Brian's explicit CR approvals. No Git commit, Git push, or Dolt remote sync was performed.

## Human approvals

- CR-45: “I approve option A” — approves interrupted Store set-aside recovery change request.
- CR-47: “I approve option A” — approves preserving accumulated `analysis_used` in live and replay `GameEnd`.
- CR-48: “I approve option A” — approves `think_ms` canonicalization for UT-APP-16.

The three approvals authorize their deltas to be recorded together as B12 and their deferred tasks to be opened. They do not approve implementation details, accept risks, close findings, or pass later human review gates.

## Baseline contents

- Baseline pointer: `baseline-b12`.
- Snapshot: `.pm/baseline-b12.jsonl`.
- Current baseline metadata: program issue `chess-a0r`, `baseline_current=B12`.
- CR roots and the 15 approved specialist tasks are stamped `baseline=B12`; their original CR parent issues remain open as execution epics.
- Local passive compatibility export refreshed at `.beads/issues.jsonl`.
- Planned specialist effort: 1,755 minutes (29.25 hours), excluding human review waits and contingency: CR-45 810 min, CR-47 600 min, CR-48 345 min.

## Explicit human gates and constraints

- `chess-45r` — CR-45 G2 design gate; blocks Store implementation `.22.3`.
- `chess-kn0` — CR-45 G3 stored-state acceptance gate; blocks closure of finding `chess-a0r.3.81.8` and follows `.22.5` evidence.
- CR-47 and CR-48 tasks retain conditional gate decisions for specialist classification; no additional gate is presumed or passed.
- GATE-115 remains open. Brian's prior choice 2 and option 1 for `.3.96` do not pass G2 or close `.3.96`.
- CR-44 G2 gate `chess-4wb` remains open; Brian ruled it not ready to pass while `.3.96` remains open.
- No finding is closed by B12 approval.

## Tracker status at recording

The three CR decision records were closed after B12 recording per the PM baseline procedure; their 15 specialist child tasks remain open or in progress for execution. The B12 pointer and snapshot capture the approved change graph and gate constraints; subsequent task/decision status changes are tracked as post-baseline execution history.

## Gate decisions after B12

- Brian returned CR-45 G2 as not ready (`chess-a0r.28`); gate `chess-45r` remains open. SA rework task `chess-a0r.22.6` blocks implementation `.22.3`.
- Brian approved CR-47 G3 Option A (`chess-a0r.29`); gate `chess-d22` is resolved with condition task `chess-19w.6`, which blocks implementation `.19w.3`. FIND-APP-A-REV-001 remains open.
- CR-45 and CR-47 execution parents were reopened to track these gate actions; their prior B12 CR approvals remain recorded.
