# CR-AppCore-G1 private lifecycle test evidence

Date: 2026-12-06 16:17Z  
Beads: `chess-a0r.3.190.1`, B22  
Scope: crate-private `chess-app` shutdown and recovery lifecycle tests. This evidence supplements the approved CR-AppCore-G1 v0.1; it does not approve public Core or G2 work.

## Test changes

`crates/chess-app/src/core/tests.rs` adds three focused regressions:

| Test | Requirement / mutation | Observable assertion |
|---|---|---|
| `admission_rechecks_phase_after_waiting_for_the_read_lock` | M6: after acquiring the admission read lock, admission must re-check phase | A writer holds the lock; admission begins while Ready; phase changes to ShuttingDown before releasing the writer; admission returns `Refused::Closing`. |
| `recovery_completion_does_not_publish_ready_after_shutdown_begins` | M7: `publish_ready` must not overwrite ShuttingDown | Recovery waits at the worker readiness gate; shutdown changes phase; recovery completes while another admitted reader keeps shutdown pending; phase remains ShuttingDown until that reader is released. |
| `dropping_recovery_caller_does_not_cancel_recovery_work` | M8: recovery work must outlive the caller task | Abort the caller after recovery reaches the gated worker startup; await and assert the caller's `JoinError` is cancellation before releasing the gate; then observe phase transition to Ready. |

The test fixture adds `readiness_waiters` so the tests synchronize on the recovery worker actually reaching its readiness gate. The counter is reset after the initial worker is shut down. An initial failed M8 run was a test synchronization error: the counter still included that initial worker and released the gate too early. After resetting it, the test passed. This was not evidence of a production defect.

Failing suspension was already covered by `shutdown_reports_a_failed_suspension_and_releases_the_store`. It injects failure when the actor takes its shutdown stamp; asserts `suspend_failed == true`, `task_failed == false`, actor/store release, and successfully resumes the game from the journal with no Shutdown record.

## Controlled mutation evidence

Each mutation was temporary, run against the named test, and restored before proceeding. The final supported test command below ran after restoration.

| Mutation | Temporary behavior | Test and result |
|---|---|---|
| M3 | In the successful `Message::Shutdown` actor arm, clone the updated game and `continue` the actor loop after acknowledging suspension instead of ending the actor. | `cargo test --offline -p chess-app --lib --features test-support session::tests::shutdown_waits_for_mailbox_space_and_persists_suspend_before_release` — **failed as expected**, test timed out at “shutdown must still reach the actor with a live handle” (exit 101). The actor staying alive prevents registry shutdown from completing. |
| M6 | Remove the second `permits(self.phase(), class)?` after acquiring the admission lock. | `cargo test --offline -p chess-app --lib --features test-support core::tests::admission_rechecks_phase_after_waiting_for_the_read_lock` — **failed as expected**, assertion observed a non-Closing result (exit 101). |
| M7 | Change `publish_ready` to set `Phase::Ready` unconditionally. | `cargo test --offline -p chess-app --lib --features test-support core::tests::recovery_completion_does_not_publish_ready_after_shutdown_begins` — **failed as expected**, observed Ready rather than ShuttingDown (exit 101). |
| M8 | For `create_fresh_store`, await the recovery future directly in the caller task instead of passing it to `run_to_end`. | `cargo test --offline -p chess-app --lib --features test-support core::tests::dropping_recovery_caller_does_not_cancel_recovery_work` — **failed as expected**, phase remained `NeedsRecovery(StoreMissing)` (exit 101). Corrective rework below reran this variant after explicitly observing caller cancellation. |

## Build/test evidence

Baseline before adding tests: `[RAN]` `cargo test --offline -p chess-app --lib --features test-support` — `111 passed; 0 failed; 0 ignored` (6.19 s).

Final restored tree: `[RAN]` `cargo test --offline -p chess-app --lib --features test-support` — `114 passed; 0 failed; 0 ignored` (6.30 s).

`git diff --check -- crates/chess-app/src/core/tests.rs crates/chess-app/src/core.rs crates/chess-app/src/session.rs` — passed after the controlled mutations were restored.

## Scope and limits

- This task added private tests and test-only synchronization state. It made no public signature, dependency edge, stored-format, or production-wiring change.
- `core.rs` and `session.rs` already contained pre-existing B22 worktree edits; this task did not leave controlled mutations in either file.
- Not run: clippy, formatting, broad workspace tests/build, coverage, security scans, or conformance review.
- Reviewer pass and G1 System Architect desk review remain separate downstream work. No approval is claimed here.

## Corrective rework dispatch 1 (2026-12-06)

Independent review FIND-REV-APP-CORE-01 found that the original M8 test released `ready_gate` immediately after calling `abort()`, without awaiting the caller JoinHandle. The test now awaits `recovery` and asserts the returned `JoinError` is cancelled before opening the gate. This makes the cancellation-before-release ordering explicit.

- Controlled direct-await M8 mutant rerun: `[RAN]` the command above; **failed as expected**, with `recovery task did not reach Ready: NeedsRecovery(StoreMissing)` (exit 101), after caller cancellation was observed.
- Restored focused test: `[RAN]` `cargo test --offline -p chess-app --lib --features test-support core::tests::dropping_recovery_caller_does_not_cancel_recovery_work` — `1 passed; 0 failed` (0.15 s).
- Final supported profile after restoration: `[RAN]` `cargo test --offline -p chess-app --lib --features test-support` — `114 passed; 0 failed; 0 ignored` (6.31 s).
- `git diff --check -- crates/chess-app/src/core/tests.rs crates/chess-app/src/core.rs crates/chess-app/src/session.rs .pm/CR-AppCore-G1-test-evidence-2026-12-06.md` — passed.

The code change is limited to the private test's cancellation ordering. No production behavior, API, dependency, or stored format changed. Independent reviewer disposition and PM task closure remain pending.
