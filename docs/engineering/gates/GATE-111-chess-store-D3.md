# GATE-111: chess-store part D3 (apply path: `apply_records`, reconcile-plan applier, apply backlog, `sync_backlog`)

> **Current status update (2026-11-30):** Brian approved GATE-111 with conditions on 2026-11-27; the decision is recorded in Beads issue `chess-a0r.3.63`. The earlier “OPEN, NOT APPROVED” statements below describe the record before that decision and are historical. Condition closeout is still pending: implementation/test evidence is tracked by `chess-a0r.3.64`, and an independent review is now tracked by child `chess-a0r.3.64.1`. This status update does not close those conditions, accept the deliverable, or approve release. FIND-D3C-01 remains an open informational decision item unless Brian has separately dispositioned it.

| Field | Value |
|---|---|
| Gate | **GATE-111** (follows GATE-110, part D5) |
| Tier | **G3.** Q2 yes (new public items of `chess-store`: `Store::apply_records`, `Store::sync_backlog`, `Store::backlog_status`, `ApplyOutcome`, `BacklogStatus`) makes it G2 on its own. Q8 yes: the change writes **stored shapes and values** that are irreversible once released: `MOVE.ply = journal ply + 1` (D-92), the `GAME` row that a `Start` record creates (`started_at` = `wall_ms`, frozen `rated`/`self_play`/`custom_start`), the `GAME.termination` text that a `GameEnd` reason maps to, the void fields written from a `Voided` record, and `GAME.journal_seq` rules (monotone for a batch, exact for a plan). Per GATE-103 and the D2 precedent (GATE-109) the highest tier any question gives applies |
| Approver | **Brian Prascher** (G2 and G3 per SWE-001 section 3). A desk review of the System Architect never satisfies G2 or G3 |
| Status | **APPROVED WITH CONDITIONS (Brian Prascher, G3 with G2 public items, 2026-11-27, relayed; CR-38, bead chess-a0r.3.63; conditions in bead chess-a0r.3.64).** Text from here to the end of this row and the sections before "Approval 2026-11-27" are history. Earlier: **OPEN. NOT APPROVED.** No approval has been received from anyone. The author is the Engineer stance and does not approve its own gate. GATE-108 was **approved with conditions by Brian Prascher on 2026-11-25** (CR-35); GATE-109 and GATE-110 are not approved. Header text is history as of 2026-11-23; see "Record update 2026-11-25" |
| Date opened | 2026-11-23 |
| Opened by | Software engineer (task chess-a0r.3.39, Engineer stance, run-to-gate, CR chess-a0r.20, baseline B6) |
| Covers | `crates/chess-store` only, plus two documents. New: `src/repo/apply.rs`, `src/backlog.rs`, `src/store/d3.rs`, `tests/apply.rs`, `tests/apply_backlog.rs`. Additive or behavior-preserving edits: `src/thread.rs` (command loop, backlog, tests), `src/store.rs` (spawn wiring, one private option field, one test-support builder), `src/api.rs` (two types appended), `src/lib.rs` (module and exports), `src/repo/mod.rs` (one line), `src/repo/finalize.rs` (the bodies of `finalize_game` and `abort_game` moved into `finalize_in_tx` and `abort_in_tx`; the wrappers keep the transaction, the failpoint and the commit; D2 tests unchanged and green). Not edited: `error.rs`, `fault.rs` (the two failpoints were already registered), `lifecycle.rs`, every SDD, root `Cargo.toml`, `deny.toml`, `ci/` |

## CHG-111 Implement chess-store part D3

