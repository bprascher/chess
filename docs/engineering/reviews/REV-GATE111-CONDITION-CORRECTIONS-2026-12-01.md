# REV-GATE111-CONDITION-CORRECTIONS-2026-12-01

Stance: **Reviewer (independent fresh pass)**. Scope: re-review of `FIND-REV-111-01` and `FIND-REV-111-02` from [the prior conditions review](REV-GATE111-CONDITIONS-2026-12-01.md), limited to `docs/design/SDD-chess-store.md` §3.7.2 and `crates/chess-store/src/thread.rs` waiter rescheduling/regression, plus focused GATE-111 contract tests. Intent: Brian’s approved-with-conditions decision `chess-a0r.3.63` and its D3RL-01/D3RL-04 rulings. No source, test, SDD, or gate files were edited by this Reviewer.

## Finding-by-finding verdict

### FIND-REV-111-01 — FIXED

The SDD §3.7.2 API row at `docs/design/SDD-chess-store.md:484` now expressly carves out `JournalGap{game}` after `unpark_game`: the batch writes nothing, queues nothing, and does not park the game. The dated GATE-111 note at line 508 adds D3RL-04 `ParkCause::TransientCap`, its 50 consecutive failed timer-retry cap (explicitly labeled an estimate), retained queued batch, later-game service, exclusion of forced `sync_backlog`/`flush_game` passes from the count, and counter reset behavior. It identifies decision `chess-a0r.3.63` as the approved intent source and states that the note does not close the gate. The changelog preserves historical material and records this as a correction, not a new gate approval.

This matches Brian’s `.3.63` rulings: D3RL-01 REFUSE after unpark for a later-only gap; D3RL-04 retry cap for transient SQLite errors. No residual SDD mismatch was found in this scoped text.

### FIND-REV-111-02 — FIXED

At `crates/chess-store/src/thread.rs:387-393`, `settle_waiters` now reads `completed_at` after `self.pass(true)` and bases the next forced attempt on that timestamp. The added deterministic regression `a_forced_pass_waits_a_full_interval_after_a_slow_attempt` advances the injected clock by 100 ms per attempt and checks that a second forced attempt does not happen at t+1100 when the required 500 ms interval from completion ends at t+1200. The test passed in the Reviewer rerun.

## Focused reruns [RAN]

| Command / selection | Result |
|---|---|
| `cargo test -p chess-store --features test-support --lib thread::tests::a_forced_pass_waits_a_full_interval_after_a_slow_attempt -- --exact` | 1 passed, 0 failed; finished in 1.12s |
| `cargo test -p chess-store --features test-support --lib thread::tests::a_waiter -- --nocapture` | R37/R48: 2 passed, 0 failed; finished in 1.84s |
| `cargo test -p chess-store --features test-support --lib thread::tests::a_sync_call_counts_its_timeout_from_the_call_and_makes_one_attempt_of_its_own -- --exact` | Deterministic D3RL-03: 1 passed, 0 failed; finished in 0.65s |
| `cargo test -p chess-store --features test-support --test apply_backlog sync_backlog_returns_within_one_attempt_of_its_timeout_under_a_lock -- --exact` | Real-lock D3RL-03: 1 passed, 0 failed; finished in 1.03s |
| `cargo test -p chess-store --features test-support --test apply d3rl_01` | 5 passed, 0 failed; finished in 0.32s |
| `cargo test -p chess-store --features test-support --test apply r17_a_second_start_that_names_another_game_is_refused_and_writes_nothing -- --exact` | 1 passed, 0 failed; finished in 0.12s |
| `cargo test -p chess-store --features test-support --lib backlog::tests::a_flush_that_applies_something_resets_the_delay -- --exact` | R29: 1 passed, 0 failed |
| `cargo test -p chess-store --features test-support --lib transient` | D3RL-04 retry-cap group: 7 passed, 0 failed |
| `cargo test -p chess-store --features test-support --lib backlog::tests::a_failing_head_does_not_starve_the_games_behind_it -- --exact` | 1 passed, 0 failed |
| `cargo test -p chess-store --features test-support --lib thread::tests::a_head_that_stays_busy_is_parked_at_the_cap_and_the_game_behind_it_is_served -- --exact` | 1 passed, 0 failed; finished in 5.82s |

One initial exact filter for `a_failing_head_does_not_starve_the_games_behind_it` omitted its module path and selected 0 tests; the corrected fully qualified command above selected and passed 1 test. No result is attributed to the zero-selection command.

## Reviewer verdict and limits

**PASS for the two scoped corrections; both prior findings are FIXED.** This is a condition-correction review, not approval or closure of GATE-111. Brian’s `.3.63` approval-with-conditions remains the governing gate decision; no human gate status was changed.

- Full Store/workspace suites, mutation testing, power-loss behavior, and unrelated concurrent changes were not reviewed or rerun.
- No standard-specific MISRA/CERT/AUTOSAR assessment applies or was performed; no general Rust safety/conformance claim is made.
- Review statements above are bounded to the cited SDD section, waiter path, regression, and focused test selections.
