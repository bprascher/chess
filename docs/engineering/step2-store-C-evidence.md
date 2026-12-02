# Step 2, chess-store part C: implementation and evidence

Engineer stance. Baseline B7. Gate: [GATE-113](gates/GATE-113-chess-store-C.md), **G3 PENDING** Brian Prascher. This record does not approve the gate, close `chess-a0r.3.8`, or close GATE-109 condition `chess-a0r.3.60`.

> **Status correction, 2026-11-30:** The dated header above is historical. Brian approved GATE-113 on 2026-11-30; the current gate status is recorded in [GATE-113](gates/GATE-113-chess-store-C.md). The initial validation and “open issues” snapshots below describe an earlier implementation state and are superseded by “Fresh engineer verification” at the end of this file. The implementation task remains open pending its full acceptance disposition and the separate Reviewer task. GATE-109 condition `chess-a0r.3.60` remains open.

## Scope and trace

| Allocation / acceptance | Code and test evidence | State |
|---|---|---|
| DD-ST-020: 24-hour automatic backup cadence | `crates/chess-store/src/backup.rs`; unit test `backup::tests::automatic_backup_is_verified_and_runs_again_only_after_24_hours`; invoked after startup from `Store::open` | Implemented; focused test passed |
| DD-ST-020: keep newest three automatic copies; preserve pre-upgrade and pre-import copies | `backup.rs`; unit test `automatic_retention_prunes_only_automatic_backups_to_three` | Implemented; focused test passed |
| DD-ST-020: collect done journals only when verified backup has terminal row at matching sequence | `backup.rs::collect_done_journals`; unit test `done_journal_is_collected_only_when_backup_has_same_terminal_sequence` | Implemented; focused test passed |
| `backup.after_copy` GATE-109 condition 3 callsite | `backup.rs::maybe_auto_backup`; child kill test `backup_after_copy_kill_preserves_a_completed_move` in `tests/crash.rs` | Wired; kill test passed |
| DD-ST-021: copy restore, replay retained journals, finalize order, slots last, `unrestored/` | `src/restore.rs`, `src/repo/restore.rs`; `tests/restore.rs` (26), `restore_faults.rs` (8), `restore_kill.rs` (4 x 100 kills) | Implemented; `[RAN]` green |
| `restore.after_replay`, `restore.before_rename` GATE-109 condition 3 callsites/tests | `restore.rs`; `restore_faults.rs::the_restore_failpoints_are_reached_by_the_real_restore`; `restore_kill.rs` | Wired; 100 kill rounds each `[RAN]` |
| DD-ST-022: typed snapshot export, import transaction, five lookups, pre-import copy, post-check | `src/rowio.rs`, `src/repo/rowio.rs`, `src/store/part_c.rs`; `tests/rowio.rs` (20), `rowio_faults.rs` (7, 2 x 100 kills) | Implemented; `[RAN]` green |
| CT-ST-070: every `StoreError` maps to its catalogue code | `error.rs::tests::ct_st_070_*` (exhaustive match, SDD 3.8 table cross-check) | Done for this crate; app catalogue itself is chess-app's (see below) |
| Failure-mode campaign over all store commands | `tests/campaign.rs` | Implemented; 36 rows, 237 error, 79 kill, 32 busy cells `[RAN]` |
| `CreateFreshStore` / F-A07 | no code | Omitted per task instruction; no new store operation added |

## Changes made so far

- Automatic backup checks verified backup files of all prescribed kinds for freshness; creates a verified `backups/chess-*.db` copy when none is newer than 24 hours.
- Pruning touches only automatic `backups/chess-*.db` files and retains three. It does not prune `chess.db.bak-v*` or `chess.db.pre-import-*`.
- Done-journal collection checks the copied database's terminal status and `journal_seq` against the scanned journal's last sequence; uncertainty keeps the journal.
- Startup suppresses the automatic backup when a different process is live. Backup errors are logged and do not fail startup.
- A child process killed at `backup.after_copy` leaves a verified backup containing a completed move; reopening the store preserves the move.
- The current store read pool is opened read-only with `query_only`; SQLite rejected `VACUUM INTO` on that connection. The backup uses a separate connection to the source database, reads from it, and writes only the copy target.

## First engineer-pass validation snapshot (historical; see latest verification below)

