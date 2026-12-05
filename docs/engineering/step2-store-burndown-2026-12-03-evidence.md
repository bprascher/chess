# Step 2 chess-store burndown, 2026-12-03: evidence

Issues: chess-a0r.3.84 (includes .3.129), .3.130, .3.131, .3.134, .3.133. Baseline B18. Stance: Engineer. rustc and cargo 1.99.1.
Nothing here is approved. The issues stay open for the PM to verify.

Tags: `[RAN]` executed, `[OBS]` read in the code or document, `[INF]` inferred, `[UNV]` unverified.

## 1. Gate

| Work | Gate | Status |
|---|---|---|
| .3.84, .3.130, .3.131, .3.134 | G0 (tests only) | self-checked |
| .3.133 | G1 (inside `chess-store`) | **PENDING** system-architect desk review; note in `.pm/CHG-3.133-G1-proposal.md` |

## 2. Baseline before the edits

`cargo test -p chess-store --features test-support --offline --no-fail-fast --test recovery --test d4_faults --test d4_fixes_faults --test recovery_kill`: exit 101; 8 failures (recovery 4, d4_faults 1, d4_fixes_faults 1, recovery_kill 2), the eight named in .3.84 and .3.129 `[RAN]`.

## 3. .3.84 and .3.129: why a done journal may be absent after `Store::open`

A start-up that is not a first launch runs the startup recovery and then the automatic backup (`src/store.rs`) `[OBS]`. If the newest verified backup is older than 24 h, or there is none, a new one is written. `done/` journals whose game that backup holds as final with `journal_seq` equal to the journal's last sequence are then deleted (SDD-chess-store 3.11.8, "Collecting `journal/done/`") `[OBS]`. So recovery can move a journal to `done/` and the same `open` call can remove it. This is the documented behaviour.

**Test change.** Each of the eight tests now takes a verified backup before the game is final in the database (`d4_support::pre_terminal_backup`). It is young enough to satisfy the 24 h rule and does not hold the game as final, so the journal is retained. Every earlier assertion is kept unchanged. Added: `assert_only_backup` (the premise held: no newer backup was written) in each test, and `!jpath.exists()` in the abort and void tests. No production change.

| Test | Original invariant, still asserted |
|---|---|
| recovery: `ct_st_009_a_game_end_with_no_finalize_is_finalized_once_at_startup` | finalized once, rating moves once, journal in `done/` only, second start changes nothing |
| recovery: `an_abort_record_is_applied_and_closed` | `Finalized`, row aborted, journal closed |
| recovery: `a_voided_record_that_the_store_has_not_applied_is_applied_at_startup` | `Finalized`, row voided, `ended_at`, journal closed |
| recovery: `b_r03_a_journal_under_two_names_is_finished_by_the_scan` | `FinishedClose`, old name gone, one link |
| d4_faults: `b_r03_an_error_between_the_link_and_the_removal_is_repaired_by_the_next_start` | two names after the injected error; `FinishedClose`, one link |
| d4_fixes_faults: `the_b_r03_repair_at_startup_syncs_the_journal_directory` | failed `journal/` sync gives `Failed`; old name gone, one link |
| recovery_kill: `b_r03_a_kill_between_the_link_and_the_removal_is_repaired_at_startup` | two names after the kill; `FinishedClose`; second start changes nothing |
| recovery_kill: `ct_st_009_a_kill_between_the_game_end_and_the_finalize_commit_finalizes_once` | both kill points: finalized or closed once, rating settled once, journal in `done/` |

Not asserted here: collection through `Store::open` itself. The collection rule has unit tests in `src/backup.rs` (matching sequence collected, other sequence kept, voided collected) `[OBS]`.

**Collection after a `Failed` outcome (d4_fixes_faults case): the SDD does not settle it.** 3.11.8 says "a done journal for game `g` is deleted only if the newest verified backup contains `g` as a final game with `journal_seq` equal to the journal's last sequence". The note under the state diagram says "`Done → [*]` is guarded by the rule in 3.11.8" `[OBS]`. The only stated guard is the backup content, so the text permits the collection, but it says nothing about the recovery outcome or an unsynced `journal/` directory `[INF]`. Intent is not confirmed, so this part of the .3.84 acceptance is not met by the engineer. Filed as **chess-a0r.3.140** (minor). The changed test does not depend on the answer.

## 4. .3.130: `StoreExists`

`src/error.rs` test module: `StoreExists` maps to `Code("Internal{id}")` (SDD 3.8 row, note 34) and is removed from the expected gap list. Test only.

**chess-app (report only, not edited).** `chess-app/src` has no `StoreExists` and no `create_fresh` reference `[RAN grep]`. `recovery.rs` states that fresh-store creation is not provided yet, and `CoreRecovery::from_store_error` handles only `Missing` and `Corrupt` `[OBS]`. No conversion from `StoreError` to a protocol code was found in `chess-app/src` `[RAN grep]`. So chess-app does **not** map `StoreExists` to `Internal{id}` today. The command that would (`CreateFreshStore`, F-A07) is not built `[INF]`; protocol types are chess-a0r.3.14.

## 5. .3.131: clippy