- **Goal and driver:** acceptance of chess-a0r.3.39: SDD 3.7.2 (`apply_records`, `sync_backlog`), 3.11.1 (DB effect per record kind), 3.11.3 (the plan and the ply base, D-92), 3.11.4 (`Voided` from a record, D-87), 3.12 (apply backlog).
- **Components touched:** `crates/chess-store` only. Q1 no. Q3 no. Q4 no (`node ci/check-crate-edges.mjs`, see evidence). No dependency added.
- **Interfaces touched (public surface of `chess-store`, no consumer yet):** new `Store::apply_records(GameId, Vec<JournalRecord>) -> Result<ApplyOutcome, StoreError>`, `Store::sync_backlog(Duration) -> Result<(), StoreError>`, `Store::backlog_status() -> Result<BacklogStatus, StoreError>`; new `ApplyOutcome { Applied, Queued }`, `BacklogStatus`; test-support only: `StoreOptions::with_monotonic_clock`, `MonotonicClock`. `StoreOptions` gains a **private** field (a struct literal outside the crate would no longer compile; `StoreOptions::new` is the constructor and no code in the workspace builds it by literal `[OBS grep]`). `backlog_status` is not in the SDD method list; it is how a caller reads the `StoreBacklog` condition (FIND-D3-12).
- **Stored formats touched:** no DDL change, no journal format change. Values written: see Tier.
- **Gate answers:** Q1 no. Q2 yes -> G2. Q3 no. Q4 no. Q5 no. Q6 no for the model (the single store thread still owns the connection; the backlog and its timer live on it, as SDD DD-ST-002 says). Q7 no ADR contradicted; SDD silences and conflicts are FIND-D3-xx in the evidence file. Q8 yes -> G3. **Result: G3.**
- **Options considered:** (1) the backlog scheduler as a pure type with an injected clock (`backlog.rs`) driven by the store thread, versus a timer task on tokio (a second execution context; rejected: SDD 3.12 and DD-ST-002 put the timer on the store thread); (2) queueing a batch whose first attempt hit a busy database versus returning `Busy` to the caller (chosen: queue; the journal already holds the record, and play must not wait, SEQ-ST-02); (3) an error that no retry cures: drop the batch, or park the game (chosen: return the error on the first attempt and queue nothing; on a retry park the game so order is kept and nothing is lost, FIND-D3-02); (4) `journal_seq` after a batch: set to the last record's `seq`, or never lower it (chosen: never lower; the plan applier sets it exactly because the rebase lowers it on purpose, FIND-D3-07).
- **Consumer impact:** `chess-app` (part A, task chess-a0r.3.12, blocked on this) calls `apply_records` after each journal append, reads `backlog_status` to emit `StoreBacklog`, passes a whole journal (or at least a `GameEnd` with its `Voided`) in one call for D-87, and treats `Err` as "this record cannot be applied" (FIND-D3-01). `chess-store` part D4 (`.3.40`) calls the plan applier (`repo::apply::apply_reconcile_plan`, crate-private, carries `#[allow(dead_code)]` until D4 uses it).
- **Migration and rollback plan:** nothing is released and no store exists outside tests. Rollback: delete the five new files and the evidence file, revert the additive hunks in the files named in "Covers" (the `finalize.rs` change is a move of two function bodies; reverting restores the single-function form), delete this record.
- **Spike for the riskiest assumption (G3):** the riskiest assumption is that a batch (rows, clocks, `journal_seq`, and the D2 finalize, abort or void) commits atomically and that a crash on either side of the commit is repaired by applying again. `[RAN]` by the fault tests (a fault just before the commit changes no row of any table; a fault just after it leaves the batch committed and the retry changes nothing; a SIGKILLed child at each point reopens and the same batch ends in the same state both times). Power-loss behavior is not tested (`[UNV]`).
- **Rollback tested:** no (nothing at runtime to roll back; a revert is the rollback).
- **Independent reviewer:** waived for v1 by Brian (FIND-016, SWE-001 section 3). The Reviewer pass has **not** happened.
- **Evidence:** docs/engineering/step2-store-D3-evidence.md.
- **Reviewer findings and dispositions:** none yet. The Engineer's own findings are FIND-D3-01 to FIND-D3-nn in the evidence file, all OPEN. FIND-D3-01 (a `GameEnd` or `Abort` record with `ended_at <= 0` cannot be applied) needs a ruling of Brian on whether the journal format must refuse it (FIND-F2-04); it is not decided.

| Item | Status |
|---|---|
| Reviewer pass (part D3) | **Done (superseded 2026-11-25; was "NOT DONE").** See "Record update 2026-11-25" |
| G3 review step | not requested yet |
| Approved by | nobody |

## Rulings 2026-11-24

