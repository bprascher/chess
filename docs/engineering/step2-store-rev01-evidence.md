# Step 2 chess-store, FIND-CR54-REV-01 and FIND-132-1: evidence

Issues: chess-a0r.3.143, .3.132, .3.147, .3.161 (code remainder). Date 2026-12-04. Stance: Engineer, then Reviewer (section 7). rustc and cargo 1.99.1, `--offline --locked`, own target directory.
Nothing here is approved by the author. The issues stay open for independent review.

Tags: `[RAN]` executed, `[OBS]` read in the code or document, `[INF]` inferred, `[UNV]` unverified.

## 1. Gate

| Work | Gate | Status |
|---|---|---|
| .3.143 restore fix | G1 (inside `chess-store`; no interface, edge, error code, stored format or new file name change) | **PENDING** system-architect desk review of the built change |
| .3.132 ruling A | G2 | APPROVED by Brian Prascher, 2026-12-03 session, as recorded on the bead: "I pass G2 for 'start fresh' moving the log aside (chess-a0r.3.132)." Conditions R1-01 to R1-04 (review section 3.4). Code review pending |
| .3.147 | G0 (test only) | self-checked |
| .3.161 code comment | G0 (comment only) | self-checked |

## 2. .3.143: restore on a zero-length `chess.db` beside a non-empty `-wal`

**Failing first** `[RAN]`. `tests/zero_db_wal_restore.rs` on the unfixed `restore.rs`: 7 of 7 cases failed (the eighth test is the child-process entry). The failures show the `-wal` gone:

| Case | Failure on unfixed code |
|---|---|
| T-5 successful restore | no `chess.db.pre-restore-*-wal` |
| T-6 corrupt backup; no `store.id`; injected error before the swap | changed `chess.db-wal` |
| T-7 zero-length backup source | the `-wal` beside the source was removed, result `Corrupt` |
| R1-03 injected error at a swap failpoint | changed `chess.db-wal` |
| R1-03 kill at `restore.after_aside` | no copy of the `-wal` under any name |

This turns F-132-1 from `[INF]` into a reproduced result on the Rust path. One test, T-7 with `chess.db` itself given as the backup, was added after that run and was not seen failing.

**Fix** (`src/restore.rs`). `refuse_other_live_processes` returns `Ok` for a `chess.db` that is a regular file of length 0 (`symlink_metadata`, R1-04). `verify_backup` returns `Corrupt` for a regular file of length 0, also through a symlink, before any open. After the fix: 9 of 9 passed `[RAN]`.

| Condition | Where |
|---|---|
| R1-01 restore fix before ruling A | built and run green before `fresh.rs` was edited |
| R1-02 dated note to store SDD note 36 | added |
| R1-03 error and kill at `restore.after_aside`, `restore.unlink_old_wal`, `restore.rename_staged` | two tests, three `-wal` forms each; WAL bytes survive and a retry succeeds |
| R1-04 zero-length test on regular files only | as above; a symlinked or non-regular `chess.db` keeps the registry check |

## 3. .3.132: "start fresh" completes in this state

**Failing first** `[RAN]` on the unfixed `fresh.rs` (restore already fixed): T-1, T-2, T-3 and T-4 cases failed (`StoreExists`): 1 test in `create_fresh.rs`, 5 in `create_fresh_interrupt.rs`, 2 in `zero_db_wal_start_fresh.rs`. T-8 passed, as it must.

**Fix** (`src/store/fresh.rs`, `check_database`). A non-empty `chess.db-wal` beside a zero-length regular `chess.db` returns `Ok` without opening or copying anything. The `-wal` is read before the length, so a first launch caught half way is not taken for this state `[INF]`. Moved set, order, syncs and `Store::open` are unchanged.

| Case | Test |
|---|---|
| T-1 | `zero_db_wal_start_fresh.rs::t1_...` (bare and full directory, with and without `store.id`, three WAL forms) |
| T-2 | `create_fresh_interrupt.rs` with new `Db::ZeroWal` in the error, kill, interrupted-retry and sync-barrier tests; `zero_db_wal_start_fresh.rs::t2_...` for a directory with no provenance trace (injected error only) |
| T-3 | `create_fresh_interrupt.rs::ct_st_016_d71_...` includes `Db::ZeroWal` |
| T-4 | `create_fresh.rs::ct_st_016_refuses_a_live_journal_lock_beside_a_zero_length_database_and_wal` |
| T-8 | existing refusals in `create_fresh.rs`; `zero_db_wal_start_fresh.rs::t8_...` (directory and symlink as `chess.db`) |

