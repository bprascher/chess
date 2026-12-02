# CR-47 independent implementation review — B12

**Issue:** `chess-19w.4`  
**Date:** 2026-12-01 (America/Chicago)  
**Stance:** Reviewer; independent of implementation author `/root/cr48_sw_classify`  
**Scope:** Revised App `analysis_used` grant, live terminal, and terminal replay paths against the approved CR-47 G3 decision and `.pm/CR-47-analysis-used-design-condition-B12.md`  
**Gate context:** Brian approved CR-47 G3 Option A. This review does not close `FIND-APP-A-REV-001`, pass another gate, or provide human acceptance.

## Baseline and tool runs [RAN]

- `cargo fmt --check -p chess-app` — passed (exit 0; chained command proceeded to tests).
- `RUSTFLAGS='-A dead_code' cargo test -p chess-app --features test-support --lib` — passed: 50 tests, 0 failed, 0 ignored, 1.14s.
- The test run included `setup::tests::stale_training_snapshot_cannot_grant_analysis_after_terminalization`, `setup::tests::repeated_training_grants_are_actor_ordered_and_terminal_end_keeps_latch`, `session::tests::analysis_latch_acknowledgement_follows_durable_store_update`, and `setup::tests::terminal_replay_appends_game_end_and_finalizes_using_last_move_time`.

## Gate check

The reviewed delta changes private App coordination and observable request failure behavior; no public interface or persisted field is added. The controlling CR-47 gate was explicitly approved by Brian. This review is verification of that approved implementation scope, not a new gate approval.

## Reviewer observations [OBS]

- `EngineGateway::request` derives the specific policy action, awaits `AnalysisUsedSink::mark_analysis_used`, returns on error, records `Allowed` only after success, and only then calls `engine.search` (`crates/chess-app/src/gateway.rs:327-352`).
- The registry routes the exact action to the owning live `SessionHandle` (`crates/chess-app/src/session.rs:348-356`). The actor rechecks `Policy` against its current `game.context()`, requires Training and in-progress state, and only then reads/sets the Store latch (`session.rs:441-465`). This removes reliance on the gateway's stale snapshot for final grant authorization.
- Live `GameEnd` construction reads the Store latch before assembly/append; Store finalization receives the same `FinalizeInputs` value (`session.rs:649-725`). Terminal replay synthesis reads the latch before assembling/appending `GameEnd` and passes the same value to finalization (`session.rs:748-799`). A read error propagates before append due to `?` (`session.rs:764-767`).
- `GameEndPayload.analysis_used` and its serialized field already exist (`crates/chess-store/src/journal/format.rs:131-138, 341-349`). This change does not alter journal format/version. Existing records continue to decode through the same field (`crates/chess-app/src/journal_codec.rs:306`).
- The new repeated-grant test demonstrates actor ordering and journal/Store agreement after terminalization. The stale-snapshot test proves no grant/search occurs after terminalization. The app test suite passed in this review.

## Findings

### FIND-CR47-REV-001 [Major][CONFIRMED] Actor reply wait has no response deadline

- **Location:** `crates/chess-app/src/session.rs:160-170`; `session.rs:173-177`.
- **Observation:** `SessionHandle::mark_analysis_used` awaits the oneshot reply without a timeout. The existing two-second `MAILBOX_SEND_TIMEOUT` wraps only enqueueing the message; after it is accepted, a stalled actor or Store operation can leave the gateway future pending indefinitely. The SA condition describes mailbox/request timeout as a non-success path and requires bounded retry under existing request policy.
- **Impact:** This call still fails closed with respect to search (search cannot start until it returns), but the caller is not guaranteed a bounded non-success response and cannot perform the specified retry behavior if the actor/Store stalls. The session actor is also unavailable to process later game commands while blocked in the Store operation.
- **Verify closure:** Add a deterministic actor/Store delay or stalled-reply test at the grant boundary. Demonstrate that the gateway returns a defined non-success within the existing request deadline, performs zero search/progress, and that a retry after recovery remains idempotent. If the outer App caller owns the deadline instead, identify and trace that existing contract and prove it covers this await; do not add a public API solely for the test.
- **Status:** OPEN; no risk acceptance or disposition is inferred.

## Test adequacy assessment

The rerun passed and covers successful live grant, repeated grants, stale-snapshot terminal race, and successful terminal replay with a true latch. Journal and Store agree in the tested live terminal path. The existing journal format remains unchanged, and I found no compatibility defect in the inspected codec/schema path.

The present tests do not exercise the actor's Store-read/write failure path, terminal replay with a false latch, or replay Store-read failure/no-append behavior. Those cases are plainly fail-closed in the inspected `?` propagation and gateway error handling, but targeted tests would increase evidence for the approved condition. The confirmed Major above specifically concerns the unbounded wait after enqueue, not an observed false-success or journal corruption.

## Conformance statement

No MISRA, CERT, or AUTOSAR coding standard is identified as in force for this Rust crate. No standards-conformance claim is made. No static analyzer, clippy, sanitizer, or security scanner was run for this review.

## Verdict

**REQUEST-CHANGES** for the bounded actor reply/Store delay behavior in FIND-CR47-REV-001. The reviewed implementation otherwise follows the approved serialization and persistence contract in the examined paths, and focused formatting/unit verification passed. Do not close `FIND-APP-A-REV-001` until the finding is resolved, independently re-reviewed, and the SE evidence closeout is complete.

## Not reviewed / limits / assumptions

- No implementation files were changed by the reviewer.
- No full workspace build, integration-test suite, Store failure injection, timing/cancellation experiment, replay false-latch case, or replay read-failure case was run.
- I did not inspect every request-layer deadline or external caller; if one bounds this await, its exact contract remains to be supplied as evidence.
- I did not rerun prior Store recovery/rebuild suites. The claim that historical record layout is unchanged is based on code inspection, not a historical journal corpus test.
