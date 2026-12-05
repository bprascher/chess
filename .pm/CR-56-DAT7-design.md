# CR-56 design delta: DAT-7 ruling A (resume the moves that can be replayed)

Task `chess-a0r.3.137.1`, baseline B18. Author: system-architect, Architect stance, 2026-12-03. Version 0.3, DRAFT. v0.2 corrected `.pm/REVIEW-2026-12-03-CR53-CR56-REV01.md` section 2; v0.3 corrects `.pm/REVIEW-2026-12-04-CR56v2-ENGINESTART.md` section 1 (approve with conditions).
Design only. No code or baselined document was edited, nothing was built or run, nothing is approved.
Brian Prascher chose on 2026-12-03 to have the design corrected and brought back (`chess-a0r.3.137.1` comment). That is not a G2 pass. DAT-7 ruling A is unchanged. The database retry proposal (`.pm/DB-write-retry-health-proposal-2026-12-03.md`) is unapproved; Brian has since given direction on parts of it (section 5.7). This note does not rely on it being built.
Skills: architecture-governance; other parts `Not skill-guided`. No Mermaid.
Tags: `[OBS]` read in source or documents, `[INF]` inferred, `[UNV]` not verified, `ESTIMATE` opinion.

## 1. Result in brief

- **`chess-store` must change.** An App-only change cannot meet the requirement.
- Recommended: the App gives the Store a pure "replay check". The Store calls it before it applies, truncates or finalizes anything from a journal. A rejected record is handled with the existing rebase (D-83): the original file moves to `journal/damaged/` unchanged and the game continues on a new journal holding only the accepted records.
- **New in v0.2:** (a) every Store opener and restore service must say which check it uses; there is no silent default; (b) the "N moves recovered" message is saved in the database until the user dismisses it, for rejected records and for ordinary file damage (`chess-a0r.3.144`).
- **New in v0.3:** a finished game's journal is closed, and its result shown, only once the database has saved the result (C56v2-01). The unchecked test opt-out is removed.
- **Gate: G2** (two crates, public Store interface, new persisted data, amends D-83 and a test). No new journal record kind, schema change, archive format change, file name, public command or exit code, so not G3 in my reading; the new saved key is the one point a reader could class otherwise (section 10). Tier R2 (v0.1 score 9, data raised to 2: 10). The v0.2 re-check approved with conditions and upheld option A and G2; the v0.3 changes have not been checked.

### 1.1 Findings: where each is addressed (all left open)

| Finding | Bead | Addressed in |
|---|---|---|
| C56-01 (Major), recovered count can be lost | `.137.4` | 5.5, T-17 to T-21 |
| `chess-a0r.3.144`, same loss for physical damage | `.144` | Confirmed (section 3, C9); 5.5, T-18 |
| C56-02 (Major), check fails open | `.137.5` | 5.1, T-16 |
| C56-03, cut inside synthesized records | `.137.6` | 5.2, T-9 |
| C56-04, `done/` journals in restore | `.137.6` | 5.3, T-22 |
| C56-05, later `Voided` dropped by restore | `.137.6` | 5.3, T-23, question Q3 |
| C56-06, re-apply after unpark | `.137.6` | 5.6 |
| C56v2-01 (Major), journal closed while the result is only queued | `.137.8` | 5.2, 5.4(3), T-24, T-25 |
| C56v2-02, notice write outside the startup budget | `.137.9` | 5.5, T-26 |
| C56v2-03, finished game whose ending journal holds a rejected record | `.137.9` | 5.2, 5.4(2), T-27 |
| C56v2-04, Q3 too narrow | `.137.9` | 5.3, Q3, approval 4, T-23 |
| C56v2-05, acknowledge by count; dismissed notice returning | `.137.9` | 5.5, T-21 |
| C56v2-06, test feature for the opt-out | `.137.9` | 5.1 (opt-out removed), T-16 |

## 2. Requirement

DAT-7 amendment, CR-54, U1 ruling A (`docs/requirements.md`, DAT-7), relayed "3. A" (`chess-a0r.3.120`): a structurally intact journal with a record that game replay rejects "cannot be read in full". The intact run, "held by the journal or by the store", ends before the first rejected record. The original journal is kept byte for byte. Verification V54-05 (not run): store behind and store holding all records; exactly the prefix moves and their last clocks; user told the count; original bytes unchanged and retrievable; no rejected or later record in the game or its stored moves; second resume gives the same result; rejection before any readable game gives the void offer.