The journal-lock test inside `create_fresh_interrupt.rs` was not extended to `ZeroWal`. `wal_forms()` moved from `nf4_refusal.rs` to `tests/common/wal.rs`, unchanged.

**Documents** (additive, dated 2026-12-04): architecture D-119 and D-126 rows, section 11.4.24, the amendment list and decision log; store SDD notes 14 and 27(a) (pointers), note 36 (R1-02), new note 37, version row; requirements Decision Log and change-history rows; RELEASE_NOTES. No requirement statement changed. `validate-mermaid.mjs` on the architecture and store SDD: 21 blocks, 0 failed `[RAN]`.

## 4. .3.147

`crates/chess-engine/tests/pool.rs`: `ENGINE_COUNT as u32` became `u32::try_from(ENGINE_COUNT).expect(...)`. No suppression. The command in the bead, with `RUSTFLAGS='-D warnings'`, exit 0 `[RAN]`. `cargo test -p chess-engine --test pool`: exit 0 `[RAN]`.

## 5. .3.161 code remainder

The sentence "mate = 0 means the player whose turn it is has been checkmated" is in the `MoveEvalRow` doc comment (`src/api_analysis.rs`).

`migrations/0001_init.sql` was **not** edited, because its exact text is depended on:
- `tests/open.rs::the_v1_fixture_schema_part_is_the_migration_it_claims_to_copy` asserts that `tests/fixtures/schema-v1.sql` contains the whole migration file, and the fixture header says "Frozen fixture ... Do not edit" `[OBS]`.
- The `move_eval` comment sits inside the `CREATE TABLE` statement, so a changed comment would change `sqlite_master.sql` in new databases `[INF]`.
- `drift_guard` strips comments; no checksum of the file was found by search `[OBS]`.

The meaning is already in the store SDD `move_eval` note and architecture 7.2.

## 6. Test and static check results

| Command | Result |
|---|---|
| `cargo test -p chess-store --features test-support --no-fail-fast` (all suites; before the last reorder in `fresh.rs`) | exit 0, 52 result lines, 802 passed, 0 failed `[RAN]` |
| Rerun after the reorder: `--lib`, `create_fresh`, `create_fresh_interrupt`, `zero_db_wal_start_fresh`, `zero_db_wal_restore`, `nf4_refusal`, `campaign`, `drift_guard`, `restore`, `restore_faults` | exit 0, 10 result lines, 281 passed, 0 failed `[RAN]` |
| `cargo clippy -p chess-store --all-targets --features test-support -- -D warnings` (final source) | exit 0 `[RAN]` |
| `RUSTFLAGS='-D warnings' cargo clippy -p chess-rules -p chess-domain -p chess-engine -p chess-store --all-targets --keep-going -- -D warnings` (final source) | exit 0 `[RAN]` |
| `cargo fmt -p chess-store -p chess-engine --check`; `git diff --check` on `crates`, `docs`, `RELEASE_NOTES.md` | exit 0 `[RAN]` |

**Baseline:** there is no clean full baseline from before these edits. The baseline run was stopped, because later builds in the same target directory replaced test binaries it had not yet run. The failing-first runs in sections 2 and 3 are the before-change evidence.

## 7. Reviewer pass (same agent, so not an independent review)

| Point | Result |
|---|---|
| A `chess.db` that is a **symlink** to a zero-length file keeps today's restore registry check, as R1-04 requires; SQLite may then delete a `-wal` beside the target `[INF]`, not tested | Open, Minor; for the desk reviewer to decide whether to file it |
| Skipping the registry check for a zero-length database does not weaken the live-process refusal: an empty main file gives an empty registry today `[INF]`; retained journal locks still refuse | No action |
| After ruling A the `-wal` is archived without any look at its content; it might hold committed data, which no built command reads | Accepted with the ruling; recorded in note 37 |
| Race between the database check and the renames (another process creating a store) exists for every accepted state, not only this one | Concurrent recovery commands not covered |

## 8. Not run, not analyzed

Full-suite run after the final reorder (targeted rerun only); `ci/check.sh`; `chess-app` and anything that builds it (another engineer is editing it); tests without `test-support`; `cargo-deny`; sanitizers; coverage; power loss; other volumes; Intel Macs; concurrent recovery commands; import in this state; a zero-length `chess.db` beside a non-empty `-journal` on the restore path; opening the store after a kill during a restore beyond the `Missing` answer.

## 9. Addendum 2026-12-04: unreadable files and the symlink case (`chess-a0r.3.143.1`, `.3.143.2`)

Gate: `.143.1` stays inside `chess-store` and returns the earlier error values; classed G1 by the engineer, desk review **PENDING**. Nothing is approved.

