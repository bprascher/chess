# Store CR-43 implementation evidence — CT-ST-016

**Task:** `chess-a0r.3.81.3`  
**Baseline:** B10; CR-43 approved by Brian Prascher 2026-12-01.  
**Gate:** CR-43 approved human gate; implementation limited to its approved contract.  
**Status:** Implementation rework is in progress after independent review `.3.81.4` returned FAIL. Two findings are addressed in this revision; FIND-CR43-REV-03 remains blocked on design disposition.

## Engineer

### Contract implemented

`Store::create_fresh` is an associated async operation in `store/fresh.rs`. The database classifier now probes a private copy of the database and SQLite sidecars with a normal read-only connection, so committed WAL frames participate in the schema/version check without SQLite changing source `-shm` bytes. A zero-length database beside a nonempty WAL is refused before SQLite opens it because SQLite can remove that WAL. Existing empty databases remain in place. Schema-bearing, non-SQLite, or integrity-check-failing databases return `StoreError::StoreExists` before moving provenance.

Before reserving a destination, fresh-start now opens and locks each existing `journal/*.jnl` and holds those locks across the set-aside renames. If any journal is locked or cannot be safely examined, it returns `StoreError::Busy` before any root path moves. It continues to rename `store.id`, `.store.id.tmp-*`, `journal/`, `backups/`, SQLite sidecars, and named backup/restore/pre-import artifacts into a newly reserved `missing-<UTC date>/` destination. Existing destination names cause the next numeric suffix to be tried; destinations are created exclusively and never merged or overwritten. The data directory and destination directory are synced after renames, and `store.id` is moved last.

`Store::open` was not changed for D-126. Restore/import behavior for empty databases remains unresolved `[UNV]`.

### CT-ST-016 cases added

| Case | Test |
|---|---|
| Absent DB first launch | `ct_st_016_absent_database_completes_first_launch` |
| Zero-byte DB accepted and retained | `ct_st_016_empty_database_is_left_in_place_and_traces_are_moved_exactly` |
| Non-zero schemaless DB accepted | `ct_st_016_nonzero_schemaless_database_is_accepted` |
| Schema-bearing and unreadable DB refused before moving traces | `ct_st_016_refuses_schema_bearing_and_unreadable_databases_without_moving_traces` |
| Committed schema in an uncheckpointed WAL is refused with source DB/WAL/SHM bytes preserved | `ct_st_016_refuses_committed_schema_in_a_wal_without_changing_database_files` |
| A live journal lock in a second process returns Busy without moving root entries or reserving a destination | `ct_st_016_refuses_a_live_journal_lock_without_changing_the_root` |
| Exact moved top-level set, including `backups/` and named SQLite artifacts | `ct_st_016_empty_database_is_left_in_place_and_traces_are_moved_exactly` |
| Existing destination is preserved; suffix allocated on retry after a modeled partial set-aside | `ct_st_016_collision_and_interrupted_partial_set_aside_are_never_reused` |

The existing interruption test models a process stopping after the journal has been moved and before `store.id` is moved. It verifies a retry uses a new destination and leaves the prior destination unchanged; it does not kill a process during a rename. Review FIND-CR43-REV-03 demonstrates that D-126 currently allows this intermediate root state to be treated as first launch. No `Store::open` behavior or partial-set-aside contract was changed while this ambiguity is being dispositioned.

## Reviewer

Independent review `.3.81.4` returned **FAIL** with three Major findings. Its report is `docs/engineering/reviews/REV-store-create-fresh-2026-12-01.md`. FIND-CR43-REV-01 and FIND-CR43-REV-02 are addressed by this implementation revision and require fresh independent verification. FIND-CR43-REV-03 remains open pending an approved design disposition.

## Validation

| Command | Result |
|---|---|
| `rustfmt --edition 2024 --check crates/chess-store/src/store/fresh.rs crates/chess-store/tests/create_fresh.rs` | `[RAN]` PASS |
| `git diff --check -- crates/chess-store/src/store.rs crates/chess-store/src/error.rs crates/chess-store/src/lib.rs` | PASS |
| `cargo check -p chess-store` | Initial run before API re-export adjustment: FAIL (private `store::fresh` module). The public re-export was corrected; the integration test subsequently compiled the crate. A separate `cargo check` was not rerun. |
| `cargo test -p chess-store --test create_fresh` | `[RAN]` rework run: 8 passed, 0 failed, 0 ignored, 0.20 s. The first rework attempt failed because a read-only SQLite open changed source SHM bytes; switching classification to a private copy restored source-byte preservation. |
| `cargo test -p chess-store --lib ct_st_070_every_store_error_maps_to_its_catalogue_code` | `[RAN]` 1 passed, 0 failed, 193 filtered out, 0.00 s. |
| `cargo test -p chess-store --test nf4_refusal nf4_4_to_8_empty_database_beside_each_data_trace_is_refused_and_nothing_is_written` | `[RAN]` 1 passed, 0 failed, 13 filtered out, 0.58 s. This confirms the existing D-126 `Store::open` refusal still holds for each data trace. |

## Gaps and limits

- FIND-CR43-REV-03 design disposition and its required Store::open test remain open.
- CT interruption/retry is modeled with a pre-existing partial destination; no process-kill or injected rename failure is tested yet.
- The journal lock test holds a real kernel file lock in a child process; it verifies Busy before reservation/move, but does not test a journal created concurrently after the directory scan.
- Physical power-loss behavior is not tested.
- Restore/import behavior for an existing empty database is intentionally not analyzed or decided `[UNV]`.
- The Store error mapping table has no `StoreExists` row yet; the existing SDD D-119 text already names this refusal variant. This documentation alignment remains for the assigned architecture reconciliation/review process.
- Coverage percentage was not measured.
- No bead was closed; no commit, push, or remote Beads sync was made.