## 3. What the code does today

| # | Fact | Evidence |
|---|---|---|
| C1 | `resume_game` calls `open_for_resume`, replays, and on any replay error returns `ResumeAppError::Replay`. Nothing is recovered. A codec error on any record also fails the whole resume | `[OBS]` `chess-app/src/resume.rs` |
| C2 | `open_for_resume` and the startup scan inside `Store::open` apply the **whole** CRC-valid journal to the rows before the App sees a record. The Store does not replay moves | `[OBS]` `chess-store/src/journal/recover.rs`, `store.rs` (`recovery::startup`), `repo/apply.rs` |
| C3 | So a rejected record and the records after it reach the rows: moves are upserted, a later `Takeback` can delete accepted moves, and a later `GameEnd` **finalizes the game and settles ratings** | `[OBS]` `repo/apply.rs` (`apply_one`, `apply_game_end`); effect on such a journal `[INF]` |
| C4 | A torn tail is truncated in place before the App sees the records | `[OBS]` `recover.rs`, "intact journal, in-progress row" |
| C5 | The public Store API cannot lower the rows to a prefix: `apply_reconcile` and `rebase` are crate-private, and `apply_records` never lowers `journal_seq` | `[OBS]` `store/d4.rs`, `repo/apply.rs` |
| C6 | `Game::replay` stops at the first rejected item and reports `applied`, the number accepted | `[OBS]` `chess-domain/src/game.rs` |
| C7 | Restore also applies journal records, including terminal ones, without replay | `[OBS]` `chess-store/src/restore.rs` (`plan_journal`, `apply`) |
| C8 | `SessionRegistry::resume` drops `recovered.report`, so no recovered count reaches the caller, for physical damage either. `ResumePlan::Terminal` and `Final` return only an error | `[OBS]` `chess-app/src/session.rs` |
| C9 | The startup scan rebases a physically damaged journal and reports it only in `OpenReport.recovery`, held in memory. A search of `chess-app/src` found no reader. The next resume sees a clean journal. This confirms F-137-2 against DAT-7 "tell the user how many moves were recovered" | `[OBS]` `recover.rs` (`startup`, `recover_one`); effect `[INF]`, not run |
| C10 | `resume_game` has no success path for a journal that already ends the game while a writer is returned: replay is finished, so it falls into `ResumeAppError::Replay(NotStarted)` | `[OBS]` `resume.rs`, `recover.rs`; effect `[INF]`, not run |

The CR-54 trace note "a store correction may be needed `[UNV]`" is settled by C2 to C5: it is needed.

## 4. Options

| Option | What | Meets V54-05 | Cost and risk |
|---|---|---|---|
| **A (recommended)** | Replay check passed into the Store; applied before any projection | Yes, including a `GameEnd` after the rejected record | Store and App change; one new option on two Store builders |
| B | App only | **No** (C2, C5) | Not possible |
| C | New public "cut this game to n records" call, used by the App after replay fails | Only the two listed cases. A later `GameEnd` has already finalized the game at startup (C3) and cannot be undone; a torn tail is already cut (C4) | Smaller, but leaves a case that breaks "ends before the first rejected record" |
| D | Move the codec into the Store so it replays itself | Yes | Contradicts D-41 (codec in the App); larger move |

Confidence in A: Medium. The structure follows from the source read; none of it has been compiled.

## 5. Design (option A)

### 5.1 Interface

In `chess-store`, public:

```rust
/// Index of the first record game replay rejects, or None if all are accepted.
pub type ReplayCheck = fn(&[JournalRecord]) -> Option<usize>;

StoreOptions::new(data_dir, check)      // was new(data_dir)
RestoreService::new(data_dir, check)    // was new(data_dir)
```

