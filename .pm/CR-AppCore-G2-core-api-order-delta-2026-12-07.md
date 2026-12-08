# CR-AppCore-G2 execution order correction — proposed B27 delta

**Status:** APPROVED and BASELINED B27 on 2026-12-07  
**Proposed baseline:** B27, modifying local B26  
**Affected work:** `.3.204.3`, `.3.207.3`  
**Source work:** neither task has made source edits.

## Decision requested

Approve the dependency and acceptance correction that lets Core API code compile before its test-support builder is implemented. Recommendation: **option 1**.

## Evidence

- B26 SA task `.3.207.2` is accepted and defines `TestCoreBuilder::build(cfg: CoreConfig) -> Result<TestCore, OpenError>`.
- Current source has no `CoreConfig`, `Core`, or `OpenError` definitions (`rg` checked `crates/chess-app/src`). Those are the output of `.3.204.3`.
- B26 currently makes `.204.3` depend on `.207.3` (the builder task), while `.207.3` must compile against types `.204.3` has not created. This is a task-order defect found before `.207.3` source edits.
- Beads `.207.3` is held blocked pending this decision; `.204.3` remains blocked. Full approved interface design remains in `.pm/CR-AppCore-G2-work/core-api-closure-sdd-evidence.md`.

## Option 1 — recommended

Keep B26 scope and estimates; change only sequence and task boundary:

1. `.207.2` SA amendment (already accepted).
2. `.204.3` implements Core runtime types/errors and their exact exports, including `FrontEndKind`, `StoreProblem`, `BlockReason`, opaque displayable `CorrelationId`, `StoreUnavailableCause`, and `BackupFailureCause`. Its acceptance covers the runtime API only; the approved test-support builder remains a separate deliverable.
3. `.207.3` implements and verifies `test_support::{TestCoreBuilder, TestCore, FaultPlan}` against the Core types from `.204.3`.

Dependency changes: remove `.207.3` as a prerequisite of `.204.3`; add `.204.3` as a prerequisite of `.207.3`. `.204.3` remains dependent on `.207.2`. No tasks, scope, estimates, public API, SDD content, behavior, dependencies, or data formats are added beyond this sequencing correction and acceptance boundary.

## Option 2 — keep B26 order and redesign the builder

Return to SA to redesign the test-support builder so it can be implemented without CoreConfig/Core/OpenError, then implement it before `.204.3`. This changes the already approved B26 builder contract and requires another design/estimate pass; no technically credible existing construction path is identified.

## Impact against B26

- Adds only CR `.3.208` and decision `.3.208.1`; local B27 preserves B26.
- No completed work is invalidated. SA `.207.2` remains accepted; `.207.3` and `.204.3` have no source edits.
- Task estimates remain 60 minutes for `.207.2`, 180 minutes for `.204.3`, and 180 minutes for `.207.3`; the critical path is `.207.2` → `.204.3` → `.207.3`. Total scope and prior B26 estimate range remain unchanged.
- No Git commit/push or remote Dolt sync is proposed.

## Recommendation

Approve option 1. It follows the dependency from Core type definitions to a builder that consumes them and requires no new design or implementation scope.

## Approval record

Brian approved option 1 on 2026-12-07. The approved dependency/acceptance correction is recorded in local B27. Implementation task .204.3 is ready; .207.3 waits for it.