`tests/journal_faults.rs`: `common::append(&w, 1, p)` became `common::append(w, 1, p)`. No suppression.

## 6. .3.134: set-aside tests and mutations

New tests in `tests/create_fresh_interrupt.rs`:

- `ct_st_016_d158_each_sync_barrier_is_on_the_named_directory_after_the_named_moves`: each of the seven syncs is made to fail; checks which directory it is on (a second fault plan rooted at the archive takes its hits), the order, and the exact names moved and left.
- `ct_st_016_d158_journal_locks_are_held_until_the_last_rename_is_synced`: a child is stopped after the reservation, after the first rename, after the last rename and at the last sync; the parent's `try_lock` on both live journals must give `WouldBlock`, and succeed after the kill.
- `ct_st_016_d158_a_classification_error_moves_nothing`: unreadable `journal/done` or `backups/`; error, no reservation, tree unchanged.

Mutations of `src/store/fresh.rs`, each applied to a separate copy of the repository in the session scratch directory (the shared tree was not edited for this); the four new tests were run for each `[RAN]`:

| Mutation | Result: the failing test (the other three passed) |
|---|---|
| M5: barrier after the others moved to after the provenance renames | barrier test, "Absent failing Archive sync 1: moved" |
| M6: data directory synced where the archive should be | barrier test, "Absent failing Archive sync 0: no error" |
| M9: journal locks taken and dropped before the renames | lock test, "set_aside.after_reserve@0: live.jnl is not locked by create_fresh: Ok(())" |
| MC-late: classification after the reservation | classification test, reservation hits 1, expected 0 |
| MC-swallow: classification error read as "not provenance" | classification test, returned `Ok(SetAside ..)` |

Power loss is not tested and nothing is claimed about it.

## 7. .3.133: probe before the set-aside

`prepare_fresh` calls `probe_durability` (now `pub(crate)`) after `check_database` and before the journal locks. New test `ct_st_016_d71_a_failed_volume_probe_refuses_before_anything_moves` (3 database states by 9 fixtures; injected errno 45 at `sync.probe`).
Before the change: failed, the reservation was reached (`left: 1, right: 0`) `[RAN]`. After: passes (section 8). No unsupported volume was tested `[UNV]`.

## 8. Final verification

(filled in below)

### 8.R Reviewer results (independent review, not the author's; 2026-12-03 and 2026-12-04)

Stance: Reviewer, software-engineer agent that did not write the change. rustc and cargo 1.99.1, HEAD d2a1def plus the uncommitted diff. The diff of `chess-store`, `chess-domain`, `chess-rules` and `chess-engine` had SHA-256 `a5bcd1a8...987f33` before the runs and after them. Desk review: no gate is passed or approved by it.

| Run | Result `[RAN]` |
|---|---|
| `CHESS_REQUIRE_STOCKFISH=1 cargo test -p chess-rules -p chess-domain -p chess-engine -p chess-store --features chess-store/test-support --locked --offline --no-fail-fast` (2026-12-03 19:41 to 20:55) | exit 0; 1415 passed, 0 failed, 4 ignored (rules 244 and 4 ignored, domain 234, engine 148, store 789) |
| Changed targets in that run | recovery 19, recovery_kill 7, d4_faults 6, d4_fixes_faults 19, journal_faults 11, create_fresh_interrupt 11; all passed |
| `cargo test -p chess-store --doc --locked --offline` (feature off) | exit 0; 2 compile_fail doctests passed |
| `ct_st_070` again, from the built lib test binary, after the later SDD-chess-store edit | 2 passed |
| `cargo clippy -p chess-store --features test-support --all-targets --locked --offline -- -D warnings`; the .3.131 command (`--test journal_faults`) | both exit 0 |
| `cargo fmt -p chess-store -p chess-rules -p chess-domain -p chess-engine -- --check`; `cargo fmt --all -- --check` on 2026-12-03 | both exit 0 |

Mutations, each in a scratch copy with its own target directory. Rows other than the last ran the four new tests of `create_fresh_interrupt`.

| Mutation | Result `[RAN]` |
|---|---|
| control (no change) | 4 passed |
| M5: barrier after the others moved to after the provenance renames | barrier test fails |
| M6: data directory synced where the archive should be | barrier test fails |
| M9: journal locks taken and dropped before the renames | lock test fails (`after_reserve@0`) |
| locks dropped just before the last data-directory sync | lock test fails (`sync@6`) |
| .3.133 probe removed | probe test fails |
| .3.133 probe moved after the archive reservation | probe test fails |
| call to `collect_done_journals` removed from `maybe_auto_backup`; lib, recovery, recovery_kill, d4_faults, d4_fixes_faults | **all pass (246 tests)**: these do not detect it |

Not run by the reviewer: `ci/check.sh` (it stops at `chess-app`, which another engineer was editing); the feature-off `chess-store` test targets other than the doctests; clippy for the other three crates (known failure .3.147); workspace build; cargo-deny; the author's M-series other than M5, M6, M9; power loss; an unsupported volume.

Verdict: APPROVE for .3.84 (with .3.129), .3.130, .3.131, .3.133 and .3.134. No assertion was removed or weakened in the diff. Findings are on the beads.
