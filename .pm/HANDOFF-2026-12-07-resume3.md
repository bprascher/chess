# Phase 3 handoff — 2026-12-07

## Goal and user direction

Finish Phase 3. User wants code implemented and tested, asked whether all CRs are needed (answer: only baseline/scope changes need CRs; prioritize approved implementation), and instructed: “Update beads as you go.” Do not re-ask decisions already approved. Keep new PM documentation concise and only when needed for handoff/control.

## Current tracker/baseline

- Beads program `chess-a0r`, Phase 3 epic `chess-a0r.3`.
- Current Phase 3 and program baseline: B27.
- B27 approval: Brian approved option 1 on CR `chess-a0r.3.208`: `.204.3` implements Core runtime API first; dependent `.207.3` implements test-support builder second; scope and estimates unchanged.
- B27 branch pointer: `baseline-b27-final`; snapshot `.pm/baseline-b27.jsonl`; B26 preserved. Earlier branch `baseline-b27` was created just before the final accepted runtime-only acceptance boundary; use `baseline-b27-final` as B27 record of authority.
- CR `.3.208` and decision `.3.208.1` closed/recorded. No remote Dolt sync, Git commit, or push.
- `bd dep cycles`: clean. Latest `bd diff baseline-b27-final HEAD` shows only expected execution status change to `.204.3` (open → in_progress).

## Active work

- `.3.204.3` claimed by `software-engineer`, dispatch 4. Agent `/root/b23_engine_factory` is working. Scope is only runtime public Core types/exports, typed error mapping, and API contract tests. Do not implement the test-support builder in this task.
- Acceptance is in Beads. It includes FrontEndKind, StoreProblem, BlockReason, CorrelationId, StoreUnavailableCause, BackupFailureCause; exact curated exports, typed mapping and API tests; no builder implementation, unlisted public items, allow attributes or unapproved runtime behavior.
- Inputs: `docs/design/SDD-chess-app.md`; `.pm/CR-AppCore-G2-work/core-api-closure-sdd-evidence.md`; `.pm/CR-AppCore-G2-core-api-order-delta-2026-12-07.md`; `.pm/B27-baseline-record-2026-12-07.md`.
- SWE work order asks for focused tests and relevant cargo checks with exact commands/results, no commits/pushes, preserve the already dirty shared worktree.
- Next dependency is `.3.207.3` (opaque `TestCoreBuilder`/`TestCore`/`FaultPlan`); it depends on `.204.3`, is not yet open for work (stored status blocked). Reopen/dispatch only after `.204.3` closes and PM verifies evidence.

## Prior state / risks

- Three earlier `.204.3` dispatches stopped before edits because B26 required the builder before Core types it consumes. This PM plan/input defect is corrected by approved B27; recorded as churn resolved. Do not repeat the old work order.
- `.204.4` diagnostics task remains blocked pending `.204.13` build verification. Existing focused test-support suite was 119/119, while both cargo-check profiles exited 101 with dead_code diagnostics (20 diagnostic items await production Core integration). Reassess only after implementation/build tasks.
- `.204.17` remains the human final G2 gate.
- Worktree is heavily dirty from existing tasks. Do not clean/revert changes. `git status` showed extensive pre-existing edits, including App Core source and SDD, plus numerous `.pm` artifacts.

## Immediate next steps

1. Heartbeat/check messages from SWE; do not duplicate or interrupt while it works.
2. On return, independently inspect the code/tests/evidence, rerun relevant checks if cheap, and verify each Beads acceptance item before closing `.204.3`.
3. Update Beads with result/findings. If acceptance passes, reopen `.207.3` and dispatch SWE (separate task) with an explicit builder-only work order.
4. Continue the approved G2 path toward `.204.13`/`.204.17`; do not dispatch stale-baseline tasks without approved change control.
5. Before session end, update this handoff with the then-current verified state. No Git commit/push or remote Dolt sync without explicit authority.