**Failing first** `[RAN]`, new `tests/zero_db_wal_refusal.rs` on the code of sections 2 and 3: restore over a mode-000 zero-length `chess.db` returned `Ok`; a mode-000 zero-length backup source returned `Corrupt`; `create_fresh` on a mode-000 database returned `Unavailable{Io(Other)}`. With a first fix that checked read access only, `create_fresh` on a mode-400 database still returned `Unavailable{ReadOnly}` (the same defect class, found here, not in the review).

**Pre-change confirmation** `[RAN]`: the same file against `restore.rs` and `store/fresh.rs` from `HEAD` (scratch copy, since removed): restore over the unreadable database was refused with the expected value and an unchanged tree; every unreadable or non-writable `create_fresh` case was `StoreExists` with an unchanged tree; the unreadable backup source passed the error-value assertion and failed only because the old code deleted the live `-wal` (FIND-132-1).

**Fix.** `restore.rs`: `require_readable`, a plain `File::open`, for the zero-length live database and the zero-length backup source; failure is `Unavailable{Io(Other)}`. `store/fresh.rs`: for the zero-length-plus-`-wal` state, a plain read-and-write open (no create, no truncate); failure is `StoreExists`. SQLite still opens neither file.

**Symlink (`.143.2`)** `[RAN]`, live `chess.db` a symlink to an empty file in another directory, committed frames in the target's `-wal`, alias `-wal` garbage, header only, real frames or absent:

| Operation | `-wal` beside the link | `-wal` beside the target |
|---|---|---|
| Restore, success or missing backup | kept (aside name on success) | **deleted** |
| `create_fresh` (`StoreExists`) | kept | kept |

The restore defect is **open**. Closing it means changing review condition R1-04 and note 37(b), recorded with Brian's G2 ruling for `.3.132`; that is outside a G1 fix, so no code was changed. The test `observed_restore_over_a_symlinked_empty_database_deletes_the_wal_beside_the_target` records the defect and must be turned round with a fix. Candidate, not built `[INF]`: also skip the SQLite registry check when the link resolves to a regular zero-length file.

**Documents:** dated additive notes to store SDD note 37 (with a version row), architecture 11.4.24 and RELEASE_NOTES; they narrow the "never opens" wording. No requirement statement changed; the requirements Decision Log was not touched.

**Results** `[RAN]`, own target directory, sources unchanged during the run (checksums):

| Command | Result |
|---|---|
| `cargo test --offline --locked -p chess-store --features test-support --no-fail-fast` | exit 0, 53 result lines, 809 passed, 0 failed, 0 ignored |
| `cargo clippy --offline --locked -p chess-store --all-targets --features test-support -- -D warnings` | exit 0 |
| `cargo fmt -p chess-store --check` | exit 0 |
| `git diff --check -- crates docs RELEASE_NOTES.md` | exit 0 (an unscoped run reports trailing whitespace in `.pm/CR-53-timeout-requirements.md`, not touched here) |

**Reviewer pass** (same agent, not independent): the plain open is a check before use, so a mode change between it and later steps is not covered; `fs::File::open` closing a descriptor releases this process's POSIX locks on that file, judged harmless for a zero-length database no connection can be using `[INF]`.

**Not run, not verified:** independent review; running as root; ACLs and macOS privacy denials; an unreadable `-wal` beside a readable zero-length database; `Store::open` on a symlinked empty `chess.db` with a `-wal` only beside the target (may delete it `[INF]`); a SQLite lock held by another process on a zero-length `chess.db` during restore, which the skipped check no longer sees `[INF]`; Mermaid validator (no diagram changed); `ci/check.sh`; other crates; tests without `test-support`; coverage; sanitizers; power loss; other volumes; Intel Macs.

### 9.1 Disposition of `.3.143.2`, 2026-12-04

Brian Prascher, 2026-12-04, reply "B" (relayed; recorded on the bead): no code change, accepted as a known limitation; R1-04 and the `.3.132` G2 ruling unchanged. This replaces "open" in section 9. Dated notes added to store SDD (after note 37), architecture 11.4.24, RELEASE_NOTES, and the requirements Decision Log and change history; the test comment now says it pins the limitation. `[RAN]` `--test zero_db_wal_refusal`: 7 passed; `cargo fmt -p chess-store --check` and scoped `git diff --check`: exit 0.

## 10. Symlinked empty database fixed, 2026-12-04 (`chess-a0r.3.143.3`)

**Gate:** G2, passed by Brian Prascher, 2026-12-04, as recorded on the bead: "I pass G2 to fix the linked empty database case (chess-a0r.3.143.3)", scope reply "A" (fix both opening and restoring; reverses "B" on `.3.143.2`). This replaces section 9.1 and, to that extent, review condition R1-04 and store SDD note 37(b).