- The check is a required constructor argument, so an opener that forgets it does not compile. There is no default, no builder that adds it later and **no opt-out**.
- Store tests pass a stub (accept all, or reject a marker) from their shared test support. No Cargo feature is needed for this (C56v2-06: several integration tests have no `test-support` gate).
- Limit: the type forces a check, not a correct one. A function that always returns `None` still compiles. T-16 covers the App's own function.
- A function pointer keeps the check pure and adds no `dyn` and no dependency edge (`chess-store` still does not depend on `chess-app`; §3.2 unchanged).
- Cost: every existing constructor call changes (App, Store tests, `recover.rs` unit tests). This is a breaking change to a public Store interface, covered by the G2.
- Other additions: `DamageKind::ReplayRejected { seq }`, `RecoveryOutcome::ReplayRejected { recovered_moves }` (enum already `non_exhaustive`), `RestoreReport.replay_rejected: Vec<GameId>`, `Recovered.end` (5.2), and the notice calls in 5.5. Names are proposals.

In `chess-app`, new pure function `journal_codec::replay_check`:

1. Empty slice: `None`.
2. Convert records with `record_to_replay_item` in order; stop at the first conversion error, index `c`.
3. Run `Game::replay` on the converted items. If it reports an error, return `Some(applied)`. A bad or missing `Start` gives `Some(0)`.
4. Else, if there was a conversion error, return `Some(c)`; else `None`.

SAN-only and `DrawDropped.by` mismatches stay warnings (D-72, SF-22), not rejections.

### 5.2 Store: recovery of one game

Run the check **immediately after the scan and before the torn-tail truncation, the D-66 test, any apply and any close**. With a rejected index `k`:

| Row | Caller | Action |
|---|---|---|
| in progress | startup scan | Touch nothing: no truncate, apply, rebase or finalize. Outcome `ReplayRejected{recovered_moves}` |
| in progress | resume, `k = 0` | Return `JournalError::Unreadable`. File and rows untouched. Applies even if the rows hold moves, because they come from rejected history; no `Start` is synthesized from the row |
| in progress | resume, `k > 0` | Rebase (below) |
| final or voided, journal does not end in a terminal record | either | `move_aside_damaged` (as RR-A-1 (b)); rows unchanged. This stops a later repair from appending to the original |
| final or voided, ends in a terminal record, and the check rejects a record | resume | The game is not unfinished, so the DAT-7 clause does not apply. Return **no writer** and the stored rows, with `ReplayRejected` in the report and `end = Saved`. Nothing is rewritten and no notice is saved |
| same | startup scan | As today: the journal is closed to `done/`, bytes unchanged (restore checks `done/`, 5.3) |

Leaving the journal alone at startup is deliberate: DAT-7 acts "at resume", and a startup rebase would leave nothing to tell the user at resume.

**Rebase for rejection.** Reuse `rebase()` with:

- `view.records = records[..k]`; `intact_end` = byte offset where record `k` starts (add a small offset helper in `reader.rs`); `torn = false`; `damaged = ReplayRejected{seq}`.
- Plan: **the journal prefix wins exactly.** Build it with `reconcile` as for an undamaged journal (`scan_damaged = false`, `db_seq = 0`), so stored moves beyond the prefix are deleted and differing or missing prefix moves are rewritten. Do not use the damaged-journal rule "store longer keeps the store": that would bring rejected moves back. Mark the plan damaged for the report; `source = Journal`.
- Clocks: those of the last `Move` or `Clock` in the prefix; if there is none, the base clock of the `Start` record (null when untimed). Never keep stored clocks, which may come from a rejected record.
- The existing three steps then run: write `.rebase`; one transaction for rows and `journal_seq`; move the old file to `journal/damaged/<uuid>.<k>.jnl` and install the new one. A prefix that **contains** a terminal record, last or not, is passed to `apply_records` after the swap so that the game is finalized from the prefix (today only a terminal last record does this `[OBS recover.rs rebase]`).

**Whether the ending is saved (C56v2-01).** Applying a journal that ends the game may only queue it while the database is busy `[OBS recover.rs]`. `open_for_resume` therefore reports the outcome instead of dropping it:

| `Recovered.end` | Meaning |
|---|---|
| `Open` | The records do not end the game |
| `Saved` | The game's row is final: it already was, or `apply_records` returned `Applied` for a batch holding the terminal record (intact path and rebase) |
| `Waiting` | The records end the game but the apply returned `Queued` |

With `Waiting` the journal stays under `journal/`. If the process ends first, the startup scan applies it again; the scan already closes only after `Applied` `[OBS recover.rs recover_one]`.