| Command | Result |
|---|---|
| `cargo test -p chess-store backup::tests --lib` | `[RAN]` 13 passed, 0 failed |
| `cargo test -p chess-store --features test-support --test crash backup_after_copy_kill_preserves_a_completed_move -- --exact` | `[RAN]` 1 passed, 0 failed; child stopped at `backup.after_copy` |
| `cargo test -p chess-store --features test-support --test fault_injection the_wired_failpoints_are_reached_by_the_real_open_and_upgrade -- --exact` | `[RAN]` 1 passed, 0 failed; `backup.after_copy` reached through real startup |

The initial baseline invocation `cargo test -p chess-store --no-fail-fast && cargo test -p chess-store --features test-support --no-fail-fast` ran the default-feature suites successfully, then compilation of the feature-enabled crash test failed on an unused import introduced in this change. The import was removed and the new focused feature-enabled test passed afterward. A clean full baseline rerun is pending.

## First-pass open issues snapshot (historical; see latest verification below)

- Restore and RowIo remain unimplemented. Their public surfaces and restore/import stored-data effects are covered by GATE-113, which remains pending.
- `backup.after_copy` tests process kill, not machine power loss. No power-loss simulation has been run.
- The automatic backup and retention tests use temporary databases. No multi-process backup/restore campaign has run yet.
- CT-ST-070 requires the application error catalogue, which is outside this crate's ownership; any missing boundary belongs in a tracked finding and app-side follow-up.
- A fresh Reviewer pass has not happened. No human approval is claimed.

## Second engineer pass (Engineer stance, this record is not an approval)

### What was broken first, and fixed
1. `cargo fmt --check` failed (`backup.rs`, `tests/crash.rs`): `cargo fmt -p chess-store`.
2. `clippy -D warnings` failed (`collapsible_if` in `backup.rs::collect_done_journals`): collapsed with a let-chain.
3. The full default suite (`[RAN]`, 20 min) had one failure, `first_launch::ds_store_files_are_not_traces_of_a_lost_store`: the new automatic backup ran on the **first launch** and left a `backups/chess-*.db` that reads as a trace of a lost store (and would also postpone the first real backup 24 h). Fix: `Store::open` takes no automatic backup in the open that created the store (`store.rs`); test `restore.rs::a_first_launch_writes_no_automatic_backup_and_the_next_start_does`. **Behaviour decision for Brian/SA to confirm (finding FIND-C-02).** The unused-import compile error noted above had already been removed.

### New public items (G2 for Brian; none is in the SDD with a signature)
`RestoreService{new, with_process, with_migrator, with_clock, restore}`, `RestoreReport`, `UnrestoredJournal`, `UnrestoredReason`; `Store::export_snapshot`, `ExportSnapshot` (nine read methods), `Store::apply_import`, five `Store::find_*` lookups; `ImportPlan`, `PlayerImport`, `GameImport`, `Merge`, `ImportOutcome`, `PreferencesRow`, `RatingRow`, `GameTagRow`, `AppSettingRow`; `StoreError::ImportInvariant{check}`; `ExclusiveReason::{Restore, Import}`. Reused unchanged: `PlayerRecord`, `GameRecord`, `MoveRow`, `MoveEvalRow`, `VariationRecord`. Registered failpoints added (not in the SDD list): `restore.after_aside`, `restore.after_rename`, `sync.restore_file`, `sync.restore_dir`, `import.after_pre_import`, `import.before_commit`. No schema, journal-format or dependency change.

