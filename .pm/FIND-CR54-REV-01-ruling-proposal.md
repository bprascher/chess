# Ruling proposal: FIND-CR54-REV-01 (zero-length `chess.db` beside a non-empty `-wal`)

Task `chess-a0r.3.132`, baseline B18. Author: system-architect, Architect stance, 2026-12-03. Version 0.1, PROPOSAL.
Nothing is implemented, decided or approved. Tags: `[OBS]` read, `[RAN]` executed, `[INF]` inferred, `[UNV]` not verified.

## 1. The state

| Operation | Behaviour today | Evidence |
|---|---|---|
| `Store::open` | `Missing`, before SQLite touches the file | `[OBS]` `open.rs` (`wal_before_probe`); test `nf4_7b` |
| `Store::create_fresh` | `StoreExists`, nothing moved, every time | `[OBS]` `store/fresh.rs` `check_database`; `[RAN]` by the filing reviewer |
| `RestoreService::restore` | **Opens the zero-length database read-only and queries it before anything else. SQLite deletes the `-wal`** | `[OBS]` `restore.rs` `refuse_other_live_processes` calls `coord::other_live`; `[RAN]` below; the Rust path itself not run |

The state needs outside damage (truncation of `chess.db`). A set-aside and a first launch cannot create it `[INF]` (store SDD note 27(a)).

`[RAN]` 2026-12-03, system Python, SQLite 3.54.1, scratch directory only: with a zero-length database beside a 12,392-byte `-wal`, a read-only open alone left the WAL; a read-only open followed by any query of the schema deleted it. The crate bundles its own SQLite through `rusqlite` 0.41.1, so the effect on the product is `[INF]`; the code comment in `open.rs` records the same behaviour as run.

## 2. New finding (needs filing)

**F-132-1, Major.** Restore in this state deletes the `-wal` before it links the old files aside, even if the restore then fails (bad backup, no `store.id`). Restore is one of the two recoveries offered for `StoreMissing`, so a user following the dead end of this bug can lose the only remaining bytes of the earlier database. It breaks this task's "no earlier bytes lost" and the preservation intent of DAT-5 and DAT-8(b) `[INF]`. SQLite itself will not read those WAL frames against an empty main file, so the loss is of bytes for manual recovery.

## 3. Options

| Option | Behaviour | WAL kept | User gets out | Gate |
|---|---|---|---|---|
| **A (recommended)** | "Start fresh" accepts this state and moves the `-wal` into `missing-<date>` with the other items, without opening SQLite on the original | Yes | Yes | G2 |
| B | Keep the refusal; report a different error that says restore from a backup | Yes, only with the F-132-1 fix | Only with a usable backup | G2 (new error) |
| C | Keep behaviour; tell the user to move the files by hand | Yes, if done right | By manual file work; weak against NFR-9 | G0/G2 text |
| D | `Store::open` moves the files itself | Yes | Yes | G2; breaks NF-4 "a refusal writes nothing". Reject |

## 4. Recommended ruling

1. **`create_fresh` (A).** In `check_database`, when `chess.db` is a regular file of length 0 and `chess.db-wal` has content, allow the set-aside to proceed and return from the check **without** copying or opening anything. The existing D-158 order then moves `chess.db-wal` (a non-provenance item) into the archive; the zero-length `chess.db` stays and is completed as a new store. No change to the moved set, order, syncs, formats or protocol.
2. **Restore (F-132-1).** `refuse_other_live_processes` returns `Ok` for a zero-length `chess.db` without opening it (an empty file holds no process registry). The existing swap then hard-links the database and `-wal` aside as `chess.db.pre-restore-<ms>[-wal]`, byte for byte.
3. **Restore source.** `verify_backup` refuses a zero-length file as `Corrupt` without opening it, so the new `pre-restore` pair cannot lose its `-wal` by being picked as a backup `[INF]`.

Why A: the main file holds no bytes, the WAL is preserved whole, the existing recovery offer starts working, and no new error or protocol change is needed. Confidence: Medium (not built; SQLite behaviour observed only through Python).

Trade-off to accept: `create_fresh` no longer refuses here although the WAL might hold committed data. That data is preserved in `missing-<date>` but no built command reads it.

Interruption under A `[INF]`: while `chess.db-wal` is still in the data directory, open keeps answering `Missing`. After it moves, open still answers `Missing` while any provenance trace remains; once none remains the directory opens as new with a new identity. A retry finishes the rest.

## 5. Gate

| Part | Class | Reason |
|---|---|---|
| Ruling A | **G2, Brian** | Changes what a public Store operation does on data preservation; needs dated notes on D-119/D-126 and store SDD notes 14 (as amended) and 27(a) |
| Restore fixes (items 2, 3) | G1, desk review | Inside `chess-store`; no interface, edge, format or contract change; stops unintended deletion. Can be built now, without waiting for the ruling |

Requirement text: no change to NFR-9, DAT-5 or DAT-8 is needed `[INF]`. Not G3.

## 6. Test specification

Fixture: reuse `wal_forms()` (garbage, 32-byte header, real frames) from `tests/nf4_refusal.rs`; zero-length `chess.db`; with and without `store.id`; with and without a valid `backups/` entry and a journal. "Manifest" is a path and byte comparison.

| ID | Case | Pass when |
|---|---|---|
| T-1 | `open`, then `create_fresh` | `create_fresh` succeeds; a `missing-*` folder holds `chess.db-wal` byte-equal to the original; every other earlier file is present unchanged; new `store.id` differs; a second `open` succeeds |
| T-2 | Injected error and process kill after reservation, after each rename and at each sync | No earlier byte lost; open answers `Missing` while the WAL or a provenance trace remains; retry completes |
| T-3 | Volume probe failure (with `chess-a0r.3.133`) | D-71 refusal, root unchanged |
| T-4 | Locked journal | `Busy`, root unchanged |
| T-5 | Restore from a valid backup in this state | Succeeds; `chess.db.pre-restore-*-wal` byte-equal to the original WAL |
| T-6 | Restore that fails (corrupt backup; no `store.id`; injected error before the swap) | Error as today; manifest unchanged, WAL included |
| T-7 | Restore with a zero-length file given as the backup, with a `-wal` beside it | `Corrupt`; both files unchanged |
| T-8 | Existing refusals: non-empty schema-bearing database, committed schema in a WAL, unreadable database, non-regular `chess.db` | Still `StoreExists`, unchanged |

T-5 to T-7 should be written first and seen to fail on current code; that turns F-132-1 from `[INF]` into a reproduced result. Effort `ESTIMATE`, opinion: restore fix and tests 45 min; ruling A and tests 60 min.

`fresh.rs` is being changed under `chess-a0r.3.133` and tests added under `chess-a0r.3.134`; build this after those land.

## 7. For Brian

| # | Decision | Recommendation |
|---|---|---|
| 1 | G2: "start fresh" sets the `-wal` aside and completes in this state (option A) | Approve |
| 2 | File F-132-1 and fix it now under G1, before any recovery front-end | Yes (PM can task it; not a Brian gate) |

## 8. Not verified

The Rust restore path in this state (not run; `cargo` was not used); behaviour of the bundled SQLite; a zero-length `chess.db` beside a non-empty `-journal` on the restore path (a Python read-only query with a made-up journal left it in place `[RAN]`, which says little about a real hot journal); import in this state; concurrent recovery commands; power loss and other volumes.