**Physical damage with the store ahead (D-66).** Here the rebase may add `Move` records built from stored rows. The intact journal records have already passed the check (a rejection among them takes the path above), so a rejection can only be in the added part. Build the candidate file in memory and run the check on its records. If it rejects at index `k'`:

| Item | Rule |
|---|---|
| Records kept | `candidate[..k']`. Let `m` be the number of moves in force in them |
| Stored rows | Rows with ply above `m` are **deleted**, with their evaluations. The "longer store is kept" rule does not apply past the cut. Rows up to `m` follow the existing damaged plan (the journal wins from the first difference) |
| Clocks | Those of the last `Move` or `Clock` in `candidate[..k']`, else the `Start` base, else null. Never the stored clocks by default |
| File | Build again from the rows up to `m` only and these clocks, then check again. A second rejection is a defect: return `Unreadable` and change nothing |
| `k' = 0` (a `Start` made from the row is rejected, no intact record) | `Unreadable`; nothing changes |

This applies to both callers, since the startup scan already rebases physical damage. Rows past the cut are not in the original journal, so `damaged/` does not preserve them; only a backup would hold them.

**Original bytes.** The old file is only moved, never rewritten, and the check precedes truncation, so a torn tail is kept too. `journal/damaged/` files are never deleted (store SDD file table) `[OBS]`.

**Crash during the rebase.** Before step 3 the original is still live; the next resume rejects at the same record and builds the same plan. Later windows are the existing D-83 ones. `[INF]`, to be tested (T-8).

### 5.3 Store: restore

Restore checks **both** live journals (`journal/<uuid>.jnl`) and closed ones (`journal/done/<uuid>.jnl`). The existing skip stays first: a game already final in the backup with the same `journal_seq` is not read further `[OBS restore.rs plan_journal]`. With a rejected index `k` in any other journal:

| Case | Action |
|---|---|
| Game already final in the backup | Apply nothing; leave the file; list in `replay_rejected` |
| `k > 0` | Apply only `records[..k]`. A terminal record at or after `k` is never applied; one inside the prefix finalizes as usual |
| `k = 0`, backup holds the game | Apply nothing |
| `k = 0`, backup lacks the game | As today's journal without a usable `Start` (`unrestored/`) |
| File is under `done/` and the game is still in progress after restore | After the swap, move it to `journal/<uuid>.jnl` without replacing, bytes unchanged. The next resume then rejects it by 5.2, removes extra rows the backup held, keeps the original in `damaged/` and saves the notice. Leaving it in `done/` would give a resume built from unchecked backup rows and later a `done/` name collision at close `[INF]` |
| Live file | Left unmoved and unchanged; the next resume rebases it |

Every rejected game is listed in `replay_rejected`. A taken player slot is handled as today (`unrestored/`). If the `done/` move fails or the process stops between the swap and the move, restore still succeeds; the file stays in `done/`, the game resumes from the restored rows, and running the restore again repairs it. T-22 covers the failed move.

**A later ending (C56-05, C56v2-04).** Restore applies **no** terminal record at or after the rejected one: not a normal game end, not an abort and not a `Voided` (for example from a player reset). This follows ruling A ("includes nothing after it"). Where the backup is older than that ending, a game that was finished returns **unfinished**, without its result or rating change, or a voided game returns without the void. The user can play on, resign or abort it, or reset again; the original result is not rebuilt. Keeping any such ending would change ruling A (question Q3).

### 5.4 App

1. Add `replay_check` and one helper that builds `StoreOptions` and `RestoreService` with it. All App openers use it.
2. `resume_game`: **before replaying**, if the Store reports a finished row with a rejected record (5.2), return the already-finished result from the stored game; do not replay. Otherwise a replay error after a checked open is a defect; keep `ResumeAppError::Replay` as that defence. Map `ResumeError::Journal(Unreadable)` to `JournalUnreadable{game_id, recovered_moves: 0}`.
3. `resume_game`, when the replayed game is already finished (fixes C10, also needed for a prefix containing a terminal record):

| `Recovered.end` | App action |
|---|---|
| `Saved` | Close the journal (`close_final`) if a writer was returned; return the finished game |
| `Waiting` | **Do not close and do not show the result.** Drop the writer (the file stays in `journal/`) and return a retryable "result not yet saved" error, with any pending notice. A later resume or the next start finishes the job |
| `Open` | Defect: return an error and close nothing |

