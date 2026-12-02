# Review: chess-store Part C

**Date:** 2026-11-30  
**Baseline:** B7; SDD-chess-store v1.0; CR-A3  
**Stance:** Reviewer (fresh invocation; independent from the Engineer pass)  
**Scope:** `crates/chess-store` Part C backup, restore and RowIo implementation; Part C tests.  
**Intent:** `chess-a0r.3.8`; approved package [GATE-113](gates/GATE-113-chess-store-C.md). Brian approved GATE-113 (`chess-a0r.3.69` / `chess-e80`). The power-loss evidence gap is separately accepted as an open release risk (`chess-a0r.3.70` / `chess-a0r.3.71`).

## Baseline and tool runs [RAN]

Toolchain: `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `cargo 1.99.1 (5f94df478 2026-08-27)`.

| Command | Result |
|---|---|
| `cargo test -p chess-store --test restore` | 26 passed, 0 failed (4.29 s) |
| `cargo test -p chess-store --test rowio` | 20 passed, 0 failed (2.23 s) |
| `cargo test -p chess-store --features test-support --test restore_faults` | 8 passed, 0 failed (2.76 s) |
| `cargo test -p chess-store --features test-support --test rowio_faults` | 7 passed, 0 failed (20.34 s) |
| `cargo test -p chess-store --features test-support --test restore_kill` | 5 passed, 0 failed (50.88 s) |
| `cargo test -p chess-store backup::tests --lib` | 15 passed, 0 failed (0.11 s) |
| `cargo test -p chess-store --test d4_fixes d4r_03_startup_does_not_delete_a_journal_because_of_a_symlink -- --exact` | **Failed** at `tests/d4_fixes.rs:83`: `symlink_metadata` returned `ENOENT` (0.14 s). This is the pre-existing D4 regression outside this Part C review scope, but it makes the crate baseline non-green. |
| `python3` / stdlib `sqlite3`: create empty SQLite file; query `PRAGMA quick_check`, `user_version`, and table presence | `quick_check='ok'`, `user_version=0`, no `game` table. This validates the input used to assess Finding 2; it is not a test of the Rust function. |

The full crate suite was not rerun in this Reviewer pass. The Engineer record says its broad default run was interrupted at a long randomized first-launch test; that claim is not independently verified here. The independent D4 test rerun above reproduces the reported D4 failure.

## Gate and change check

GATE-113 is approved by Brian. The implementation adds consumer-facing restore and RowIo APIs, which the approved gate package classifies G3 with G2 public-interface items. I found no Part C schema migration, journal-format version change, or dependency edge change in the inspected tree. The concrete signatures are not specified in the SDD; they are within the public surface covered by GATE-113.

## Findings

### FIND-C-RV-01 — Major — restore can leave the old active database without its WAL after a pre-rename error

**Confidence:** Confirmed by code-path inspection; syscall failure was not injected.  
**Location:** `crates/chess-store/src/restore.rs:631-658`, especially `:651-657`; caller `:603-619`.

`link_and_clear_wal` hard-links the old `-wal` and `-shm` beside the aside database, then removes the original sidecar names one at a time. Once removal starts, any `remove_file` error returns immediately. `swap_in` then also returns an error if `fs::rename(staged, db)` fails. The cleanup at `:610-614` intentionally removes aside links only before sidecar removal starts; after that point there is no rollback that restores the original sidecar names beside the still-active `chess.db`.

Therefore an error removing the second sidecar after the first was removed, or an error renaming the staged database after both were removed, leaves the old `chess.db` active without its original WAL. SQLite may then open the base database without committed state that was present only in the WAL. The aside links retain bytes, but ordinary opens of `chess.db` do not consult them. This contradicts the SDD and module contract that every pre-swap failure leaves the active store untouched.

The existing `restore.after_aside` fault test injects at `restore.rs:649`, before `removal_started` is set and before either original sidecar is removed. The other restore faults target staging, the pre-rename checkpoint, or post-rename sync; none exercise failure during either `remove_file` or the final `rename`.

**Closure criterion:** Add an injectable filesystem operation or equivalent isolated test seam for failure on each old-sidecar removal and on the staged-file rename. For every injected pre-rename error, assert the old database plus its original WAL/SHM state is unchanged and readable with the same committed rows. Implement rollback/relink behavior for every error after sidecar removal begins, or otherwise restructure the swap so the old active sidecars remain available until the new database is installed. Rerun the restore fault and kill suites.

### FIND-C-RV-02 — Minor — automatic-backup freshness check accepts a valid empty SQLite database as a verified store backup

**Confidence:** Confirmed by code inspection and SQLite reproduction.  
**Location:** `crates/chess-store/src/backup.rs:60-94`, especially `:81-94`.

`candidate_backups` accepts any path named `chess-*.db`. `newest_verified_backup` then treats a candidate as verified when it opens read-only and `PRAGMA quick_check` returns `ok`; it does not check `user_version` or required store tables. A valid empty SQLite database satisfies that check (`quick_check='ok'`, `user_version=0`, no `game` table). If such a file is present under a candidate name and has an mtime within 24 hours, `maybe_auto_backup` reuses it and skips creating a backup of the actual store. In contrast, restore validation at `restore.rs:736-747` rejects `user_version == 0`.

This can suppress the D-35 backup cadence while no usable store backup exists. The current backup tests verify created copies and age/retention behavior but do not test a structurally valid non-store SQLite candidate.

**Closure criterion:** Make freshness eligibility verify a store database (at minimum a supported nonzero schema version and required core schema, in addition to `quick_check`) while retaining support for legitimate older pre-upgrade backups. Add a regression test that places a valid empty SQLite database in the automatic-backup namespace and proves startup creates a real store backup rather than treating the empty file as fresh.

## Failure-mode assessment

| Failure mode | Observed handling | Reviewer assessment |
|---|---|---|
| Error before restore swap | Stage is removed; DB remains untouched in exercised staging and pre-rename failpoints | Covered for injected failpoints; partial WAL-sidecar unlink and rename syscall errors are not covered (FIND-C-RV-01). |
| Process kill during restore | Child kill tests at replay, before rename, after aside, and after rename passed independently | Process-kill behavior covered; this does not model machine power loss. The latter is an accepted open release risk, not a verified behavior. |
| Invalid/unreadable journal | Scan error becomes an `UnrestoredJournal`; move occurs after swap | Exercised for corrupt and foreign-store journals. Directory scan/entry errors are suppressed via `entries.flatten()` and metadata failures are skipped at `restore.rs:413-427`; behavior under unreadable directory entries remains unverified. |
| Import transaction error | `apply_import` uses one exclusive transaction and rolls back on returned errors | Tests pass for mid-plan, invariant, and pre-commit fault cases. |
| Bad backup candidate | Restore rejects `user_version == 0` | Restore-side validation is stronger than automatic-backup freshness discovery (FIND-C-RV-02). |

## Interface and stored-data assessment

- Backup cadence, automatic retention, and done-journal collection follow the B7 design in the inspected code. `backup::tests` passed, but a structurally invalid candidate can pass the freshness check (FIND-C-RV-02).
- Restore performs migration before replay, applies preterminal journal records before terminal records, finalizes in `ended_at`/UUID order, then inserts slots. The 26 restore component tests passed.
- RowIo uses typed UUID-bearing rows, a pinned WAL read snapshot, a pre-import copy, one exclusive import transaction, and a post-import rating invariant check. The 20 RowIo tests and 7 fault tests passed.
- No DDL or journal-format change was found in scope. The public API signatures are reviewed against the GATE-113-approved surface because the SDD names the entities but does not define all concrete signatures.
- `CreateFreshStore` remains absent, consistent with the open F-A07 decision `chess-a0r.3.36`.

## Conformance statement

The reviewed code is Rust. No MISRA, CERT, or AUTOSAR standard is identified as applicable to this crate in the reviewed inputs. Clippy was not independently run in this Reviewer pass; a clean Clippy result would not by itself establish standards conformance. This review found no `unsafe` in the inspected Part C modules. It was not a full crate-wide security or concurrency proof.

## Verdict

**FAIL — Major finding open.** The restore swap can lose the old database's committed WAL state on an error after sidecar removal begins. Automatic backup selection also has a verification gap (Minor). GATE-113 approval is recorded, but this Reviewer verdict does not approve the gate or disposition findings. The known D4 symlink regression independently fails when rerun.

## Not reviewed / limits

- No source or test files were modified in this Reviewer stance.
- No true machine power-loss simulation was run; this is the human-accepted open release risk `chess-a0r.3.71`.
- No full default-feature crate suite, full workspace suite, mutation run, sanitizer run, security scan, or target-hardware run was performed in this review.
- The status of journal directory enumeration errors, restore/import same-process misuse outside documented preconditions, and imported game replacement involving changed participants was not fully validated; no finding is asserted for those questions here.

## Independent re-review of FIND-C-RV-01 and FIND-C-RV-02 (2026-11-30)

**Stance:** fresh Reviewer invocation after Engineer rework. This addendum supersedes the earlier FAIL verdict only for the two findings listed below; it does not establish machine power-loss behavior or change the accepted release risk `chess-a0r.3.71`.

### Re-review evidence [RAN]

| Command | Result |
|---|---|
| `cargo test -p chess-store --features test-support --test restore_faults ct_st_053_a_failed_sidecar_unlink_or_staged_rename_keeps_old_wal_state_readable -- --exact` | 1 passed, 0 failed |
| `cargo test -p chess-store --lib backup::tests` | 17 passed, 0 failed |
| `cargo test -p chess-store --features test-support --test restore_faults` | 9 passed, 0 failed |
| `cargo test -p chess-store --test restore` | 26 passed, 0 failed |
| `cargo test -p chess-store --features test-support --test restore_kill` | 5 passed, 0 failed (50.02 s) |
| `git diff --check` | passed |

### Finding dispositions

- **FIND-C-RV-01 — FIXED (uncommitted working-tree change).** `restore.rs::link_and_clear_wal` now relinks any removed old `-wal`/`-shm` names from the synced aside hardlinks after an unlink failure. `swap_in` performs the same rollback after the staged database rename fails; if rollback itself fails, it logs the error and retains the aside links. The new test-support failpoints inject at both unlinks and the staged rename. The regression holds a committed marker in WAL, then verifies both old sidecar names and WAL bytes before reopening `chess.db` and reading the marker. The focused regression, full restore fault suite, regular restore suite, and kill suite all passed.
- **FIND-C-RV-02 — FIXED (uncommitted working-tree change).** `backup.rs::newest_verified_backup` now requires a nonzero schema version no newer than the embedded latest, both `player` and `game` tables, and `quick_check == "ok"`. The empty-database regression proves `quick_check` alone would say `ok`, the candidate is rejected, and a real store backup is created. The older-version predicate regression confirms a supported older schema remains eligible. All 17 backup unit tests passed.

### Verdict

**PASS for the re-reviewed fixes.** Both findings meet their stated closure criteria. This verdict does not approve GATE-113 (already approved by Brian), close the findings or implementation issue, or clear the known D4 symlink test failure. The full default crate suite was not rerun. No machine power-loss test was run; risk `chess-a0r.3.71` remains open.

### Re-review limits

Clippy was not independently rerun in this Reviewer invocation; the Engineer reported it passing after rework. The whole-store campaign was also not rerun by this Reviewer; the Engineer reported 3/3 passed after the new failpoint names were included.
