# REV-app-core-shutdown-2026-12-06

Stance: Reviewer (independent of the implementation edits). Scope: current uncommitted changes to `crates/chess-app/src/core.rs`, `core/tests.rs`, and `session.rs` for FIND-CLR-04/-05 and the failed-suspension test under `.3.180`. Contract: DD-APP-01, SEQ-APP-07, IFP-APP-05, SDD-chess-app §11.9. This is a code review, not the System Architect G1 desk decision or task acceptance.

## Evidence

- [RAN] `cargo test --offline -p chess-app --lib --features test-support` → 111 passed, 0 failed.
- [RAN] `cargo test --offline -p chess-app --lib` → compile failure: unit-test imports of `chess_engine::FakeEngine` are unavailable without the `test-support` feature. The supported feature-enabled profile passes above.
- [RAN] `git diff --check` → passed.
- [OBS] `SessionHandle::shutdown` awaits mailbox capacity and actor reply; ordinary sends retain their timeout ([session.rs:155](../../crates/chess-app/src/session.rs#L155)). The regression holds the mailbox full, proves shutdown remains pending, then releases capacity and proves durable suspension ([session.rs:1364](../../crates/chess-app/src/session.rs#L1364)).
- [OBS] `Lifecycle::shutdown` starts one supervisor, awaits shared `Closed`, and returns the stored report on later and concurrent calls ([core.rs:331](../../crates/chess-app/src/core.rs#L331)). The shutdown worker panic is converted to `task_failed`; engine shutdown is isolated so heartbeat join, deregistration, and Store release continue ([core.rs:340](../../crates/chess-app/src/core.rs#L340), [core.rs:472](../../crates/chess-app/src/core.rs#L472)). Tests exercise engine panic with concurrent callers and heartbeat task failure ([core/tests.rs:664](../../crates/chess-app/src/core/tests.rs#L664), [core/tests.rs:682](../../crates/chess-app/src/core/tests.rs#L682)).
- [OBS] Failed suspension is reported while the session and Store are released; recovery from the journal is exercised ([core/tests.rs:722](../../crates/chess-app/src/core/tests.rs#L722)).

## Findings

No new finding in the scoped changes.

Known limitation, already tracked: a stalled actor or persistence operation can keep orderly shutdown waiting after mailbox capacity becomes available. This change intentionally avoids abandoning a live actor without a shutdown request. The residual availability behavior is tracked by `.3.159` and CR-53 §8 A13; it is outside this review's claim of correctness.

## Gate and verdict

The observed changes remain crate-private and touch only `chess-app`; no public signature, persistence format, dependency edge, or component boundary changes were found. Scope is consistent with the previously proposed G1 classification. **Verdict: APPROVE-WITH-CONDITIONS for the scoped shutdown corrections**, conditional on the existing G1 desk authority and the unclosed `.3.12.6` acceptance criteria. This does not approve public Core wiring, `ServerStopping`, factory-owned shutdown handles, the normal App build, or the remaining `.3.180` mutation gaps.

## Limits

No full workspace CI, clippy, mutation rerun, stalled-persistence injection, or normal App build pass was performed. The default library-test command is not a supported profile here because it omits `test-support`. No conformance standard was assessed.