4. The notice (5.5).
5. D-65, D-58, D-78 and D-80 run unchanged on the prefix. In the D-65 path the existing code closes only after `finalize_game` succeeds `[OBS session.rs finalize_terminal_replay]`; if it fails, a later resume reaches case 3.

### 5.5 The recovered-move message must survive (C56-01, `.144`)

Memory alone cannot meet DAT-7: after the rebase the journal is clean, so a later failure, a kill, or a startup scan leaves nothing to report from. The `damaged/` file cannot give the count in all cases, because moves added from stored rows are not in it, and it cannot say whether the user has seen the message.

**Design: save a pending notice.**

| Point | Rule |
|---|---|
| Where | The existing `APP_SETTING` table `[OBS 0001_init.sql]`: key `recovery_notice:<game_uuid>`, value = recovered move count and a new random id for this write. No schema change |
| Who writes | The Store's recovery, for **every** rebase of an unfinished game: rejected record, physical damage, store ahead, journal missing; from resume or startup scan |
| When | Committed in its own transaction **before** rebase step 1. If it fails, nothing else is done. In the startup scan it waits only for what is left of the scan's total budget (`wait_left`, as every other database step there); a spent budget means no rebase in this start and the game is reported failed (busy) (C56v2-02). A resume uses the normal wait. (The connection uses `synchronous=FULL` `[OBS open.rs]`) |
| Why before | A rebase of a game with no journal file can be killed after the new file is written; the next start may install that file and see no damage `[INF from files.rs]`. Writing first covers this and every later window |
| Count | Moves in force in the run being installed, after takebacks. A repeated rebase overwrites it |
| Not written | Torn tail only; `k = 0` / `Unreadable` (the error repeats by itself); a final or voided game moved to `damaged/` (not an unfinished game); startup deferral of a rejected journal (the resume finds it again) |
| Read | New Store calls `recovery_notices()` and `clear_recovery_notice(game, id)`; clear only when the stored id equals the id of the notice shown, so a second recovery with the same count is not cleared unseen (C56v2-05) |
| App | `SessionRegistry::resume` returns the outcome **and** the notice, read after the attempt whatever the result: active session, already live, ended during resume (D-65), already final, or a later error. `Core` also lists all pending notices at open, which covers startup rebases and games that finished before the user saw the message. A failed read of the notice leaves it pending and does not fail the resume |
| Dismissal | The front-end calls an acknowledge operation after showing the message. Until then it is shown again (question Q2). The protocol shape and front-end wording are not designed here and are not built |
| Export | The App leaves `recovery_notice:` keys out of the archive's `settings.json`, so the archive format is unchanged. ALG-APP-10 currently exports `APP_SETTING` `[OBS SDD-chess-app]` |

Limits, stated:

- If a rebase fails after the notice is saved, the pending list can show it before the game is recovered; the next attempt overwrites it.
- A backup contains the notices pending when it was made, so restoring it can bring back a message already dismissed.
- Restoring a backup older than a pending notice loses it. A rejected live journal is found again at the next resume and gets a new notice; a game already rebased does not.
- "Start fresh" starts with no notices.

Rejected alternatives: **memory only, loss accepted** (cheapest, but a kill or the ordinary startup scan loses a message DAT-7 requires); **derive from `damaged/` files** (no new data, but wrong count where rows supplied moves, and no way to stop repeating); **new marker file or journal record** (new stored format, G3).

The database retry proposal is not assumed: apart from the startup budget above, these writes use today's connection wait. If a retry policy is approved later, it applies to them as to other resume writes.

### 5.6 Re-apply after unpark (C56-06)

`unpark_game`'s documentation tells the caller to pass the whole journal to `apply_records`, which the check does not cover `[OBS store/d3.rs]`. No caller of `unpark_game` was found in `chess-app/src` `[OBS search]`, so **this path is not built**. Rule for when it is: after `unpark_game` the App must not read a journal and call `apply_records` itself; it goes through `open_for_resume` (checked). The doc comment and store SDD text change to say so, and the work that first calls `unpark_game` carries a test that a journal with a rejected record is not applied beyond the prefix.

### 5.7 Effect of Brian's database direction (`chess-a0r.3.154` comments)

