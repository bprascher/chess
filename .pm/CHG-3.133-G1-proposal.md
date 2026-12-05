# CHG-3.133: create_fresh probes the volume before it moves anything

- Issue: chess-a0r.3.133 (FIND-CR54-REV-02). Baseline B18. Author: software-engineer (Engineer stance).
- Gate: **G1, PENDING**. Approver role: system-architect (desk review). Not self-approved.
- Driver: SDD-chess-store 3.9.1 note 14 item 2: `create_fresh` "refuses on a failed volume probe (D-71, D-109) **before** moving anything." The SDD is not edited.

## Change

1. `crates/chess-store/src/open.rs`: `probe_durability` goes from private to `pub(crate)`. Body unchanged.
2. `crates/chess-store/src/store/fresh.rs`, `prepare_fresh`: call `probe_durability(data)?` after `check_database` and before `lock_journals`. This follows the order of note 14 items 1, 2, 3.

## Gate answers

| Question | Answer |
|---|---|
| More than one component (Q1) | No. Inside `chess-store`; one new use inside the crate (`store::fresh` to `open`). |
| Public signature, interface, stored format (Q2, Q5) | No signature or format change. No new error variant: `create_fresh` already returned `DurabilityUnsupported` (from `Store::open`, after the set-aside) and the SDD 3.8 table has the row. The same error now comes earlier. |
| Dependency edge between crates, concurrency model (Q4, Q6) | No. |
| ADR or SDD contradicted (Q7) | No. The change removes a nonconformance with note 14 item 2. |
| Observable behaviour of one component (Q9) | Yes: on a failed probe nothing is moved or reserved. Hence G1. |

## D-158 and note 14

- The probe writes a scratch file `.durability-probe-<pid>-<n>` in the data directory and removes it. `Store::open` already does this (3.9.1, D-71: "leaves the directory as found"). The name does not start with `chess.db`, so it is not in the D-158 moved set, and it is gone before the candidate list is built.
- D-158 step 0 lists "existing checks, journal locks, candidate list". The probe is one more check before step 1. The order of moves and syncs is unchanged.
- A missing data directory is still created first (`ensure_root`) and stays, empty, after a refusal, as D-71 says.

## Limits

- A successful `create_fresh` now probes twice (here and in `Store::open`).
- The probe errors of note 16 now apply to `create_fresh` before the set-aside: a failure to create or remove the scratch file returns `Unavailable` and moves nothing.
- If the removal fails after a failed sync, the scratch file can stay; `Store::open` removes stale ones of dead processes (existing code).
- Only injected faults were tested (`sync.probe`, errno 45). No unsupported volume was tested.

## Tests and risk

- `tests/create_fresh_interrupt.rs::ct_st_016_d71_a_failed_volume_probe_refuses_before_anything_moves`: 3 database states by 9 fixtures; error, errno and path; every path (folders included) and byte unchanged; no reservation reached. Failed before the change, passes after (see `docs/engineering/step2-store-burndown-2026-12-03-evidence.md`).
- Rollback: revert the two source hunks. No data or format effect.

## Review record

PENDING (system-architect desk review).