**Failing first** `[RAN]`, `tests/zero_db_wal_refusal.rs` on the unfixed code: 8 passed, 2 failed. Open: with no `-wal` beside the link, bare and `store.id`-only directories returned `Ok` and changed the target, with and without a target `-wal`; a full directory with a target `-wal` returned `Missing` after changing the target. Cases with a `-wal` beside the link already passed. Restore: the target `-wal` changed (the test stops at the first failing case). The two unreadable-target tests passed before the fix, so they pin the earlier error values.

**Change.** `open.rs`: new private `is_link_to_empty_file`; before the probe, such a link gets a plain read open (failure: `Unavailable{Io(Other)}`) and then `Missing`. `restore.rs`: the live-process check follows the link (`fs::metadata`) when deciding that the database is empty. `fresh.rs`: not changed. No public signature, error code, stored format or schema changed.

**Tests.** `observed_restore_over_a_symlinked_empty_database_deletes_the_wal_beside_the_target` is replaced by `restore_over_a_symlinked_empty_database_keeps_the_wal_beside_the_target`; added: unreadable target on restore and on open, and `open_refuses_a_symlinked_empty_database_and_changes_nothing` (bare, `store.id`-only, full; alias `-wal` garbage, header, frames, absent; target `-wal` present and absent). The existing `create_fresh` test (refuses, keeps both) is unchanged.

**Results** `[RAN]`, own target directory, `chess-store` sources unchanged across the runs (checksums):

| Command | Result |
|---|---|
| `caffeinate -i cargo test --offline --locked -p chess-store --features test-support --no-fail-fast` | exit 0, 53 result lines, 812 passed, 0 failed, 0 ignored |
| `cargo clippy --offline --locked -p chess-store --all-targets --features test-support -- -D warnings` | exit 0 |
| `cargo fmt -p chess-store --check`; `git diff --check -- crates docs RELEASE_NOTES.md` | exit 0 |

**User-visible outcome chosen by the engineer** (the conservative one): every link to an empty file is refused on open with `Missing`, including a bare directory with no `-wal` anywhere, which before opened as a new store. Restore needs `store.id` and start fresh refuses a link, so a directory without `store.id` has no in-app way out `[OBS]`, not tested.

**Reviewer pass** (same agent, not independent): the link is examined before use, so retargeting between the check and a later open is not covered; the NF-2 recovery open is not reachable for this state because the refusal returns first `[OBS]`.

**Not run, not verified:** independent review; a dangling link, or a link to a non-empty file, with a `-wal` beside the target; running as root; ACLs and macOS privacy denials; power loss; other volumes; Intel Macs; concurrency; `ci/check.sh`; other crates; tests without `test-support`; coverage; sanitizers; Mermaid validator (no diagram changed).

## 11. Done journal retained on a name collision, 2026-12-05 (`chess-a0r.3.166`, `.3.167`)

**Gate:** G1 (inside `chess-store`; no public signature, error, stored format or schema change). System-architect desk review: **PENDING**, not requested yet. Independent review: pending.

**Failing first** `[RAN]`, lib `backup::`: 19 passed, 1 failed (`a_done_journal_is_retained_beside_a_different_live_file_of_the_same_name`: the `done/` file had been deleted).

**Change.** `backup.rs`, `collect_done_journals`: a `done/` file is collected only if the same name in `journal/` is absent or is the same file (device and inode). A different file, or any other error reading that name, keeps it (SDD 3.10.1).

**Tests added** (`backup.rs`, all through `maybe_auto_backup`): the collision case; one file under both names is still collected; the automatic backup collects a done journal it holds (`.3.167`).

**Results** `[RAN]`, `--offline -p chess-store --features test-support`: lib `backup::` 20 passed; `d4_faults` 6, `d4_fixes` 19, `d4_fixes_faults` 19, `d4_verify` 14, `d4_verify_faults` 1, `recovery` 19, `recovery_kill` 7 passed, 0 failed; `cargo clippy --all-targets -- -D warnings`, `cargo fmt -p chess-store --check`, `git diff --check -- crates/chess-store`: exit 0. Mutation for `.3.167` (scratch copy, `collect_done_journals` call removed): `[RAN]` lib `backup::` 18 passed, 2 failed, including `the_automatic_backup_collects_a_done_journal_it_holds`.

**Reviewer pass** (same agent, not independent): the live name is checked before the removal, so a file that appears in `journal/` between the two is not covered.

**Not run:** other test targets, other crates, tests without `test-support`, `ci/check.sh`, coverage, power loss, concurrency, Intel Macs.