Direction only: no design of it has been reviewed or passed. Its numbers (waits, retry counts) are not adopted here.

| Direction | Effect on this design |
|---|---|
| An ordinary move never waits for the database | No change to the design. The database may lag the journal more often at resume, which the "store behind" cases already cover (T-1, V54-05). The journal stays the authority. That work must keep each game's records in order, and must recheck `resume.rs`, which today waits on apply for the suspend and resume records |
| A game-ending move waits for the database before the result is shown | Agrees with the C56v2-01 correction. I read the same rule as covering the resume of an ended journal: no result until `Saved`. Until the retry stage is built, `Waiting` is a plain retryable error that the user repeats; that stage can wrap it without changing the Store interface here `[INF]` |
| Delivery in stages | This design does not depend on any stage and can be built before or after. **One duty on later stages:** the proposal's reconnect step rebuilds the backlog from whole journals (its section 4.5). That is the unchecked re-apply of 5.6, so it must run the replay check or go through `open_for_resume` |

## 6. UT-APP-30 and D-79

- **D-79 is unchanged.** It defines the replay interface and that a `fen_after` difference is always a replay error. That is how the rejected record is found.
- **UT-APP-30 must be restated.** Today: an illegal `uci` or `fen_after` mismatch "stops replay with `JournalUnreadable`". Proposed: "An illegal `uci`, any `fen_after` mismatch, a record that cannot be converted, or any other `ReplayError` rejects that record. The record and all after it are excluded; resume returns the game from the earlier records and reports `JournalUnreadable{game_id, recovered_moves}` with the reply. The error alone is returned only when no readable game precedes it. SAN-only and `DrawDropped.by` mismatches are logged and replay continues."

## 7. Controlled text needed (not applied)

| Document | Change |
|---|---|
| architecture | New decision (number assigned when applied): required replay check, startup deferral, saved recovery notice, close only after the ending is saved; dated notes on D-83 (second cause for a rebase; notice) and D-129 (what `damaged/` holds); §7.4 `APP_SETTING` writer (Store recovery for `recovery_notice:` keys); §5.5 `JournalUnreadable` (count may arrive as a pending notice); §5.7 `MoveJournal`, restore and Store rows |
| store SDD | Constructors with the required check; `Recovered.end`; cases in 3.11.3 and restore steps including `done/` and dropped endings; synthesized cut; notice calls; `unpark_game` repair text; new report values; tests |
| app SDD | `JournalCodec` gains `replay_check`; DD-APP-09 resume row (outcome plus notice, finished journal, result not yet saved); notice list and acknowledge; ALG-APP-10 key exclusion; UT-APP-30 as above; permanent test IDs |
| CR-54 trace | `chess-a0r.3.137.3` records V54-05 |

## 8. Implementation steps and estimate

| # | Step | Needs `chess-app` to compile | `ESTIMATE` (min) |
|---|---|---|---|
| 1 | `reader.rs`: record start offset helper | No | 15 |
| 2 | `ReplayCheck`, constructors, existing call sites, test stub, new values, `Recovered.end` | No; App call sites change too | 55 |
| 3 | `recover.rs`: check placement, cases, rejection plan and clocks, synthesized cut, prefix with terminal | No | 75 |
| 4 | Notice: write before rebase, list, clear | No | 35 |
| 5 | `restore.rs`: prefix-only apply, `done/` check and move | No | 60 |
| 6 | Store tests T-1 to T-11, T-18, T-22, T-23, T-26 with a stub check (for example "reject the first `Move` whose `uci` equals a marker") | No | 165 |
| 7 | App: `replay_check`, helper, resume mapping, finished journal, notice | Yes to build or test (`chess-a0r.3.12.11`) | 60 |
| 8 | App tests T-12 to T-17, T-19 to T-21, T-24, T-25, T-27 and V54-05 | Yes | 135 |

Total about 610 min: store about 415, App about 195. Opinion only. v0.2 said about 530, v0.1 about 240 and the plan's figure is 180, so the PM needs to re-plan `chess-a0r.3.137.2`. It depends on `chess-a0r.3.12.11` as a whole; the Store steps could start earlier if split, but step 2 must then update App call sites in the same merge or follow `.12.11`.

## 9. Test cases