- **Status: still OPEN, NOT APPROVED. PENDING Brian Prascher (G3).** No approval has been received (decision bead chess-a0r.3.56 records rulings, not a gate approval).
- **Built (details `step2-store-D3-evidence.md`, section "Rulings 2026-11-24"):** (1) `ended_at` rule, G3; (2) uncurable-batch policy, G3 (park on the first permanent error, `GameParked`, bounds 256 per game and 4 096 in all as **ESTIMATE**, `unpark_game` drops the held queue, `parked_games`, `sync_backlog` returns `GameParked`, transient SQLite codes `NOMEM`, `INTERRUPT`, `PROTOCOL`, `SCHEMA` classified transient via `Busy`); (3) `Start.matchup` `hh|hc|cc`, `BacklogStatus` `#[non_exhaustive]`, new public items `parked_games`, `unpark_game`, `ParkedGame`, `ParkCause`, `StoreError::{GameParked, BacklogFull}`, `MAX_BATCHES_PER_GAME`, `MAX_PENDING_BATCHES` (G2, public surface for Brian), D3-09 flush before live terminal commands, timer, waiter and sync fixes (FIND-D3R-03, -04, -08, -11).
- **Gate answers added:** Q2 yes (public surface, G2), Q8 yes (stored format, G3). No new component, edge or dependency.
- **Rollback:** revert the hunks named in the evidence file; tested: no.
- **Open for Brian / SDD owner:** `unpark_game` returns `Option<usize>`, the bounds are estimates, and `sync_backlog` now says `GameParked` where SDD 3.11.9 and the dated note (1) of 2026-11-23 say `Busy`; `StoreError` gained two variants (`non_exhaustive`).
- **Reviewer pass of the 2026-11-24 changes:** NOT DONE. Approved by: nobody.

## Record update 2026-11-25 (G0 record keeping, systems engineer; baseline B6)

- **Status: still OPEN, NOT APPROVED. PENDING Brian Prascher (G3; public surface G2).** Brian's rulings of 2026-11-24 are recorded as **CR-32** (G3), **CR-33** (G2) and **CR-34** (smaller items); they are rulings, not a gate approval. GATE-111 is presented last of the four. **GATE-108 condition 1** puts the approval of the `ended_at` and `matchup` rules under this gate, so it is the gate that approves them.
- **Reviewer reports (replace the stale "NOT DONE" and "none yet" lines above):** `docs/engineering/review-chess-store-D3.md` (earlier snapshot, before the rulings: PASS WITH CONDITIONS with two open Majors, FIND-D3-01 and FIND-D3-02; both are ruled and built); `docs/engineering/review-chess-store-D3-rulings.md` (code after the rulings: **PASS WITH CONDITIONS, no Major**; open: FIND-D3RL-01 and -02 documented-but-unenforced contracts, -03 sync timeout overshoot, -04 global transient mapping without retry cap, -05 four surviving non-equivalent mutants; the reviewer ran the suite and mutants himself; conditions in its section 8). The architect's `desk-review-G1-step2-D3.md` was before the rulings (three conditions DR-01 to DR-03).
- **Decisions that touch this gate (architecture Addendum N, section 11.4.22):** **D-144** `ended_at` rule (G3), **D-145** uncurable-batch policy (G3 stored-value rule, results G2), **D-146** `Start.matchup` text (G3), **D-147** `journal_seq` rule (relay: G0 text; architect: stored-value rule G3), **D-148** new public surface (G2), **D-149** `void_game_repair_pair` deleted (G1), **D-150** statistics and list rules (G1), **D-151** `$TMPDIR` dependency accepted (G2), **D-152** D3-04 takeback deletes `move_eval`, D3-09 queue flush, D3-10 whole journal in one batch, **D-153** D4 acceptance lines for B-R03 and B-R05.
- **Open for Brian, not ruled by value `[UNV]`:** `unpark_game` returns `Option<usize>`; the queue bounds (256 per game, 4 096 in all) are estimates; the transient-code list; `sync_backlog` returns `GameParked` where SDD 3.11.9 and its dated note say `Busy`; `StoreError` gained two variants.
- The Reviewer verdicts are the agents' own and are not approvals. G2 and G3 decisions stay with Brian Prascher; the systems engineer approved nothing in this edit.

## D2 files edited by GATE-111 (GATE-109 condition 1; G0 record keeping, systems engineer, 2026-11-25)

Brian approved GATE-109 with conditions on 2026-11-25 (CR-36). Condition 1: GATE-111 re-lists its edits to D2 files and the D2 tests stay green. The list, read from the code and the records (`[OBS]` unless marked):

