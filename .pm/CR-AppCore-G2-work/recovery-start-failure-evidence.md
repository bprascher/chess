# `.204.6` Recovery Followed by Startup Failure Evidence

## Change record

- Beads task: `chess-a0r.3.204.6`, B31 carry-forward.
- Mode/stance: Build, Engineer.
- Classification: `GATE-APP-CORE-RECOVERY-START-FAILURE` — G1, one existing App Core component, architecture and public API unchanged. The approved B31 work order authorizes this implementation; PM verification remains pending.
- Trace: SDD §§11.10.1 and recovery/startup contracts; `.3.174`; DD-APP-16; UT-APP-53; implementation in `core.rs`; regression sources in `core/tests.rs` and `diag.rs`.
- Approved scope clarifications: recovery-success diagnostic summary fields in `diag.rs`, restricted to typed counts/static operation codes; and forwarding the existing `chess-store/test-support` feature from `chess-app`'s `test-support` feature for the `roster.before_commit` regression.

## Implementation

When `create_fresh_store` or `restore_backup` succeeds but the subsequent `start` fails, the lifecycle replaces live parts with the closed state and returns the startup error. Existing startup cleanup stops heartbeat and deregisters the process; the worker-start failure cleanup from `.204.5` shuts down the engine pool. Admission while closed is refused. A later `Lifecycle::open` retries normal startup and roster setup.

Recovery success is recorded before the startup attempt with a typed `RecoverySucceeded` event. It contains the safe report summary: a static operation code and counts for set-aside entries, created/replayed/finalised/skipped games, recovered moves, and unrestored journals. It does not log paths, names, or lower-layer error text. This persisted event retains the approved diagnostic report information if follow-on startup fails. The initial implementation also kept an in-memory report field, but production checks showed it was never consumed; that field and its helper type were removed to avoid adding dead-code diagnostics.

## Changed files

- `crates/chess-app/src/core.rs` — close-on-follow-on-start-failure transitions for both recovery operations and typed safe summary event construction.
- `crates/chess-app/src/core/tests.rs` — regression test sources for fresh-store and backup-restore recovery followed by roster insertion failure, closed/refused state, persisted report summary, sanitized event, and successful later reopen.
- `crates/chess-app/src/diag.rs` — typed summary event and a unit test that checks summary formatting and absence of report paths.
- `crates/chess-app/Cargo.toml` — `test-support` feature forwards to the existing Store test-support feature; no new dependency or version.

## Acceptance status

| Criterion | Status | Evidence |
|---|---|---|
| Failure leaves Core closed and commands refused | Met in implementation and regression source; execution deferred | Both recovery variants set `Parts::Gone` and lifecycle `Closed` after follow-on `start` failure. New tests assert closed state and admission refusal. |
| Recovery report is retained | Met as sanitized diagnostic report information; execution deferred | A typed `RecoverySucceeded` event is persisted before the subsequent startup attempt and includes the permitted static operation code and report counts. Each new test reads the log and verifies the safe summary; no raw paths, names, or lower-layer text are recorded. |
| Later open completes setup | Met in regression source; execution deferred | Each test drops the failed Core, opens again, expects Ready and checks 25 roster indexes. |
| Regression covers roster insertion failing after recovery | Met in regression source; execution deferred | Both tests install the approved one-shot `roster.before_commit` fault after fresh-store creation / backup restore. |
| Formatting and diff checks pass | Met `[RAN]` | Commands and exits below. |
| Normal and test-support compiler attempts and diagnostics captured | Met `[RAN]` | Both package checks failed only on dead-code diagnostics; final totals below. Compared with dispatch 1's captured 100/101 counts, removing the unused report field/helper reduced the current totals to 98/99. |
| No lint caps, visibility widening, or non-dead-code errors | Met by source/check review | No lint cap or visibility broadening was added. Captured check outputs contain no non-dead-code compiler errors. |

## Validation results

| Command | Exit | Result |
|---|---:|---|
| `cargo fmt --all` | 0 | Formatting applied after the dead-code correction. |
| `cargo fmt --all -- --check` | 0 | Formatting check passed after correction. |
| `git diff --check` | 0 | No whitespace errors after correction. |
| `cargo check --offline -p chess-app --message-format=short` | 101 | Blocked by 98 compiler errors, all `dead_code`; no non-dead-code errors. Capture: `/private/tmp/b31-2046-dispatch2-normal-final.log`. |
| `cargo check --offline -p chess-app --features test-support --message-format=short` | 101 | Blocked by 99 compiler errors, all `dead_code`; no non-dead-code errors. Capture: `/private/tmp/b31-2046-dispatch2-support-final.log`. |

Tests were **not run**. B31 defers startup/recovery tests and supported profile verification to `.204.13`; the above library checks also terminate on dead-code diagnostics before test compilation/execution. The regression test source therefore remains unexecuted and its test-build compilation is unverified here.

## Limits and review handoff

- No Store source was changed. No public API, dependency version, error mapping, or unrelated Store behavior was changed.
- The test-support feature forwarding is limited to exposing the Store's already-existing fault plan under the existing App test-support feature.
- Diagnostic file writes remain asynchronous and best effort under DD-APP-16; the event enqueue itself does not block.
- No finite shutdown bound is claimed.
- PM must independently verify the code and test sources. No self-approval or Beads closure is claimed.
- Not analyzed: full test execution, integration behavior under `.204.13`, and coverage measurement. No test result is claimed.