IDs are local to this note. "Manifest" means a path and byte comparison.

| ID | Level | Case | Pass when |
|---|---|---|---|
| T-1 | Store | Prefix, rejected record, later valid record; store behind | Rows equal the prefix exactly; clocks are the prefix's; `damaged/` file is byte-equal to the original; new journal holds only the prefix (plus closing `Clock`) |
| T-2 | Store | Same, all records already applied | As T-1; rows and evaluations beyond the prefix are gone |
| T-3 | Store | After the rejected record: a `Takeback` below the prefix, then moves, all applied | Prefix moves are restored with their own values |
| T-4 | Store | After the rejected record: `GameEnd` | Startup does not finalize; no rating or statistic row changes; resume yields an unfinished game |
| T-5 | Store | Startup only, rejected in-progress journal with a torn tail | Journal and rows unchanged by manifest and row dump; outcome `ReplayRejected` |
| T-6 | Store | `k = 0`, rows empty and rows full | `Unreadable`; nothing changed. After `void_unreadable_game` and a reopen, the original bytes are in `damaged/` |
| T-7 | Store | Prefix with no `Move` or `Clock`, timed and untimed; stored clocks differ | Clocks are the `Start` base, or null |
| T-8 | Store | Injected error and kill at each rebase failpoint, then resume | Same rows and journal as T-2; original bytes kept |
| T-9 | Store | Physical damage with store ahead, where a synthesized move is rejected; later stored rows and evaluations exist; stored clocks differ. Also a rejected row-made `Start` | Run ends before it; **no stored move row or evaluation after the cut remains**; clocks are the cut's; new journal passes the check; original in `damaged/`; notice equals the cut's move count. Rejected `Start`: `Unreadable`, nothing changed |
| T-10 | Store | Resume twice; also reopen between | Second result equals the first; no second `damaged/` file |
| T-11 | Store | Restore with a rejected live journal followed by `GameEnd` | Not finalized; file unchanged; listed in `replay_rejected`; later resume gives T-1 results |
| T-12 | App unit (UT-APP-30) | `replay_check` for illegal `uci`, `fen_after` mismatch, wrong ply, second `Start`, c-c `DrawOffer`, unconvertible record, bad `Start`, SAN-only and `DrawDropped.by` mismatch, empty | Index as in 5.1; warnings do not reject |
| T-13 | App | V54-05 first clause, store behind and store full | Game is exactly the prefix with its clocks; notice has the count; original unchanged; no later record in game or rows; second resume gives the same game and, until acknowledged, the same message |
| T-14 | App | V54-05 second clause | `JournalUnreadable{recovered_moves: 0}`; void succeeds with no rating change and frees the slot. The visible void offer is front-end work and stays unverified |
| T-15 | App | Rejected record where the prefix position is terminal | D-65: ended and finalized once from the prefix |
| T-16 | App | Every App opener and restore | Each is built through the helper with `replay_check`; opening a journal with a rejected record through each path does not apply it |
| T-17 | App | Rejected record, prefix ends in a terminal position (D-65), and prefix containing `GameEnd` | Finalized once from the prefix; the resume outcome carries the notice; the notice list still has it |
| T-18 | Store | Physical damage, rebased by the startup scan; close; reopen. Also the no-journal-file rebase killed after the new file is written | Notice with the correct count is still listed; a torn tail alone leaves none |
| T-19 | App | After the rebase: failed suspend or resume write, refused apply, and kill; then resume again | Same game; notice with the same count |
| T-20 | App | Injected failure or kill at each rebase failpoint, including between the notice commit and step 1, and a failed notice write | After a successful resume the notice is present; a failed notice write leaves journal and rows unchanged |
| T-21 | App | Acknowledge; resume again and reopen. A second recovery with the same count, then acknowledge with the first id. Export with a pending notice | Game same, no message after acknowledgement; the old id does not clear; archive has no notice key |
| T-22 | Store | Restore with a rejected `done/` journal: backup behind, backup holding rows past the prefix, backup lacking the game, backup final, failed move | As in 5.3; file bytes unchanged; later resume gives the T-1 result and no `done/` collision |
| T-23 | Store | Restore with a rejected record followed by `GameEnd`, `Abort` or `Voided`, backup older than that ending | Ending not applied; game unfinished; no rating or statistic change; listed in `replay_rejected` |
| T-24 | App | Ended journal, database busy so the apply is only queued (intact path, and rebase of a prefix containing the ending, using fault injection); resume; end the process before the retry; release; reopen | Resume shows no result and returns the retryable error; journal still in `journal/`, nothing in `done/`; after reopen the game is final once, rating changed once, journal in `done/` |
| T-25 | App | As T-24, but release the database while the process lives, then resume again | Finished game returned once the row is final; no double finalize |
| T-26 | Store | Startup rebase needing a notice, database write lock held; several such games | Scan stays within its total budget; no rebase without a saved notice; files unchanged |
| T-27 | App | Finished row whose journal ends in a terminal record but holds a rejected one; resume | Stored finished result returned; no replay error; no row, rating or byte change |