| D2 file | GATE-111 edit | Source |
|---|---|---|
| `crates/chess-store/src/repo/finalize.rs` | The bodies of `finalize_game` and `abort_game` moved into `finalize_in_tx` and `abort_in_tx` (both `pub(crate)`); the wrappers keep the transaction, the failpoint and the commit | CHG-111 "Covers"; functions present in the file |
| `crates/chess-store/src/repo/lifecycle.rs` | `void_game` refuses `ended_at <= 0` (D-144); `void_game_repair_pair` removed (D-149, G1) | rulings 2026-11-24 above; `lifecycle.rs` line 83 check |
| `crates/chess-store/src/repo/game.rs` | `set_analysis_used` guard: refuses a game that is not `in_progress` unless the flag is already set (F2-05, accepted under GATE-109 condition 2) | GATE-109 record "Rulings 2026-11-24"; code read |
| `crates/chess-store/src/store.rs` and `src/thread.rs` | The queue drain before live terminal commands (D3-09, D-152): `Store::write_after_flush` and `Command::RunFlushed` on the store thread flush the queued batches of the game before a live finalize, abort, void or reset runs | `store.rs` and `thread.rs` read. Note: the drain is in `thread.rs` and `store.rs`, not in `store/d3.rs`. The GATE-109 record names a `store.rs` hunk |

- **D2 tests stay green:** the D2 suite (`tests/lifecycle.rs`, `tests/lifecycle_faults.rs` and the shared tests) is green: 130 test binaries pass in the PM full gate of 2026-11-25 (check-12). This is a PM figure `[UNV by the systems engineer: not re-run here]`. The condition continues to hold for every later edit to these files.
- **Status unchanged:** GATE-111 is still **OPEN, NOT APPROVED. PENDING Brian Prascher (G3; public surface G2).** The header line "GATE-109 and GATE-110 are not approved" is history as of 2026-11-23; GATE-109 is approved with conditions (CR-36), GATE-110 is not approved. Listing the edits closes the list part of GATE-109 condition 1; the condition closes when this gate is decided.

## D5 files edited by GATE-111 (GATE-110 condition 3; G0 record keeping, systems engineer, 2026-11-26)

Brian approved GATE-110 with conditions on 2026-11-26 (CR-37, bead chess-a0r.3.61). Condition 3: GATE-111's edits to D5 files are listed here. Read from the evidence files, the Reviewer report and the code (`[OBS]` unless marked):

| D5 file | Change | Gate it is recorded under | Source |
|---|---|---|---|
| `crates/chess-store/src/repo/stats.rs` | `AND g.status <> 'imported'` in the statistics SQL (F2-01, D-150, G1); `ORDER BY started_at, id` (FIND-D5R-03, D-140) | Recorded in the GATE-110 record ("Rulings 2026-11-24") and `step2-store-D5-evidence.md`; **not in GATE-111's "Covers" list** | `step2-store-D5-evidence.md` lines 157 and 166; `review-chess-store-D3-rulings.md` lines 17 and 78 |
| `crates/chess-store/src/repo/game.rs` (`list_games`, `games_for_history`) | `ORDER BY` with a NULL `started_at` last and `id` tie-break (F2-02, F2-03, D-150, G1) | As above | same sources |
| `src/api_analysis.rs`, `src/store/d5.rs`, `src/repo/analysis.rs`, `src/repo/jobs.rs` | no GATE-111 edit found | n/a | `[UNV]` git history cannot separate the gates: every part-D file is in one commit (4f662c3), so this is the absence of any mention in the D3 evidence and review `[OBS grep of step2-store-D3-evidence.md]`, not proof |

- **Table written by D3 into a D5-owned table, not a D5 file edit:** `src/repo/apply.rs` (a D3 file) deletes the `move_eval` rows of plies a takeback or a plan removes (FIND-D3-04, D-152; line 364). `move_eval` is the table the D5 evaluation commands write.
- **Attribution note:** the GATE-110 record's "Record update 2026-11-25" says "GATE-111 edits D5 files (`stats.rs`, `game.rs`)". The evidence shows those two edits were made in the 2026-11-24 rulings pass and are recorded under D5; GATE-111's own CHG-111 scope names none of them. The statement is kept as "the D5 files touched by the same rulings batch as GATE-111", `[INF]`.
- **Status unchanged:** GATE-111 is still **OPEN, NOT APPROVED. PENDING Brian Prascher (G3; public surface G2).** The header line "GATE-109 and GATE-110 are not approved" is history: GATE-109 and GATE-110 are approved with conditions (CR-36, CR-37). The systems engineer approved nothing in this edit.

## Approval 2026-11-27 (G0 record keeping, systems engineer; baseline B6)

