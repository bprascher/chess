# Independent Review: Store::create_fresh

**Date:** 2026-12-01  
**Task:** `chess-a0r.3.81.4` (B10)  
**Mode:** Reviewer only; separate invocation from implementation task `.3.81.3`.  
**Scope:** Approved CR-43 contract, `Store::create_fresh`, CT-ST-016, and implementation evidence.  
**Gate:** Review task under approved CR-43. This review is not a human gate approval.

## Verdict

**FAIL — three Major findings.** Do not accept the implementation deliverable or close CR-43 until the findings are corrected and independently rechecked. The focused tests pass, but they do not cover a valid schema held in the WAL, a live journal lock, or reopening after an interrupted partial move.

## Evidence reviewed

- Implementation: `crates/chess-store/src/store/fresh.rs`, `crates/chess-store/src/error.rs`, `crates/chess-store/src/store.rs`.
- Tests: `crates/chess-store/tests/create_fresh.rs`.
- Contract: `docs/design/SDD-chess-store.md` §3.9.1 notes 14 and 23, §3.9.1 note 27; architecture Addendum O / D-127; `.pm/CR-43-D119-empty-database-reconciliation.md`.
- Engineer evidence: `docs/engineering/step2-store-CR43-evidence.md`.

## Findings

### FIND-CR43-REV-01 — Major: immutable classification ignores committed WAL schema/data

**Location:** `crates/chess-store/src/store/fresh.rs:66-90`.  
**Evidence:** `check_database` opens the main file using a URI ending in `?immutable=1`, then counts only objects visible in `sqlite_master`. An independent Python SQLite reproduction kept a new WAL-mode database open after committing `CREATE TABLE` and a row: the main file was 4096 bytes, a non-empty WAL existed, and an immutable read of the main path reported zero schema objects. The reviewed classifier therefore sees an empty database despite a committed schema/data set in the WAL. It then treats the WAL as a movable trace (`fresh.rs:108-134`, `:49-55`), moves it aside, and continues first launch.

This violates the contract that the decision reflects what SQLite reads and that schema-bearing databases are refused. It can expose a fresh empty store while committed prior data remains only in the set-aside directory. The component-test spec explicitly defines the state of a zero-length database with a non-empty WAL by SQLite's recovered view (`docs/engineering/store-rework-specs.md:55` and §2.2); this review reproduction demonstrates the analogous non-zero main-file state.

**Close by:** classify the effective database state without discarding committed WAL contents or changing the refusal contract; add a regression with an uncheckpointed committed schema/data WAL and assert `StoreExists`, byte-preserved database/WAL/sidecars, and no `missing-*` directory.

### FIND-CR43-REV-02 — Major: no refusal for a live locked journal

**Location:** `crates/chess-store/src/store/fresh.rs:37-56,108-134`.  
**Evidence:** The candidate tree includes `journal/` and renames it without probing journal locks. No call to the journal lock/probe path exists in this module. The active Store SDD contract says `create_fresh` returns `Busy` if any `journal/*.jnl` is locked by a live process and requires a CT-ST-016 locked-journal case (`docs/design/SDD-chess-store.md:718`).

Renaming a journal directory while a live writer holds an open locked journal can detach the writer's journal from the path used by the new store. The new first launch can then proceed while the old process continues writing into the set-aside tree. This creates split live state and violates the explicit exclusion rule.

**Close by:** check every applicable journal lock before reserving/moving anything, fail `Busy` with no filesystem changes when any lock is held, and add a two-process/held-lock regression that verifies all source paths and bytes remain untouched.

### FIND-CR43-REV-03 — Major: retry test does not verify safe `Store::open` after partial set-aside

**Location:** `crates/chess-store/src/store/fresh.rs:43-56`; test `crates/chess-store/tests/create_fresh.rs:147-173`.  
**Evidence:** `store.id` is sorted last, but earlier candidates such as `journal/` and `backups/` can already have moved when a rename fails or the process stops. The current interruption test simulates a prior destination containing a moved journal and leaves `store.id` in the data root, but retries `create_fresh` directly; it never calls `Store::open` in that intermediate state. The SDD says interruption leaves traces split and `Store::open` answers `Missing` while any trace remains (`docs/design/SDD-chess-store.md:718`). Yet D-126 treats `missing-*` as benign and permits an empty database with only a valid `store.id` to complete first launch (note 22, lines 740-741). After the journal has moved and before `store.id` moves, the root can therefore look like the latter permitted state, hiding the split provenance from `Store::open`.

**Close by:** add a fault-injected rename interruption after moving a real journal but before moving a valid `store.id`; assert `Store::open` returns `Missing` and writes nothing, then assert retry preserves all prior provenance. If the required invariant cannot be met with the current ordering/state detection, return to the owner for a design disposition before changing the contract.

## Validation performed

- `[RAN] cargo test -p chess-store --test create_fresh` — 5 passed, 0 failed (0.19 s).
- `[RAN]` Python `sqlite3` WAL reproduction — uncheckpointed committed schema/data was invisible to `immutable=1`; output: `main_size 4096 wal_exists True wal_size 12392`, `immutable_schema_objects 0`.
- `[OBS]` Reviewed the source, contract, tests, and implementation evidence listed above.
- `[UNV]` No process-kill or injected-rename test was run; no live-lock two-process reproduction was run; the full workspace suite and power-loss behavior were not run.

## Acceptance criteria

| Criterion | Result | Evidence |
|---|---|---|
| Independent verdict and evidence-backed findings are recorded | Met, with FAIL verdict and three Major findings | This artifact and the bead findings below |
| Reviewer invocation is distinct from implementer | Met | Separate task `.3.81.4`, distinct from implementer `.3.81.3` |
| Every finding is captured and dispositioned under the engineering process | Findings captured as Major beads; disposition pending implementer/PM follow-up | Finding IDs recorded on `.3.81.4`; not accepted or closed by reviewer |

## Limits

No fixes were made. No human gate was approved. No broad tests, process-kill experiment, live lock test, or physical power-loss test was run. The `StoreExists` error mapping documentation correction is tracked separately and is outside this implementation verdict.
