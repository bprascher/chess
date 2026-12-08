# DD-APP-16 diagnostic startup evidence

**Work item:** `chess-a0r.3.204.4` (B24 carry-forward)  
**Stance:** Engineer  
**Date:** 2026-12-07  
**Status:** Implementation and focused verification complete; PM review pending.

## Change and gate

- **CHG-APP-DIAG-01:** Add the private `diag` module, startup success/recovery/failure events, and focused privacy/rotation tests. The change stays inside the existing `chess-app` component and adds no dependencies or public items.
- **GATE-APP-DIAG-01:** G1, System Architect approver; within the separately approved CR-AppCore-G2 v0.2/B24 scope. The prior `.190.5` G1 approval and human G2 approval are recorded in the program baseline. This is not an independent review of this implementation; PM verification remains pending.
- No change was made to the unresolved public `OpenError` cause shape tracked by CR `.3.205`.

## Trace and implementation

| Design requirement | Implementation | Evidence |
|---|---|---|
| DD-APP-16 typed events; no free-form event input | `diag.rs`: private `DiagEvent`, `Level`, and `DiagnosticLog`; producers can enqueue only startup states, static failure codes, process kind, correlation IDs, and dropped-line counts | Unit tests assert safe fields and colon detail scrubbing |
| `logs/chess-<process kind>.log`; 10 MiB size rotation, 3 generations | `RotatingFile` creates the process-kind path and rotates active, `.1`, `.2` files | Rotation and process-kind path unit tests |
| Nonblocking producer; file failures do not fail startup; dropped lines are counted | `DiagnosticLog::event` uses bounded `try_send`; file work and tracing dispatch run on a dedicated writer thread. Write failures are counted and reported as `DroppedLines` after the next successful write | Implementation inspection; tests verify normal writer output. Queue saturation and filesystem failure injection were not run |
| Startup success and failure instrumentation | `Lifecycle::open` records start, ready, recovery-mode, and failure events; startup failure records use static category codes and never format the underlying error | `core::tests::another_build_version_gives_no_core` checks separate CLI/server files and verifies that `other-build` is absent |

`StoreError` values are reduced to static codes (`store_unavailable`, `schema_too_new`, `other_version_running`, etc.) before logging. The process kind is allow-listed to `cli`, `server`, `desktop`, or `other`. `scrub_detail` drops content after the first colon; no raw Store or engine `Display` value is passed to an event. No stdout/stderr writes or telemetry/network code were added.

## Verification `[RAN]`

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | Exit 0 |
| `cargo test --offline -p chess-app --features test-support --lib --no-fail-fast` | Exit 0; 119 passed, 0 failed |
| `cargo check --offline -p chess-app --message-format=short` | Exit 101; 133 source diagnostics, all `dead_code` |
| `cargo check --offline -p chess-app --features test-support --message-format=short` | Exit 101; 133 source diagnostics, all `dead_code` |

The normal and test-support diagnostics match. Relative to the pre-diagnostics inventory of 113, the net increase is 20: the current private `Lifecycle` is still unused from non-test production code, so rustc also considers the new private logging module unreachable. The added records are the `diag.rs` constants/types/functions and their associated methods (the complete current short-format output was captured at `/private/tmp/chess-app-diag-normal-final.log` and `/private/tmp/chess-app-diag-test-support-final.log`). They should be reevaluated when the public Core startup path is connected; no visibility was widened and no lint suppression was used.

The `cargo test` command compiles the test-support profile and passes. The package `cargo check` commands do not pass yet, as expected from the currently open Core integration work; this task does not claim either profile check is green.

## Not run / limits

- No fault-injection test forced queue saturation, log-directory permission failure, disk-full, or rename failure. The writer reports these asynchronously and startup proceeds, but recovery after those concrete OS failures is not experimentally verified here.
- No cross-process race test for two processes of the same kind was run; the SDD records that case as an accepted race without locking.
- The 10 MiB threshold is verified through rotation logic and the retained-generation count, not by writing 10 MiB in a test.
- This task wires startup diagnostics only. Engine, migration, import, restore, and panic event producers remain for their owning implementation tasks. There is no reviewer stance report here; independent PM verification is pending.
- No dependency, public API, lint policy, `OpenError` contract, Beads status, commit, or push was changed by this task.