### Behaviour that the SDD does not state (assumptions, ASM-C-n)
- ASM-C-1: aside name `chess.db.pre-restore-<epoch ms>` (`.<k>` on collision); the old `-wal`/`-shm` are hard-linked beside it and the old database is **never opened** by the restore (opening a damaged file could run WAL recovery on it).
- ASM-C-2: pre-import copy name `chess.db.pre-import-<YYYYMMDDTHHMMSSZ>` (`-<k>` on collision), as the SDD's ASM-ST-2 left it open.
- ASM-C-3: the restored copy has `process_heartbeat` and `game_lease` emptied (they describe the backup's moment; a row of a pid that is alive again would read as a live peer).
- ASM-C-4: a journal the store refuses (`InvariantViolated`/`NotFound`), an unreadable one, one of another store, and one whose game cannot get its slot go to `journal/unrestored/` after the swap; a failed move leaves the file in place and is logged. A header-only journal is left where it is.
- ASM-C-5: after the rename nothing fails the restore; a failed directory sync sets `RestoreReport.directory_synced = false`.
- ASM-C-6: the restore refuses with `InvariantViolated` when ELO-1 fails for a replayed Player.
- ASM-C-7: the restore needs `store.id` (`Corrupt` without it: a store that lost it, F-A-FIND-007, cannot be restored).
- ASM-C-8: precondition, not checked: no `Store` handle of the directory is open in the calling process.
- ASM-C-9: `apply_import` waits `sync_backlog(5 s)`, runs `recover::startup`, and requires `store.id` for the open-game probe.

### Failure-mode campaign (CR-A3)
`tests/campaign.rs` runs on D1's `FaultPlan`. Rows: players (6: register, insert_computers, rename, archive, update_preferences, set_app_setting), games (start_game, set_analysis_used), journal and apply (journal_append, apply_records, apply_records_game_end), lifecycle (finalize_game, abort_game, void_unreadable_game, reset_player), analysis and jobs (upsert_move_eval, save/delete_variation, enqueue_job, enqueue_unevaluated_games, claim/heartbeat/complete/fail, enqueue_failed_once_per_start), leases and registry (lease_upsert/beat/delete, process_heartbeat, register_process), `open_for_resume_damaged` (the six `journal.rebase.*` points), `apply_import`, `restore`, and the three opens (first launch, automatic backup, upgrade). Per row the failpoints the command reaches are **discovered** (zero delay on every registered name) and compared with the row's declared set. Per reached failpoint: EIO, ENOSPC and EROFS injection (store-unavailable family), and a SIGKILLed child; per row: a held database write lock (busy). After each cell the directory is reopened (startup recovery) and must pass `integrity_check`, ELO-1 for all Players, "every `Move` of a live journal is in the database, a done journal keeps its records", and be all-or-nothing (dump equals the unfaulted before or after state). `[RAN]` 36 rows, 237 error cells, 79 kill cells, 32 busy cells, 0 failures (200 s).
Not covered: power loss (no simulation exists; `fullfsync` behaviour is `[UNV]` beyond the F_FULLFSYNC call), a kill of the store thread inside one SQLite statement, commands with no failpoint have only the busy cell (their atomicity is one SQLite transaction), and the failpoints in `NOT_REACHED_BY_A_STORE_COMMAND` (`finalize.after_journal_end`, `finalize.after_commit_before_rename`, `reset.after_commit_before_voided_record` are sequenced by chess-app's `GameSession`: GATE-109 condition 3 owner chess-a0r.3.60, still open for them). Observation: a finalize applied from a journal (`apply_records`, recovery, restore) does not reach `finalize.before_commit`, which exists only on the live `finalize_game` path; `apply.before_commit` covers it.

### CT-ST-070
`error.rs::tests::ct_st_070_every_store_error_maps_to_its_catalogue_code` matches every `StoreError` variant without a wildcard (a new variant does not compile) to its SDD 3.8 code and checks the SDD table text. **Remaining (not this crate):** the app-side mapping into the protocol catalogue. Seven variants are missing from the SDD 3.8 table (finding FIND-C-03, SA/SDD amendment, which I may not edit): `HasUnfinishedGames`, `VariationTooLarge`, `NotOwner`, `Internal`, `GameParked`, `BacklogFull`, `JournalGap`. The table rows `Leased` and `Journal(JournalError)` are no `StoreError` variants.

### UT-ST-038
`restore.rs`, `rowio.rs` and `store/part_c.rs` are in `SCANNED_PUBLIC_FILES` and in the no-SQL file list; the planted-leak test covers them.

### Hand mutants (57, over restore, rowio, backup)
Restore R1..R25 (25 of 25 killed), RowIo W1..W27 (24 mutants: 23 killed, 1 survived), backup B1..B8 (8 of 8 killed): 56 of 57 killed. The survivor, W20 (removing the first `Exclusive{Import}` check in `Store::apply_import`), is equivalent: the same check runs again on the store thread; the outer one only answers earlier. Eleven first-round mutants did not compile under `-D warnings` and were re-run with `-A warnings`. Tests were added from survivors (R8, R23, B2, B3, B5). Runner: scratchpad `mut/run.py` (kept out of the repo).

### Coverage `[RAN]` (cargo llvm-cov, line coverage, the part C binaries plus lib)
`restore.rs` 88.5 %, `repo/restore.rs` 95.7 %, `rowio.rs` 92.1 %, `repo/rowio.rs` 94.7 %, `store/part_c.rs` 95.9 %, `backup.rs` 95.9 %, `error.rs` 97.5 %. Uncovered in `restore.rs`: the error arms of I/O calls that need a failing filesystem (rename, hard link). Statement coverage only; MC/DC not measured.

### Process order, honestly
The restore implementation was written before its tests (not test-first); its tests were then shown sensitive by mutants R1..R25. RowIo was test-first: 17 tests ran red against a stub that returned `Internal` (`[RAN]`), then the implementation.

## Fresh engineer verification (2026-11-30)

### [Engineer] Scope and current gate

GATE-113 is approved by Brian (2026-11-30), as recorded in the gate artifact and Beads gate `chess-e80`. This authorizes acceptance of the Part C G3/G2 design and implementation scope. It does not close `chess-a0r.3.8`, certify this engineer’s evidence, or close GATE-109 condition `chess-a0r.3.60`. F-A07 / `CreateFreshStore` remains omitted.

The original statements above that RestoreService and RowIo were unimplemented, and that the full rerun was pending, were accurate at their earlier snapshot. They are superseded: current source contains the restore and row-I/O implementations, and the focused verification below was independently rerun by this Engineer stance. The earlier statements are retained to preserve chronology.

### Acceptance criteria

| Criterion | Result | Evidence / limit |
|---|---|---|
| Automatic backup cadence and retention (D-35) | **Met** | `cargo test -p chess-store backup::tests --lib`: 15 passed. Includes 24-hour cadence, verified backup, retention, and journal collection tests. |
| Restore replays retained journals | **Met** | `cargo test -p chess-store --test restore`: 26 passed; `cargo test -p chess-store --features test-support --test restore_faults --test rowio_faults --test restore_kill`: restore faults 8 passed; restore kills 5 passed including 100-round kill cases at each restore point. |
| FaultPlan kill and store-unavailable handling; no completed move lost | **Met for exercised process-kill and injected store-error cases** | Restore and import failure suites passed; `backup_after_copy_kill_preserves_a_completed_move`: 1 passed; campaign passed (below). |
| Genuine machine power-loss evidence | **Not met** | No power-loss simulator or hardware test was available. SIGKILL/process-kill and injected EIO/ENOSPC/EROFS do not prove physical power-loss behavior or device-cache persistence. `fullfsync` behavior beyond the configured call remains unverified. |
| Failure injection per failure-mode table | **Met for the implemented FaultPlan campaign** | `cargo test -p chess-store --features test-support --test campaign`: 3 passed, 0 failed, 200.07 s. The target emits no intermediate row/cell counts. The campaign invokes all registered failpoint rows and validates recovery invariants. |

### Fresh commands and results

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | `[RAN]` exit 0 |
| `cargo test -p chess-store backup::tests --lib` | `[RAN]` 15 passed, 0 failed |
| `cargo test -p chess-store --test restore` | `[RAN]` 26 passed, 0 failed |
| `cargo test -p chess-store --test rowio` | `[RAN]` 20 passed, 0 failed |
| `cargo test -p chess-store --features test-support --test restore_faults --test rowio_faults --test restore_kill` | `[RAN]` restore_faults 8, restore_kill 5, rowio_faults 7; 20 passed, 0 failed |
| `cargo test -p chess-store --features test-support --test campaign` | `[RAN]` 3 passed, 0 failed; 200.07 s |
| `cargo test -p chess-store --features test-support --test crash backup_after_copy_kill_preserves_a_completed_move -- --exact` | `[RAN]` 1 passed, 0 failed |
| `cargo test -p chess-store --features test-support --test fault_injection the_wired_failpoints_are_reached_by_the_real_open_and_upgrade -- --exact` | `[RAN]` 1 passed, 0 failed |
| `cargo clippy -p chess-store --all-targets -- -D warnings` | `[RAN]` exit 0 |
| `cargo test -p chess-store --no-fail-fast` | **Incomplete / failed**: one unrelated D4 test `d4r_03_startup_does_not_delete_a_journal_because_of_a_symlink` failed at `tests/d4_fixes.rs:83` (`symlink_metadata` returned ENOENT); rerunning it alone reproduced the failure. The runner was then interrupted while `first_launch::rw1_01_a_first_launch_killed_at_a_random_instant_is_never_missing_afterwards` was still running (>60 s). This whole-crate result is not green. |

### Remaining findings and dispositions

- **FIND-C-02 / ASM-C-1, ASM-C-2, ASM-C-3, ASM-C-6, ASM-C-7, ASM-C-9:** Brian’s GATE-113 approval covers the Part C behavior and public surfaces in the package, including the implementation details described in these items. The approval does not change the SDD text; these details remain documented as built behavior under the approved gate.
- **ASM-C-8:** the requirement that no `Store` handle for the directory be open when restore starts is a caller precondition and is not checked by the service. Keep this limitation visible to the independent Reviewer and app consumer.
- **FIND-C-03:** seven `StoreError` codes are still absent from SDD 3.8; this needs a Systems Engineer/Architect-owned SDD follow-up and is outside this crate’s authority. No SDD baseline text was changed in this work.
- **FIND-C-04 / `chess-a0r.3.60`:** `finalize.after_journal_end`, `finalize.after_commit_before_rename`, and `reset.after_commit_before_voided_record` remain app-side GATE-109 condition work; this task does not close that condition.
- **FIND-C-05:** `finalize.before_commit` exists only on the live `finalize_game` path; journal apply uses `apply.before_commit`.
- A fresh independent Reviewer pass has not occurred. GATE-113 approval is not a substitute for the separate Reviewer task `chess-a0r.3.9`.
- The full default-feature crate suite is not green: the reproduced D4 symlink test failure is in the shared worktree and is outside the Part C repair scope. The randomized first-launch kill test also did not complete in this run.
- Power-loss is not simulated. The issue’s power-loss acceptance text therefore remains unmet and requires an explicit disposition or an available power-loss test environment before `chess-a0r.3.8` can be reported fully accepted.
- The claims about full workspace test counts, the prior campaign’s row/cell totals, mutation counts, and coverage are retained from the other model’s engineering report; they were not independently rerun here. Line coverage remains the only reported coverage level; MC/DC was not measured.

### [Reviewer]

Not performed by this Engineer stance. The independent Reviewer task remains open and must inspect the code and rerun relevant evidence separately.

## Human disposition after Engineer verification (2026-11-30)

Brian accepted the disclosed absence of genuine machine power-loss simulation as an open release risk: decision `chess-a0r.3.70`, retained risk `chess-a0r.3.71`. This accepts the verification gap for the current Part C delivery; it does not claim that physical power-loss behavior was tested. The separate GATE-113 approval is recorded at decision `chess-a0r.3.69` and gate `chess-e80`. The independent Reviewer task `chess-a0r.3.9` remains required before downstream store review work.

## Engineer rework after independent review (2026-11-30)

This section records attempted fixes for reviewer findings; it does not disposition them. Independent re-review remains required.

- **FIND-C-RV-01:** `swap_in` now relinks any removed old `-wal`/`-shm` names from the synced aside hard links if either unlink or the staged database rename fails. If rollback itself fails, the aside links are retained and the rollback failure is logged. Feature-only failpoints `restore.unlink_old_wal`, `restore.unlink_old_shm`, and `restore.rename_staged` support deterministic error injection. The regression commits a marker while a WAL connection is open, injects each failure in turn, verifies sidecar names and WAL bytes, then reopens the old database and reads the committed marker.
- **FIND-C-RV-02:** automatic-backup freshness now requires `user_version` in the supported range `1..=latest`, plus `player` and `game` core tables, before `quick_check` can qualify a candidate. A regression proves a valid empty SQLite candidate does not suppress creation of a real backup; a synthetic newer `latest` test proves an older supported schema remains eligible.

### Rework verification [RAN]

| Command | Result |
|---|---|
| `cargo test -p chess-store --features test-support --test restore_faults ct_st_053_a_failed_sidecar_unlink_or_staged_rename_keeps_old_wal_state_readable -- --exact` | 1 passed, 0 failed |
| `cargo test -p chess-store --lib backup::tests` | 17 passed, 0 failed |
| `cargo test -p chess-store --features test-support --test restore_faults` | 9 passed, 0 failed |
| `cargo test -p chess-store --features test-support --test campaign` | 3 passed, 0 failed; failure campaign 205.97 s |
| `cargo test -p chess-store --test restore` | 26 passed, 0 failed |
| `cargo test -p chess-store --features test-support --test restore_kill` | 5 passed, 0 failed; 51.52 s |
| `cargo fmt -p chess-store -- --check` | passed |
| `cargo clippy -p chess-store --all-targets -- -D warnings` | exit 0 |
| `git diff --check` | passed |

**Disposition:** Engineer implementation complete; FIND-C-RV-01 and FIND-C-RV-02 await an independent Reviewer recheck. The full default crate suite was not rerun during this rework. The previously reported D4 symlink test failure remains unaddressed and outside these findings. The human-accepted power-loss release risk `chess-a0r.3.71` remains open.
