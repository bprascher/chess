# GATE-112: chess-store part D4 (`open_for_resume`, rebase orchestration, `StartupRecovery`)

| Field | Value |
|---|---|
| Gate | **GATE-112** (follows GATE-111, part D3) |
| Tier | **G3.** Q2 yes (new public items, a changed public signature: see CHG-112) makes it G2 on its own. Q8 yes: the change decides **stored file names and states** that are irreversible once released: `journal/damaged/<uuid>.<k>.rebase` for an incomplete `.rebase` (B-R05), the removal of a header-only journal whose game has no row (STATE-ST-01), and the truncation of a torn tail at startup. |
| Approver | **Brian Prascher** (G2 and G3, SWE-001 section 3). A desk review never satisfies G2 or G3 |
| Status | **APPROVED** (Brian Prascher, direct user message 2026-11-29, bead chess-7cq; G3 with G2 public surface; with the package's API, SDD and finding dispositions; named risk acceptances FIND-D4F-R01 second half and FIND-D4F-R02 per chess-658). See "Approval 2026-11-29" below. History: the earlier status was "OPEN. NOT APPROVED" and is superseded |
| Date opened | 2026-11-24 |
| Opened by | Software engineer (task chess-a0r.3.40, Engineer stance, run-to-gate, CR chess-a0r.20, baseline B6) |
| Covers | `crates/chess-store` only, plus the evidence file `docs/engineering/step2-store-D4-evidence.md` and this record. New: `src/journal/recover.rs`, `src/repo/resume.rs`, `src/store/d4.rs`, `tests/resume.rs`, `tests/recovery.rs`, `tests/recovery_kill.rs`, `tests/d4_faults.rs`, `tests/startup_bench.rs`, `tests/journal_race.rs`, `tests/d4_support/mod.rs`. Edited: `src/journal/files.rs`, `src/journal/writer.rs`, `src/journal/mod.rs`, `src/fault.rs`, `src/api.rs`, `src/open.rs`, `src/store.rs`, `src/repo/mod.rs`, `src/repo/apply.rs` (one `allow` removed), `tests/journal.rs`, `tests/journal_faults.rs`, `tests/journal_crash.rs`, `tests/fault_injection.rs`. No SDD, CI or root `Cargo.toml` edit |

## CHG-112 Implement chess-store part D4

- **Goal and driver:** acceptance of chess-a0r.3.40: DD-ST-019, SDD 3.7.3 (`open_for_resume`), 3.9.1, 3.9.2, 3.11.3 steps 2 and 3, crash windows (a) to (f), D-66, D-72, D-83, D-87, D-110, D-152, D-153; B-R03, B-R05, B-R04 status.
- **Components touched:** `crates/chess-store` only. Q1 no. Q3 no. Q4 no (`node ci/check-crate-edges.mjs` OK). No dependency added.
- **Interfaces touched (public surface):**
  - new: `MoveJournal::open_for_resume`, `journal::{Recovered, RecoveryReport, ResumeError, StartupReport, RecoveredGame, RecoveryOutcome, CloseRepair}`, `OpenReport.recovery` (a new field of an existing public struct), the failpoint `journal.close_final.linked`.
  - **changed:** `journal::settle_rebase_files(journal_dir, game)` is now `settle_rebase_files(journal_dir, game, store)`, and `Settled` gained `MovedAsideIncomplete { damaged }` and lost `Copy`.
  - **behavior:** `Store::open` now runs the startup recovery; `JournalWriter::close_final` is crash-idempotent; `MoveJournal::create` no longer removes a file whose lock another holder keeps.
- **SDD conflicts found (not edited):** (1) the SDD signature `open_for_resume -> Result<(JournalWriter, Recovered), JournalError>` cannot carry a database error nor a final game with no writer; built as `Result<(Option<JournalWriter>, Recovered), ResumeError>`. (2) `Recovered.moves` and `.clocks` use `StoredMove` and `ClockPair` (the SDD's `MoveRecord` and `Clocks` do not exist). (3) SDD 3.9.2 and 3.11.3 RR-A-1 (a) both say who writes the `Start` of a journal with no record; built as: the rebase writes it (empty intact run); the no-journal path creates a header-only file and the app appends it.
- **Stored formats touched:** no DDL change, no record-format change. New file names and states: see Tier.
- **Gate answers:** Q1 no. Q2 yes -> G2. Q3 no. Q4 no. Q5 no. Q6 no. Q7 no ADR contradicted. Q8 yes -> G3. **Result: G3.**
- **Options considered:** (1) an incomplete `.rebase` moved aside as `damaged/<uuid>.<k>.rebase` (chosen: bytes kept, kept apart from the `.jnl` names that CT-ST-088 counts) versus `.jnl` naming or deletion (rejected: never delete); (2) B-R04 fixed by a bounded lock grace in `create` (chosen) versus creating under a temporary name and linking (rejected: a new file name in the data directory); (3) startup recovery inside `Store::open` (chosen, as SEQ-ST-01 draws it) versus a separate call (rejected: the SDD diagram).
- **Consumer impact:** `chess-app` (chess-a0r.3.12) calls `open_for_resume`, reads `Recovered.report.damaged` to emit `JournalUnreadable`, appends `Start` when `report.created_empty`, and reads `OpenReport.recovery` for `NeedsRecord` (voided row with no `Voided` record: the app appends it).
- **Migration and rollback plan:** nothing is released. Rollback: delete the new files, revert the additive hunks in the edited files, restore the two-argument `settle_rebase_files`.
- **Spike for the riskiest assumption (G3):** a kill at any of the six rebase points, at each `journal.*` point, and between the link and the removal of `close_final` is repaired by the next start: see the evidence file (kill runs, counts as run).
- **Rollback tested:** no (a revert is the rollback).
- **Independent reviewer:** waived for v1 (FIND-016). The Reviewer pass has **not** happened.
- **Evidence:** docs/engineering/step2-store-D4-evidence.md.

| Item | Status |
|---|---|
| Reviewer pass (part D4) | NOT DONE |
| G3 review step | not requested yet |
| Approved by | nobody |

## Verification 2026-11-24 (Engineer stance, run-to-gate; baseline B6)

- **Status: still OPEN. NOT APPROVED. PENDING Brian Prascher (G3; public surface G2).** No approval has been received from anyone. This section records verification only. The Reviewer pass has **not** happened.
  *Superseded by the "Approval 2026-11-29" section below: GATE-112 is approved (Brian Prascher, bead chess-7cq). Kept as history.*
- **Evidence:** `docs/engineering/step2-store-D4-evidence.md` (all numbers `[RAN]`).
- **Runs:** `cargo test -p chess-store` x5 (487 passed each), with `--features test-support` x5 (575 each), `journal_race` x10 (3 passed each): no failure. `recovery_kill` with `CHESS_STORE_KILL_ROUNDS=50`: 7 passed (about 300 kill rounds per failpoint family). Clippy `-D warnings` with and without `test-support`, `cargo fmt --check`, `node ci/check-crate-edges.mjs`, and `CHESS_CI_OFFLINE=1 ci/check.sh`: all pass ("All gates passed", workspace 1 127 passed, chess-store with `test-support` 593 passed).
- **Mutants:** 62 hand mutants: 57 killed, 5 survived (all argued equivalent or unreachable, FIND-D4V-02 and FIND-D4V-04). 18 tests were added (14 in `tests/d4_verify.rs`, 1 in `tests/d4_verify_faults.rs`, 2 lib unit tests in `journal/recover.rs`, 1 in `tests/journal_race.rs`). **No code of part D4 was changed**: no defect was exposed.
- **B-R03, B-R05, B-R04:** implemented and verified as above (B-R04: 0 spurious `Locked` in 30 000 in-thread and 4 000 cross-process creates). Dispositions are the Engineer's; none is accepted by anyone.
- **Open findings (Engineer's, none Major):** FIND-D4V-01 to FIND-D4V-06. FIND-D4V-03 (a `Voided` after an applied `GameEnd` is closed unapplied) and FIND-D4V-04 (the `GameParked` branch of the scan is unreachable) are questions for the Systems Engineer and the System Architect.
- **Not done:** Reviewer pass; MC/DC; `cargo-mutants`; power-loss tests; Intel Macs.
- Approved by: nobody.

## Fixes 2026-11-25 (Engineer stance; answers `review-chess-store-D4.md`)

- **Status: still OPEN. NOT APPROVED. PENDING Brian Prascher (G3; public surface G2).** No approval, desk review or sign-off has been received for these fixes. The Reviewer's verdict was PASS WITH CONDITIONS with FIND-D4R-01 (Major) open; this section records what was changed for those conditions. It closes nothing by itself: a fresh Reviewer pass over the fixes has **not** happened.
  *Superseded by the "Approval 2026-11-29" section below: GATE-112 is approved (Brian Prascher, bead chess-7cq). Kept as history.*
- **Evidence:** `docs/engineering/step2-store-D4-evidence.md`, section "Fixes 2026-11-25" (per-item table F.1, baseline-fails list F.2, new findings F.3, mutants F.4, runs F.5).
- **Scope of change:** `crates/chess-store` only (`src/journal/{recover,files,rebase,writer}.rs`, `src/store/d4.rs`, `src/repo/apply.rs`, `src/fault.rs`; new `tests/d4_fixes.rs`, `tests/d4_fixes_faults.rs`; `tests/recovery.rs` one expectation changed). No SDD, CI or root `Cargo.toml` edit; no dependency added.
- **Conditions of the review, as handled:**

| Review condition | Handled |
|---|---|
| 1. FIND-D4R-01 closed with a test that fails before the fix without a sleep in the library | **Done.** The window is widened by a test-only failpoint (`journal.resume.no_file_seen`, no-op without `test-support`) and by two real processes; both fail on the old code. The fix is a re-check under the exclusive `.rebase` plus a swap that never moves a journal it does not hold. Same-family windows found on the way: FIND-D4F-01 (fixed) |
| 2. FIND-D4R-08: Brian decides the `open_for_resume` signature and the public surface | **Not touched, as instructed.** Added meanwhile, for the same decision: new variant `RecoveryOutcome::DoneNameCollision` (enum already `#[non_exhaustive]`); `settle_rebase_files` and `swap_in_rebased` keep their public signatures (the new forms are `pub(crate)`) |
| 3. FIND-D4R-02, -03, -05, -06 fixed or deferred; -07 recorded | **Fixed** (all four); -07 fixed (10 s total budget `ESTIMATE`), so the NFR-1 risk is bounded rather than only recorded |
| 4. FIND-D4R-09/-10: tests for W01/W03, R04/R05, F01, D23, D36 | **Done**; 46 of 48 new hand mutants killed, the 2 survivors argued (M10 equivalent, M29 state not reachable) |

- **Needs Brian (decisions, not mine):** D4R-08 (signature and public surface, now with `DoneNameCollision`); FIND-D4R-11 semantics; D-72 across processes (left alone); the rule for a different file at `done/` (keep both, report `DoneNameCollision`, resume proceeds) and the `journal_seq` witness for `.rebase` completeness (FIND-D4F-03) are architect-level wording changes to SDD 3.11.3 and are **not** made here.
- **Rollback:** a revert of the uncommitted diff (no stored format changed: file names and journal bytes are as before).
- Approved by: nobody.

## Record update 2026-11-27: re-check FAIL, protocol review (G0 record keeping, systems engineer; baseline B6)

- **Status: OPEN. NOT APPROVED. PENDING Brian Prascher (G3; public surface G2).** No approval has been received. The systems engineer approved nothing.
  *Superseded by the "Approval 2026-11-29" section below: GATE-112 is approved (Brian Prascher, bead chess-7cq). Kept as history.*
- **Limited fresh re-check of the 2026-11-25 fixes:** `docs/engineering/review-chess-store-D4-fixes.md`, Reviewer stance, verdict **FAIL for GATE-112 as to the fixes**. Two Majors of the same family as FIND-D4R-01: **FIND-D4F-R01** (a resumer whose `.rebase` was settled away can lock a file in `damaged/` and be handed a writer on it while `<uuid>.jnl` is another file; reproduced with a seam, and the first half of the interleaving occurs naturally about 2 times in 1 000 two-process rounds) and **FIND-D4F-R02** (the claim does not freshen the row read before it, so a stalled resumer can hand out a writer on a finished game; seam, low likelihood). Minor: FIND-D4F-R03 to R07. The review says what is sound: the fix of D4R-01 for the window first reported, D4R-02, -03, -04 (states tried), -06, and the D4R-12 header check. The review notes that Brian may accept R01 and R02 as risks by name; he has not.
- **Brian's decision of 2026-11-27** (relayed; bead chess-a0r.3.63; CR-38): the program manager's request is accepted. (1) The System Architect reviews the resume protocol as a whole (one claim protocol, one lock order). (2) Then the engineer's second fix round. (3) Then a third fresh limited re-check. Windows are not patched one at a time. **The protocol review is in progress** `[UNV: no architect report is in the evidence the systems engineer read]`.
- **Still open for Brian:** FIND-D4R-08 (the `open_for_resume` signature and public surface, now with `DoneNameCollision`); FIND-D4R-11 semantics; D-72 across processes; the `done/` collision rule and the `journal_seq` witness (FIND-D4F-03), which are architect-level SDD wording changes.
- **Fixes 2026-11-25 section:** stays as history; its statement that a fresh Reviewer pass "has not happened" is superseded by the re-check above (result FAIL).
- Approved by: nobody.

## PM review package for Option 3+ (2026-11-29)

**GATE-112 is open.** *(Superseded by the "Approval 2026-11-29" section below.)* This package records Brian Prascher’s November 28 direction in `chess-658` and his comment on `chess-a0r.3.66`. The review covers the G3 D4 behavior and the G2 public contract, with Brian as approver. Store part C (`chess-a0r.3.8`) and chess-app part A (`chess-a0r.3.12`) depend on D4 (`chess-a0r.3.40`).

**PM recommendation: approve with conditions.** Confirm the D4R-08 contract and the remaining dispositions below. Record the G3 gate decision and align the store and app SDDs with the approved behavior before consumer implementation. The PM verified the authorized fix, tests and independent reviews. Brian’s November 28 risk acceptances are already on record.

### Named risk acceptances

| Finding | Brian’s recorded disposition and consequence |
|---|---|
| **FIND-D4F-R01, second half** | Accepted by name. Another resumer can settle the creator’s in-progress `.rebase` into `damaged/`. The creator can then receive a writer on that inode. An acknowledged move may survive only in the damaged file if the process dies before the database applies it. The first half of this interleaving occurred about twice in 1,000 unseamed two-process rounds. Review demonstrated the second half with a seam and its natural frequency is unknown. |
| **FIND-D4F-R02** | Accepted by name. A resumer stalled for the length of another process’s game can apply a stale plan after the game completes. The reproduced case took `journal_seq` from 6 to 5 and left journals under both the live and `done/` names, with history preserved in `done/` and repeated `DoneNameCollision` on startup. Review demonstrated this with a seam and its natural frequency is unknown. |

The one-claim redesign in the architect’s proposal is deferred. Revisit it when part C adds backup or restore file movers, or when a long-lived multiprocess launcher comes into scope. [D4 limited review](../review-chess-store-D4-fixes.md), [resume protocol proposal](../d4-resume-protocol.md).

### Option 3+ verification

R03 treats a `.rebase` source that disappears during settle as absent, preserves other I/O errors and syncs directory changes after successful links. The architect’s G1 desk review passed. The reviewer independently ran both unlinked-source tests and confirmed that the descriptor check covers a file already unlinked at the check. A later unlink still falls under the retained protocol. The R03 regression test failed separately when the old error propagation was restored at read and at unlink. [File repair](../../../crates/chess-store/src/journal/files.rs), [recovery](../../../crates/chess-store/src/journal/recover.rs).

| Gap | Evidence |
|---|---|
| N03 | The presence of a `done/` name without a live journal does not create a collision. The test failed with the live-name check removed. |
| N10 | The synthesized `Start` preserves ordered seats and the expected matchup across all four human/computer seat combinations. Swapping the arguments to the symmetric `matchup_code` is equivalent. A substantive wrong-matchup mutation failed. |
| N12 | The test pins the 10 s database wait budget. The earlier tests pin its propagation. This budget does not bound other startup work. |
| N13 | The injected noncollision create error propagates without a retry. A mutation that retries it failed. |
| N27, N28 | Fault injection proves a directory sync is attempted after stale-rebase removal and after complete-rebase installation. Removing either sync failed its own test. |
| N41, N42 | With the background timer frozen, queued moves flush before the resume row read and before plan application. Removing either flush failed its own test. |

The engineer’s feature-enabled focused run passed 184 library tests, 19 `d4_fixes_faults` tests and 14 `d4_verify` tests. The PM checked the individual mutation logs, including that the new competing-journal regression fails with the detached-descriptor guard removed. The fresh software review passed for the five-file diff `22a5e8d59155` (SHA-256 prefix). The reviewer independently reran the same 217 focused tests and found no new Major within the R03 and coverage changes. [Recovery tests](../../../crates/chess-store/src/journal/recover.rs), [store tests](../../../crates/chess-store/src/store/d4.rs), [filesystem fault tests](../../../crates/chess-store/tests/d4_fixes_faults.rs), [rebase tests](../../../crates/chess-store/tests/d4_verify.rs).

The engineer also ran 2,000 unseamed two-process rounds with the reviewed R03 source in a scratch copy. The run reported zero `NotFound` and zero other errors, exactly one writer in every round, and zero damaged files in that fixture. The PM checked that the scratch copy used byte-identical R03 source. This run measured R03 in a two-resumer fixture. The earlier three-process scenarios and other protocol findings remain outside that measurement.

The PM reran `CHESS_CI_OFFLINE=1 CARGO_NET_OFFLINE=true ci/check.sh` to exit 0. The workspace reported 1,193 passed and 4 ignored across 90 test binaries and 6 doctest invocations. Chess-store with `test-support` reported 679 passed across 39 test binaries and one doctest invocation. Both stages reported zero failures. The D4 acceptance cases passed, including UT-ST-091, CT-ST-003/009/080/084/088/089 and BM-ST-02. The required Stockfish tests ran. Formatting, locked build, strict Clippy, crate edges, ECO checksums and cached `cargo deny` checks passed. The npm audit was skipped in offline mode. The approved rerun allowed the existing chess-engine process inspection test to invoke macOS `ps`, which the default sandbox had blocked.

### D4R-08 and adjacent decisions

| Item | Proposed disposition for Brian |
|---|---|
| `MoveJournal::open_for_resume` | Keep `Result<(Option<JournalWriter>, Recovered), ResumeError>`. The optional writer represents a final or voided game with no writable journal. The split `ResumeError::{Journal, Store}` preserves typed database errors. Amend store SDD §3.7.1, §3.7.3, §3.9.1, §3.9.2 and §3.10.1 for the approved contract, startup reporting and `Start` ownership. Align app IFR-APP-03 and DD-APP-09, including that the store applies the whole journal before returning, before part A consumes the API. |
| `Recovered`, startup and helper API | Confirm `StoredMove`, `ClockPair`, `RecoveryReport` fields, `OpenReport.recovery` and the startup outcome types. Retain the built public `settle_rebase_files(journal_dir, game, store)` with `Settled::MovedAsideIncomplete` and without `Copy`. The third argument lets the helper validate the file’s store identity. The November 25 change retained this D4 signature and added a crate-private helper for the row witness. Keep recovery paths local to store diagnostics. If the helpers should instead become internal, direct a G2 change before consumer work. |
| `DoneNameCollision` and completeness | Keep both files when `done/` already holds a different file, report `DoneNameCollision` at startup, and allow resume from the live journal. Keep the `journal_seq` floor for v1 and defer a stronger completeness rule with FIND-D4F-R06. The floor protects against a cut file but can move a complete Clock-heavy rebase aside when the row is ahead and rebuild from the database. Amend store SDD §3.5.1 and §3.11.3. |
| FIND-D4R-11 and D-72 | Confirm the current behavior for old journals containing `GameEnd` followed by `Voided` when the row has already been settled. The reviewer found it consistent with D-149 and confirmed that `Voided` still wins for an in-progress row. Retain D-72 ordering within each startup scan for v1 and review global ordering when concurrent startup becomes a supported workflow. The reviewer observed 300 two-process rounds with no rating or history divergence. Amend store SDD §3.11.4 to state the approved scope of that guarantee. |

Recommend deferring FIND-D4F-R04 (false damage record), R05 (transient `Locked` with no current owner), and R06 (complete rebase moved aside) to the next protocol review. Revisit R04 during part C mover design and R05 with the app’s retry behavior, and retain R06’s damaged file for inspection. Those dispositions require Brian’s agreement and are separate from the two named Major risk acceptances. [Store SDD](../../design/SDD-chess-store.md), [app SDD](../../design/SDD-chess-app.md), [D4 initial review](../review-chess-store-D4.md), [D4 limited review](../review-chess-store-D4-fixes.md).

### Detect-only estimate

**6–10 engineering hours including review.** Allow 1–1.5 hours to specify the warning and scan limits, 2–3.5 hours to implement and report, 2–3 hours to test and measure, and 1–2 hours for fresh review. The smallest viable scope scans same-game, same-store damaged rebase files after the writer has released them, folds the intact run, and compares move content by ply with a consistent database read. A discrepancy is an inspection finding. Prior versions and takebacks can also explain discrepancies, and readable bytes alone cannot establish that a caller received an acknowledgment. The estimate excludes replay and awaits a separate build decision. The reporting interface and its effect on startup time are the largest uncertainties. [Journal scan](../../../crates/chess-store/src/journal/reader.rs), [journal fold](../../../crates/chess-store/src/journal/reconcile.rs), [startup report](../../../crates/chess-store/src/journal/recover.rs).

### Process and release dependencies

B6 is recorded in the program and D4 tracker metadata, the approved CR-A3 scope (`chess-a0r.20`), and the committed B6 snapshot. The local Dolt branch inventory ends at B4, so the PM used the committed snapshot to verify the D4 allocation. A Dolt-pointer diff remains unavailable. Authoring, fresh software review, architect desk review and PM verification were separate. `bd dep cycles` found no dependency cycles. [B6 snapshot](../../../.pm/baseline-b6.jsonl), [allocation](../store-completion-allocation.md), [review authority](../SWE-001-engagement-profile.md).

The GATE-109 failpoint condition `chess-a0r.3.60` remains due before the first release. GATE-111 follow-up `chess-a0r.3.64` has implementation evidence and still awaits review of its two new public items. [GATE-111 follow-up](GATE-111-chess-store-D3.md).

## Approval 2026-11-29 (G0 record keeping, systems engineer; baseline B7)

- **Status: APPROVED.** Brian Prascher approved GATE-112 by direct user message on 2026-11-29 (bead chess-7cq, closed with reason: "approved with the package's API, SDD, and finding dispositions"; bead comment: "Accept the package dispositions, including the built open_for_resume contract and required SDD alignment"). Class: G3 for the D4 behavior, G2 for the public surface. The systems engineer records this and approved nothing.
- **What was approved:** the package in the section "PM review package for Option 3+ (2026-11-29)" as written: the built `MoveJournal::open_for_resume` contract (D4R-08: `Result<(Option<JournalWriter>, Recovered), ResumeError>`, split `ResumeError::{Journal, Store}`); the `Recovered`, startup and helper API, including the retained public `settle_rebase_files(journal_dir, game, store)` and `RecoveryOutcome::DoneNameCollision`; keep-both on a different file at `done/` with the `journal_seq` floor for v1; the FIND-D4R-11 and D-72 dispositions; the store and app SDD alignment.
- **Findings accepted by name:**
  - **D4R-08** (signature and public surface): the built signature is accepted.
  - **`DoneNameCollision`**: keep both files, report at startup, resume from the live journal.
  - **FIND-D4F-R01 second half** and **FIND-D4F-R02**: named risk acceptances, Brian's ruling of 2026-11-28 (chess-658, chess-a0r.3.66), now recorded at this gate as that ruling required. The one-claim redesign is not pursued now (revisit when part C file movers or a long-lived multi-process launcher come into scope).
  - **FIND-D4V-03** (a `Voided` after an applied `GameEnd`) and **FIND-D4V-04** (unreachable `GameParked` scan branch): accepted as dispositioned in the package.
  - The R03 fix and the eight test gaps were authorised on 2026-11-28 and are built (below).
- **Not accepted by name, still deferred:** FIND-D4F-R04, R05, R06 are recommended for deferral in the package and fall under "the package's dispositions"; the detect-only safety net (6 to 10 hours, "Detect-only estimate" above) was estimated only and **no work order was authorised**.
- **SDD alignment (CR chess-a0r.3.67, baseline B7):** store SDD sections 3.5.1, 3.7.1, 3.7.3, 3.9.1, 3.9.2, 3.10.1, 3.11.3, 3.11.4 and app SDD IFR-APP-03, DD-APP-09 aligned to this contract; authoring and independent architecture review (chess-a0r.3.67.1, .3.67.2) are recorded in the tracker as PASS `[UNV: not read by the systems engineer]`. B7 baseline recorded 2026-11-29 (`.pm/baseline-b7-approval.md`, `.pm/baseline-b7.jsonl`).
- **Closure evidence (D4, chess-a0r.3.40, closed 2026-11-29):** engineer-reported and PM-recorded in the tracker: UT-ST-091, CT-ST-003/009/080/084/088/089 and BM-ST-02 passing; offline CI 1,193 workspace and 679 feature-enabled store tests, zero failures; fresh limited software review and architect G1 desk review passed. `[UNV]` by the systems engineer: not re-run. A later PM gate re-run (2026-11-30) failed at rustfmt because part C partial edits are unformatted; see RELEASE_NOTES.md.
- **Decision Log:** CR-39 (Option 3+), CR-40 (this approval), CR-41 (B7 and SDD alignment) in `docs/requirements.md`.
- Approved by: **Brian Prascher**, 2026-11-29.
