# GATE-109 Store failpoint evidence

**Status:** implementation and targeted verification complete for the Store-owned and session-sequence portions of GATE-109 condition 3. The parent issue remains open for PM acceptance and tracker closeout.

## Scope and changes

The Store registry's backup, restore, and apply points have production call sites: `backup.after_copy` in `backup.rs`; all seven registered `restore.*` names in `restore.rs`; and `apply.before_commit` / `apply.after_commit` in `repo/apply.rs`. [OBS: `crates/chess-store/src/backup.rs:50`, `crates/chess-store/src/restore.rs:378,389,620,645,669,672-673`, `crates/chess-store/src/repo/apply.rs:151,153,519,521`]

The existing child-process tests cover backup, apply, and four restore transitions. A new isolated integration test, `tests/gate109_store_kill.rs`, adds SIGKILL coverage for the three registered restore names missing from the existing restore kill tests: `restore.unlink_old_wal`, `restore.unlink_old_shm`, and `restore.rename_staged`. The new file defines its own store fixture, runtime, player builder, and raw database connection; it does not import `tests/common`. It checks that the post-backup player is present at the kill point and after restart, verifies SQLite integrity, and retries the restore to completion, where the player is absent again. The WAL and SHM cases create real sidecars and hold the connection open until the child is killed. [OBS: `crates/chess-store/tests/crash.rs:142-143`, `crates/chess-store/tests/apply_backlog.rs:609-615`, `crates/chess-store/tests/restore_kill.rs:232-247`, `crates/chess-store/tests/gate109_store_kill.rs`]

## Session-sequence failpoints (`chess-a0r.3.60`)

The three session-sequence hooks are implemented at the `Store` API boundaries in `crates/chess-store/src/store.rs`:

- `finalize.after_journal_end` runs at the start of `Store::finalize_game`, after the caller has durably appended `GameEnd` and before D-152's backlog drain.
- `finalize.after_commit_before_rename` runs after `write_after_flush` returns `Finalized`, after the transaction commits and before the caller can invoke `JournalWriter::close_final`.
- `reset.after_commit_before_voided_record` runs after `Store::reset_player` commits and before its caller can append `Voided`; it is skipped when the reset has no listed games to void.

The self-contained `tests/gate109_session_kill.rs` exercises the real Store boundary in a child process for each name. The parent kills the child after the failpoint marker and checks startup behavior:

- After `finalize.after_journal_end`, startup reports `Finalized`, the game is completed, the final journal is moved to `journal/done/`, and its two rating rows are written once. A second start changes nothing.
- After `finalize.after_commit_before_rename`, startup reports `ClosedLeftover`, leaves the completed game and two rating rows intact, and moves the unchanged journal to `journal/done/`. A second start changes nothing.
- After `reset.after_commit_before_voided_record`, startup reports `NeedsRecord`, leaves the voided game and original journal bytes in place, and does not duplicate the reset rating points on a second start. This is the specified recovery state: startup does not synthesize `Voided`.

The campaign registry still records these as session-sequence hooks outside its isolated Store-command rows; the new child tests provide the sequence-level kill and restart evidence.

## Verification

| Command | Result |
|---|---|
| `cargo test -p chess-store --features test-support --test crash backup_after_copy_kill_preserves_a_completed_move -- --exact` | `[RAN]` 1 passed, 0 failed |
| `cargo test -p chess-store --features test-support --test apply_backlog a_process_killed_at_the_apply_failpoints_leaves_a_store_that_applies_the_batch_once -- --exact` | `[RAN]` 1 passed, 0 failed; covers both apply points |
| `CHESS_STORE_KILL_ROUNDS=1 cargo test -p chess-store --features test-support --test restore_kill a_kill_at_restore -- --test-threads=1` | `[RAN]` 4 passed, 0 failed |
| `cargo test -p chess-store --features test-support --test gate109_store_kill -- --test-threads=1` | `[RAN]` after localizing the fixture: 4 passed, 0 failed; includes child entry plus three kill cases |
| `cargo test -p chess-store --features test-support --test campaign every_registered_failpoint_is_reached_by_a_row_or_accounted_for -- --exact` | `[RAN]` 1 passed, 0 failed; no registered name is unaccounted for |
| `rustfmt --edition 2024 --check crates/chess-store/tests/gate109_store_kill.rs` | `[RAN]` exit 0 |
| `cargo test -p chess-store --features test-support --test gate109_session_kill -- --test-threads=1` | `[RAN]` 4 passed, 0 failed; three child-process kill/restart cases plus the no-environment child entry |
| `cargo test -p chess-store --features test-support --test campaign every_registered_failpoint_is_reached_by_a_row_or_accounted_for -- --exact` | `[RAN]` 1 passed, 0 failed after session hooks were added |
| `cargo test -p chess-store --features test-support --test lifecycle_faults -- --test-threads=1` | `[RAN]` 4 passed, 0 failed |
| `cargo check -p chess-store` | `[RAN]` completed successfully with default features |
| `rustfmt --edition 2024 --check crates/chess-store/src/store.rs crates/chess-store/tests/gate109_session_kill.rs` | `[RAN]` exit 0 |

The campaign's explicit `NOT_REACHED_BY_A_STORE_COMMAND` list still identifies these three names as app-sequenced hooks outside its isolated Store-command rows. The Store API boundaries now contain the hooks, and the new child tests cover the full append/finalize/close and reset/void sequences; the registry test passes with no unaccounted name. [OBS: `crates/chess-store/tests/campaign.rs:629-639,1069-1086`; `crates/chess-store/tests/gate109_session_kill.rs`]

## Limits

- Kill runs used one round per restore failpoint and establish process-kill/restart behavior, not machine power-loss durability.
- Session kill tests establish the named crash windows and startup outcomes, not physical power-loss durability; the full workspace and full Store suites were not rerun for this slice.
- The Store-owned slice did not change production call sites; it verified existing call sites and added kill coverage for the missing restore points. The session-sequence slice adds only the three planned failpoint calls at the Store boundaries described above.
- The workspace contains concurrent Store-C work. This artifact and the new test file are separate additions; no pre-existing Store source, tests, shared helpers, or `step2-store-C-evidence.md` were edited for this slice.
- The parent GATE-109 condition remains open for PM acceptance and Beads closeout; the three session-sequence hooks and tests are complete.