## 10. Questions and decisions for Brian

Questions (each is a further choice; ruling A itself is not reopened):

| # | Question | Recommendation | If you choose otherwise |
|---|---|---|---|
| Q1 | Should the "N moves were recovered" message be saved in the database, so a crash or the start-up repair cannot lose it? | Yes | No: simpler (about 2 hours less, `ESTIMATE`), but you accept that you may sometimes not be told |
| Q2 | Should the message keep appearing until you dismiss it? | Yes | Show once: a crash just after it is sent could mean you never see it |
| Q3 | If a game's history has a bad record and you restore an older backup, everything after the bad record is ignored, including how the game ended. A game you finished (with its rating change) or voided could come back unfinished. Is that acceptable? | Yes; it should be rare | Keep such endings: this changes your ruling A ("nothing after the bad record") and needs more design |

Approvals (all G2; none given):

| # | Item | Recommendation |
|---|---|---|
| 1 | The Store takes a replay check from the App, and every opener must supply one; there is no way to switch it off | Approve |
| 2 | At start-up, an unfinished game whose history has a bad record is left untouched until you resume it. Until then, lists and exports may still show moves that resuming will drop | Approve |
| 3 | A finished game whose history file is bad and does not end properly: set the file aside, change nothing in the database | Approve |
| 4 | Restoring a backup applies only the good part of a bad history, checks closed histories too, moves a bad closed one back so the game can be resumed, ignores any ending after the bad record (Q3), and reports the game | Approve |
| 5 | The saved message in Q1 adds a new kind of entry to an existing database table. I class this G2, not G3 (no change to table layout, history file format or export format). If you class it G3, you are still the approver | Approve with Q1 |
| 6 | Apply the document changes in section 7, including the UT-APP-30 restatement | Approve after v0.3 is checked |

Your database direction (a game-ending move waits until saved) is applied to resuming an ended game as well (5.7). Say if you meant otherwise.

For the Systems Engineer: confirm that "a second resume gives the same result" allows the same message until it is dismissed, and none afterwards (the game itself is the same either way).

## 11. Findings, risks, not covered

| Item | Severity | Statement |
|---|---|---|
| F-137-1 | Major | C3: today a record after a rejected one can finalize a game and change ratings at startup. Fixed by this design `[OBS` code paths`; INF` outcome`]` |
| F-137-2 (`chess-a0r.3.144`) | Major | Confirmed from source (C9) `[OBS; effect INF]`. Design in 5.5. Left open |
| F-137-3 (`chess-a0r.3.137.7`) | Major (candidate) | C10: resuming a journal that already ends the game appears to fail with a replay error `[OBS` code`; INF` outcome`]`. Confirmed by reading in the v0.2 re-check, not run. Design in 5.4(3); needs a failing test first |
| R-1 | Risk | A defect in replay or the codec would now cut a good game. Original journal bytes are kept, but no built command puts them back; stored rows deleted past a cut are only in backups |
| R-2 | Risk | ASM-SCOPE-1: no store from an older build is considered. A game already finalized from rejected history is not repaired |

Not analyzed or verified: nothing compiled or run; the fault injection T-24 needs; whether the closing `Clock` replays after every accepted last record (source shows no state gate for `Clock` `[OBS game.rs]`; T-1 and T-7 must show it); apply behaviour for a prefix holding a terminal record that is not last; import and variation paths; concurrent recovery commands; rating invariant on restore of a prefix; power loss and other volumes; protocol shape and front-end wording for the notice. No independent review of v0.3.
