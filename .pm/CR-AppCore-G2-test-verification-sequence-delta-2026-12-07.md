# CR-AppCore-G2 test verification sequence — proposed B28 delta

**Status:** APPROVED by PM under Brian's standing authority; BASELINED B28 locally on 2026-12-07  
**Baseline modified:** B27; proposed local B28  
**Affected tasks:** `.3.204.3`, `.3.207.3`, `.3.204.13`  
**Evidence:** `.pm/CR-AppCore-G2-work/core-runtime-api-implementation-evidence.md`

## Decision requested

Choose whether to move execution of both Core runtime API tests and test-support builder tests from `.204.3`/`.207.3` to the already-planned integration verification task `.204.13`, so dependent implementation can proceed without suppressing the current dead-code diagnostics. Recommendation: option 1.

## Finding

B27 correctly orders `.204.3` runtime types before `.207.3` builder work. However, package and integration test targets cannot compile because Cargo stops in `chess-app` first on `dead_code` diagnostics. The current checks report 187 library diagnostics, 54 above the pre-task inventory of 133; the test build additionally reports four test-only diagnostics. No non-dead-code diagnostic was observed. No test body or external API target compiled or ran. No lint suppression was used.

The task graph creates a sequencing loop: `.204.3` must close before `.204.5` and `.204.8`; their startup/protocol integration tasks feed `.204.13`; `.204.13` is the existing task that requires successful supported-profile builds and tests. The new code's public module boundary makes implementation symbols unreachable until those later paths are connected. Leaving `.204.3` acceptance as “tests pass” blocks the tasks that make the tests buildable.

## Option 1 — recommended: preserve verification, move execution to `.204.13`

Keep B27 scope and estimates. Amend only acceptance allocation:

- `.204.3` may close after PM verifies the source contract and exact curated exports against the approved SDD, the unit and external API tests are authored, formatting passes, the normal/test-support compiler attempts are captured with the dead-code delta and no other diagnostics, and no suppression or unapproved public widening was added. It must report tests as not executed; it may not claim compile or runtime verification.
- `.207.3` may close after the builder/API boundary and test code are authored, its test-support surface is source-inspected against the SDD, formatting passes, package checks are captured with the same diagnostic limitation, and no builder internals leak through the root export surface. It must report tests/build as not executed; it may not claim compile or runtime verification.
- `.204.13` explicitly owns executing the new Core mapping, external `core_api` tests, test-support builder tests, and normal/test-support build profiles after lifecycle/protocol integration. Add `.207.3` as a prerequisite of `.204.13`. It closes only when these tests and its existing acceptance pass.

This changes no runtime API, behavior, task list, owner, estimate, or total effort. It advances implementation while preserving the test and build requirement at the first task in the approved graph that can satisfy it.

The B28 sequence is `.204.3` runtime source/tests authored → `.207.3` builder source/tests authored → the existing integration chain → `.204.13` executes all Core API and builder tests and supported build checks. `.204.13` depends on `.207.3`; `.207.3` remains dependent on `.204.3`.

## Option 2 — keep B27 acceptance unchanged

Do not change the baseline. Keep `.204.3` blocked until a new design/implementation path removes the dead-code build failure without lint suppression or widening the public surface. This preserves immediate per-task test execution but stalls `.204.5` and `.204.8`, and requires another design/re-estimation cycle. No source edits beyond the current `.204.3` implementation should proceed until that path is approved.

## Impact against B27

- Changes only verification acceptance for `.204.3`, `.207.3`, and `.204.13`, plus the dependency that makes `.204.13` wait for `.207.3`.
- No completed task is invalidated. `.204.3` source and test files exist; `.207.3` remains unimplemented. Compilation/runtime acceptance remains unverified.
- No task estimate changes: `.204.3` remains 180 minutes; `.207.3` remains 180 minutes; `.204.13` remains 210 minutes (verified from Beads). The B28 test branch `.204.3` → `.207.3` → `.204.13` is 570 minutes; the existing G2 critical path through `.204.5` → `.204.6` → `.204.10` → `.204.13` → `.204.14` → `.204.15` → `.204.16` is 1,320 minutes and remains critical. Total estimated effort is unchanged because execution of the already-required API/builder tests is reassigned, not added.
- No new task is required. If option 1 is approved, record local B28 before closing `.204.3` or dispatching dependent tasks. If rejected/deferred, retain B27 and hold the affected path.
- No Git commit/push or remote Dolt sync is proposed.

## Recommendation

Approve option 1 with explicit reporting that `.204.3`'s tests are authored but blocked before execution and that `.204.13` must run them after integration. Confidence: high on the dependency loop (confirmed from Beads); medium on eventual compilation because later integration may reveal additional errors.

## Approval record

PM selected option 1 under Brian's standing decision rule on 2026-12-07. B28 records the acceptance and dependency changes; all required tests remain mandatory and are executed by `.204.13` after integration.
