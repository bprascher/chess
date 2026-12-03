# REV-GATE111-CONDITIONS-2026-12-01

Stance: Reviewer (independent). Scope: GATE-111 condition work in `crates/chess-store/src/repo/apply.rs`, `backlog.rs`, `thread.rs`, `store/d3.rs`, `api.rs`, `error.rs`, and the focused tests/evidence. Intent source: Brian’s approved-with-conditions GATE-111 decision recorded in `chess-a0r.3.63`, the residual condition `chess-a0r.3.64`, D-145/D-148/D-152, and the SDD. No source or test files were edited for this review.

## Baseline and tool runs [RAN]

- `cargo test -p chess-store --features test-support --test apply d3rl_01` — 5 passed, 0 failed.
- `cargo test -p chess-store --features test-support --test apply r17_a_second_start_that_names_another_game_is_refused_and_writes_nothing -- --exact` — 1 passed, 0 failed.
- `cargo test -p chess-store --features test-support --lib a_flush_that_applies_something_resets_the_delay -- --exact` — 0 tests selected because `--exact` requires the module-qualified name. Corrected run: `cargo test -p chess-store --features test-support --lib backlog::tests::a_flush_that_applies_something_resets_the_delay -- --exact` — 1 passed, 0 failed.
- `cargo test -p chess-store --features test-support --lib thread::tests::a_waiter_forces_a_pass_every_quarter_of_its_timeout_and_not_more_often -- --exact` — 1 passed, 0 failed (R37).
- `cargo test -p chess-store --features test-support --lib thread::tests::a_waiter_with_a_short_timeout_forces_a_pass_every_100_ms_at_most -- --exact` — 1 passed, 0 failed (R48).
- `cargo test -p chess-store --features test-support --lib transient` — 7 passed, 0 failed (retry cap, reset/clear behavior, and forced-pass allowance).
- `cargo test -p chess-store --features test-support --lib backlog::tests::a_failing_head_does_not_starve_the_games_behind_it -- --exact` — 1 passed, 0 failed.
- `cargo test -p chess-store --features test-support --lib thread::tests::a_head_that_stays_busy_is_parked_at_the_cap_and_the_game_behind_it_is_served -- --exact` — 1 passed, 0 failed.
- `cargo test -p chess-store --features test-support --lib thread::tests::a_sync_call_counts_its_timeout_from_the_call_and_makes_one_attempt_of_its_own -- --exact` — 1 passed, 0 failed (deterministic D3RL-03).
- `cargo test -p chess-store --features test-support --test apply_backlog sync_backlog_returns_within_one_attempt_of_its_timeout_under_a_lock -- --exact` — 1 passed, 0 failed (real-lock D3RL-03).

The R17 command compiled `chess-rules`, `chess-domain`, and `chess-store` and completed within the 90-second per-command bound. The real-lock D3RL-03 command also completed within its bound. One earlier R17 attempt was cancelled while waiting for the shared Cargo lock; it ran no tests. No source or test files were changed by this review.

## Gate check

GATE-111 was approved with conditions by Brian on 2026-11-27 (decision bead `chess-a0r.3.63`). The approved public names and D3RL-01/D3RL-04 rulings are recorded in the gate artifact. This review evaluates the implementation and condition evidence; it does not approve or change the gate. No additional interface change beyond those approved public shapes was identified.

## Findings

### FIND-REV-111-01 [Major][CONFIRMED] SDD §3.7.2 contradicts the approved GATE-111 error behavior