- **Status: APPROVED WITH CONDITIONS by Brian Prascher (G3, public items G2), 2026-11-27**, in a genuine user message relayed by the coordinator ("Brian, relayed"; decision bead chess-a0r.3.63; Decision Log CR-38). Brian committed, merged to `main` and pushed. Earlier "OPEN. NOT APPROVED" lines are history. The systems engineer approved nothing; this edit records Brian's decision. The Reviewer verdicts remain the agents' own.
- **Part of the approval:** the G2 public names (`ParkCause`, `ParkedGame`, `GameParked`, `BacklogFull`, `unpark_game`, `parked_games`, `backlog_status`, `ApplyOutcome`, `BacklogStatus`), the bounds (256 per game, 4 096 in all; ESTIMATES) and the transient SQLite list are accepted as built. The `ended_at` rule (D-144) and the `Start.matchup` rule (D-146) are approved under this gate (the scope that GATE-108 condition 1 assigned here).
- **Rulings:** D3RL-01 REFUSE (after `unpark_game` a later-only batch is refused with a typed error, not applied over a hole; the dropped-queue accounting stays). D3RL-04 (a retry cap for transient SQLite errors, typed error, with a test).
- **Conditions and state** (open ones tracked in bead chess-a0r.3.64, owner software engineer; acceptance: tests fail on the old behaviour, mutants R17, R29, R37 and R48 die, unpark-then-later-batch refused, retry cap with a typed error and a test):

| # | Condition | State |
|---|---|---|
| 1 | G2 names, bounds and transient SQLite list accepted as built | **CLOSED** (accepted 2026-11-27) |
| 2 | `ended_at` (D-144) and `matchup` (D-146) rules are part of this approval | **CLOSED** |
| 3 | Test gap R17: a second `Start` naming another game is accepted unchecked | **OPEN** (chess-a0r.3.64) |
| 4 | Test gap R29: `flush_game` success does not reset the retry delay | **OPEN** (chess-a0r.3.64) |
| 5 | Test gaps R37 and R48: waiter forced-pass interval | **OPEN** (chess-a0r.3.64) |
| 6 | D3RL-01 REFUSE built (typed error; dropped-queue accounting kept) | **OPEN** (chess-a0r.3.64) |
| 7 | D3RL-04 retry cap for transient SQLite errors built | **OPEN** (chess-a0r.3.64) |

- **Not built:** conditions 3 to 7 are decided, not built. `[UNV]` nothing in code was checked by the systems engineer.
- **Related conditions of other gates:** GATE-109 condition 1 (D2 edits re-listed here, D2 tests stay green): the list is in the "D2 files edited by GATE-111" section; the D2 suite status is a PM figure `[UNV]`. GATE-110 condition 3 (D5 edits listed): done in the "D5 files edited by GATE-111" section. GATE-110 is fully closed as of today.


## GATE-111 conditions 2026-11-27 (software engineer, Engineer stance)

- **Status: unchanged. OPEN as recorded above; this section approves nothing.** Brian Prascher approved GATE-111 with conditions on 2026-11-27 (decision bead chess-a0r.3.63, condition bead chess-a0r.3.64). Whether these conditions are met is for Brian and the program manager to judge; the Reviewer pass of this work has not happened.
- **Conditions and what was built (details and mutants: `step2-store-D3-evidence.md`, section "GATE-111 conditions 2026-11-27"):**
  1. D3RL-01 REFUSE: after `unpark_game`, a batch that leaves a hole above the stored `journal_seq` is refused with the new `StoreError::JournalGap`; whole journals and continuing batches are accepted; the requirement ends with the first batch that commits.
  2. D3RL-04: retry cap of 50 timer retries (ESTIMATE) parks the game with the new `ParkCause::TransientCap`; the next pass starts after the game that failed, so later games are not starved.
  3. FIND-D3RL-05: tests for R17, R29, R37, R48; all four mutants die. FIND-D3RL-03 (sync overshoot) fixed as well.
- **Gate answers:** Q2 yes (two new variants of `non_exhaustive` public enums; changed contract of `unpark_game` and `apply_records`): G2, within the tier already recorded (G3). Q1 no, Q3 no, Q4 no (`ci/check-crate-edges.mjs`), Q5 no, Q6 no (the single store thread still owns everything), Q7 no, Q8 no new stored value. No dependency added.
- **Files:** `crates/chess-store/src/{backlog,thread,error,api,store,repo/apply}.rs`, `src/store/d3.rs`, `tests/apply.rs`, `tests/apply_backlog.rs`. `src/store.rs`: one closure (the applier takes `Continuity`). No D4 file touched. Not committed.
- **Rollback:** revert the hunks of those files; tested: no.
- **Needs Brian:** the two new public items (G2); the cap value and the 3.8 minute figure (ESTIMATE); FIND-D3C-01 (a `Start` on an existing row with another identity stays a no-op unless he decides otherwise).