- **Location:** `docs/design/SDD-chess-store.md:504-506`; implementation contract at `crates/chess-store/src/store/d3.rs:31-37,69-77`, `crates/chess-store/src/api.rs:360-382`, and `crates/chess-store/src/error.rs:192-199`.
- **Observation:** The SDD says an `apply_records` error means the game is parked, and its `ParkCause` list omits `TransientCap`. The approved D3RL-01 behavior returns `StoreError::JournalGap` after an invalid later-only batch following `unpark_game`; it writes/queues nothing and does **not** park the game. D3RL-04 also adds the approved `ParkCause::TransientCap`. No SDD amendment documenting either behavior was found.
- **Impact:** A consumer using the SDD may treat `JournalGap` as `GameParked`, attempt to unpark a game that is not parked, and miss the new `TransientCap` cause in the public status model.
- **Verify closure:** Amend the SDD result/error contract to distinguish the `JournalGap` refusal from parked-game errors, document its no-write/no-queue/non-parked behavior, add `ParkCause::TransientCap` and its retry-cap semantics, then re-run the focused contract review. This is documentation reconciliation for behavior/public shapes Brian already approved in `.3.63`; it does not reopen that human decision.
- **Status:** OPEN.

### FIND-REV-111-02 [Major][LIKELY] Forced-pass interval is scheduled from the pre-attempt clock reading

- **Location:** `crates/chess-store/src/thread.rs:384-392`; attempt cost bound at `crates/chess-store/src/repo/apply.rs:48-51`; the injected-clock test rig at `crates/chess-store/src/thread.rs:738-789`.
- **Observation:** `settle_waiters` reads `now` before `self.pass(true)`, then sets each due waiter's next deadline to `now + every_ms`. A pass can spend up to the 100 ms SQLite busy timeout. The scheduled interval is therefore shortened by the pass duration; when `every_ms` is at its 100 ms floor, a full-length pass can leave the next forced pass due immediately. For example, at injected time 100 ms with `every_ms = 100`, a pass that advances the clock by 100 ms completes at 200 ms, while the code sets `next_try_ms` to 200 ms from the pre-pass value: it is immediately due. At the 500 ms R37 interval, the same 100 ms pass yields only a 400 ms pause after completion. This conflicts with the documented “interval after that pass” intent and can repeatedly retry a locked database without the intended pause.
- **Test gap:** The R37/R48 tests use an injected clock but do not advance it during the forced attempts (`Rig.step` remains zero in those cases). The D3RL-03 test advances the injected clock for the initial `sync` pass only; it does not cover the later waiter pass/reschedule path.
- **Verify/fix closure:** Schedule the next forced pass relative to a monotonic reading taken after `self.pass(true)`. Add or extend a focused injected-clock test with a pass consuming 100 ms, asserting the next attempt occurs only after a full `every_ms` interval from pass completion. Re-run R37/R48 and D3RL-03 tests.
- **Confidence/limit:** Strong source-level inference; I have not reproduced this timing case because the shared Cargo lock is currently occupied and I made no code/test edits.
- **Status:** OPEN.

## Test adequacy

The focused integration and unit runs above passed. D3RL-01 cases cover later-only refusal, whole-journal acceptance, continuation at sequence 2, game-scoped continuity, and terminal-record refusal. R17 proves whole-batch rollback, R29 proves flush success resets delay, R37/R48 pin forced-pass intervals with the injected clock, and D3RL-04 tests cover the cap, retained queue, cap cause, and serving games behind a failing head. The D3RL-03 tests cover call-start timeout and real-lock overshoot. These passes do not invalidate FIND-REV-111-02: the R37/R48 tests leave `Rig.step` at zero during the recurring forced passes, so elapsed attempt time is not represented.

## Conformance statement

No MISRA, CERT, or AUTOSAR standard is declared for this Rust component. No static analyzer was run in this review. No general Rust safety/conformance claim is made.

## Verdict

**REQUEST-CHANGES** for condition closeout: FIND-REV-111-01 is a confirmed public-contract documentation mismatch, and FIND-REV-111-02 is a likely timing defect in the R37/R48 path. The focused tests not yet run are explicitly listed above. This verdict does not approve/deny GATE-111 or make the human condition disposition.

## Not reviewed / limits / assumptions

- Mutation testing was not rerun independently. The evidence artifact's mutation results remain engineer-reported evidence, not Reviewer reruns.
- Full Store/workspace suites and physical power-loss behavior were not reviewed or tested.
- The R37/R48 stale-clock timing case was not dynamically reproduced; confidence remains LIKELY pending a focused regression test.
- Assumed the approved D3RL-01/D3RL-04 rulings in `.3.63` are authoritative intent.
