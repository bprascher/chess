# Database behaviour: proposed requirements and verification

**ID:** DB-SE-REQ-01 (local) · **Version:** 0.2 DRAFT · **Date:** 2026-12-04 · **Owner:** systems-engineer · **Stance:** Engineer (v0.2 not independently reviewed)
**Beads:** `chess-a0r.3.154`; related `.146`, `.137.10`, `.155` to `.160`.
**Inputs:** v0.1 (kept unchanged as `DB-behaviour-requirements-draft-2026-12-04-v0.1.md`), review `REVIEW-2026-12-04-DB-requirements.md` (the "review", findings DBR-01 to -12), proposal `DB-write-retry-health-proposal-2026-12-03.md`, `CR-56-DAT7-design.md` v0.3, `REVIEW-2026-12-04-CR56v2-ENGINESTART.md`, bead comments.
**Status:** Draft. Nothing is approved, registered or baselined. No baselined document or code was edited. Nothing was built, run or measured.
**IDs:** `DAT-9` to `DAT-49` are **proposed**. `PV-`, `CF-`, `SRC-`, `DBQ-`, `UQ-` and `A-` IDs are local. None is renumbered or reused. No CR or `GATE-` number is allocated.

## 0. Result

- All review findings are carried into this version (section 9). Section 3 records every answer you have given.
- Your answers conflict with approved text (section 6) and in places with each other (section 5).
- Held CR-56 item 2 has proposed new wording (section 7). It is not passed.
- Five questions remain (section 8). None blocks stage 1.

## 1. Changes from v0.1

Added: your five review answers and follow-up; the work left out of stage 1; CR-56; new stage order (startup check moved forward, reconnect split out); safe defaults; DAT-24 to DAT-49. Reworded or split: DAT-11 to -13, -17, -18, -20, -23.

## 2. Terms

- **Move log:** the per-game move journal (architecture 7.6). **Waiting history:** logged data not yet in the database.
- **Ordinary move:** a move that does not end the game. **Game-ending action:** anything that gives a result or abort, including computer moves. Reset and void are ordinary actions.
- **Saved:** committed to the database. **Waiting to save:** logged, not yet saved, being retried.
- **Untracked:** held in memory only; not recorded, saved or rated.
- **Lost game:** a game the database cannot hold although the database itself works (DAT-36).
- **Damaged folder:** `journal/damaged/`.

## 3. What you decided (source record)

All of this is **direction only**. It approves no requirement, design or code. For "A"/"B" replies, the meaning is the recorder's bead summary; for SRC-DB-10 to -15 the options are in review section 5.1. I did not see the wording shown to you (**TBC-DB-1**; coordinator; before any requirement approval).

| ID | Your words (verbatim) | Recorded meaning |
|---|---|---|
| SRC-DB-0 | "I would like the architect to think a little bit more about this timing issue. If the database is busy during any attempt to write, the writer should silently retry some configurable number of times (say 10) before letting the user know the database is unresponsive. Upon informing the user, the system should investigate the health of the database and inform the user what the state of the database is. If the database is busy but otherwise healthy, the writer should inform the user the database is busy and wait some amount of time and try again. If the database remains busy, the system should wait and try two more times and if after waiting and trying three times, the database is still busy, the system shoudl inform the user and wait for the user to manually invoke the system to try writing to the database again. If the database is found to be unresponsive, the system should try to reconnect to it or restart it and try writing again (following the response process above). If the database cannot be reconnected or restarted for any reason, the system should inform the user and gracefully exit the application." | Request for analysis. Last sentence replaced by SRC-DB-7 |
| SRC-DB-1 | "A" | An ordinary move never waits for the database; fix this first |
| SRC-DB-2 | "B" | A game-ending move waits for the database before the result shows; the final move is confirmed; result and ratings appear together once saved; retry rules apply |
| SRC-DB-3 | "A" | Deliver in stages (proposal option B) |
| SRC-DB-4 | "A" | First try plus 10 silent retries (0.25 s lock wait, pauses 0.2 to 1 s, about 11 s); message and health check (up to 2 s); if busy but healthy, three rounds of "wait 10 s, try once" (about 44 s); then manual retry. Adjustable; tune after measuring. CR-53 analysis-mark rule unchanged for now |
| SRC-DB-5 | "A" | First message: not responding yet, being checked. "Unresponsive" only after the check |
| SRC-DB-6 | "A" | Saving of played moves keeps retrying by itself while other actions wait for manual retry. A game-ending result shows only once saved |
| SRC-DB-7 | "B. Additionally, if the database is unresponsive all the way until the application is closed, then, upon the next time the app is opened, it should check the move log for any uncommitted data for the database and first reconcile that before allowing the user to start or continue any games." | B = if reconnect fails, stay open with a warning and keep playing from the move log |
| SRC-DB-8 | "A. In the case of disk full or read-only, the application should inform the user that moves, stats, etc. are no longer being tracked because of the disk state, but allow any games to continue." | Play continues untracked |
| SRC-DB-9 | "A" | A game ending while the disk is full or read-only shows its result marked "not saved"; ratings unchanged unless the disk is fixed while the app is open, then the app tries to save it |
| SRC-DB-10 (review Q1) | "Question 1/5: A" | Bad record in a game's history: at next start save the good part before play, keep the original file untouched, tell the user, including result and rating change if the good part ends the game. Basis to redo CR-56 item 2 |
| SRC-DB-11 (review Q2) | "A. And, if a game can't be reconciled with the database after applying the retries, inform the user that the game is lost due to an error and can't be recovered and drop it." | A = one unsaveable game does not block other play |
| SRC-DB-12 (follow-up) | "A" | "Drop" = remove the lost game from the app, no rating change, user told; history file moved to the damaged folder, not deleted. Only when the database works but this game cannot be saved; a busy or unavailable database drops nothing |
| SRC-DB-13 (review Q3) | "B. Inform the user that the disk is full or read-only and that games will not be recorded, saved, or ratings updated." | At next start, if the database still cannot be written, also allow untracked play. Overrides "reconcile first" for this case. Waiting history is not covered by these words; other causes are not covered |
| SRC-DB-14 (review Q4) | "A" | Untracked moves can be lost on close, crash or power failure; a tracked game returns at the last recorded move, unfinished, no rating change; quitting from the app warns first; closing a browser tab alone does not discard while the server runs. Needs a formal change to "no completed move lost" |
| SRC-DB-15 (review Q5) | "B" | During a disk or database failure while the app is open, games continue and new games may be started untracked. Analysis needing its mark saved, and player or settings changes, stay unavailable. No database record; the one-unfinished-game limit cannot be enforced |

Also on record: "B: I pass G2 for the CR-56 design, items 1, 3-6" (item 2 held). Your CR-53 G2 statement approves nothing here.

## 4. Proposed requirements by stage

Stage order follows review section 4. Priority: Must (TBR). Level: system. Allocation (TBC, system-architect): `chess-store`, `chess-app`, front-ends. Timing values are untested (**TBR-DB-1**; SA and SE; before each stage merges). **D** = derived (architect or SE safety rule, not your words).

### Stage 1: moves never wait; a game ending never ends the session in error

| ID | Statement | Source | Cases |
|---|---|---|---|
| DAT-9 | When an ordinary move has been written and flushed to its move log, the Game shall acknowledge and show the move without waiting for any database operation. Named limit: DBQ-1 | SRC-DB-1 | PV-DB-01, 02 |
| DAT-10 | If a database write fails or is delayed after a move is in the move log, the Game shall keep that game session open with the move kept | SRC-DB-1, -2 (`.156`, `.157`) | PV-DB-03 |
| DAT-24 | The Game shall let no existing database write occupy the shared writer for longer than one lock wait of at most 0.25 s per try, repeating tries off the writer for up to the present 5 s total (proposal S2, B1; the analysis-mark save keeps CR-53) | SRC-DB-3; proposal (`.146`) | PV-DB-19 |
| DAT-17 | When a game-ending action occurs, the Game shall record the ending action at once and shall show the declared result and rating changes only after both are saved. Exception: DAT-22 | SRC-DB-2, -6 | PV-DB-10 |
| DAT-25 | While a game ending is not saved, the Game shall show that game as "waiting to save" | SRC-DB-2; D | PV-DB-10, 11 |
| DAT-26 | The Game shall keep retrying an unsaved game ending after its session is closed, finalizing pending endings in end-time order (D-72) | D (DBR-04) | PV-DB-20 |
| DAT-27 | The Game shall write a game's ending record to its move log without needing a database read at that moment | D (DBR-05) | PV-DB-21 |

A board position showing mate cannot be hidden; "result" means the declared result and ratings.

### Stage 2: retry, messages, no parking

| ID | Statement | Source | Cases |
|---|---|---|---|
| DAT-11 | When a database write finds the database busy, the Game shall retry it 10 times after the first try before showing any database message | SRC-DB-0, -4 | PV-DB-04 |
| DAT-28 | During those retries the Game shall wait at most 0.25 s for a lock per try, with pauses growing from 0.2 s to 1.0 s | SRC-DB-4 | PV-DB-04 |
| DAT-12 | When the silent retries are used up, the Game shall tell the user that the database is not responding yet and is being checked | SRC-DB-0, -5 | PV-DB-05 |
| DAT-29 | The Game shall complete the health check within 2 s and then tell the user the state found, using "unresponsive" only if the check finds it so | SRC-DB-4, -5 | PV-DB-05 |
| DAT-13 | If the database is busy but healthy, the Game shall make up to three further rounds, each a 10 s wait and one try | SRC-DB-0, -4 | PV-DB-06 |
| DAT-31 | During those rounds the Game shall keep showing that the database is busy and that it is waiting | SRC-DB-0 | PV-DB-06 |
| DAT-30 | If the third round fails, the Game shall tell the user and offer a manual retry, which starts the cycle of DAT-11 again (A-1) | SRC-DB-0, -4 | PV-DB-06 |
| DAT-14 | While logged data is not yet saved, the Game shall keep trying to save it without a user action | SRC-DB-6 | PV-DB-07 |
| DAT-32 | A busy or unavailable database, for any length of time, shall not cause the Game to park a game or refuse to queue its logged data (covers the 50-try cap and the 256-per-game and 4 096-total backlog limits) | D (DBR-02); SRC-DB-6, -12 | PV-DB-07 |
| DAT-15 | The Game shall allow the retry count, lock wait, pauses, health-check limit, round wait and round count to be changed without changing program logic | SRC-DB-0, -4 | PV-DB-08 |

### Stage 3: startup check (before reconnect; unblocks CR-56)

| ID | Statement | Source | Cases |
|---|---|---|---|
| DAT-20 | At every start-up, the Game shall allow no game to be started or continued until each move log is saved, left to another running front-end that holds it, or declared lost (DAT-36). Exception: DAT-44. "Every start" is wider than your words, because the app cannot know without checking; the two non-saved outcomes are exceptions to "any games" (SRC-DB-11, DBQ-14) | SRC-DB-7, -11 | PV-DB-14, 15, 22 |
| DAT-33 | The Game shall apply DAT-20 in the shared core for all front-ends and, until it is met or if the log scan fails, shall refuse start, resume, reset and import while allowing restore, start fresh, viewing (marked possibly out of date) and quit | D (DBR-03) | PV-DB-22 |
| DAT-34 | When start-up finds a bad record in an unfinished game's history and the database can be written, the Game shall save the moves before it, keep the original file byte for byte, use nothing after it, and tell the user how many moves were recovered | SRC-DB-10 | PV-DB-23 |
| DAT-35 | If those moves end the game, the Game shall record the result and rating change once, in end-time order, and tell the user both | SRC-DB-10 | PV-DB-23 |
| DAT-36 | If the database works but a game still cannot be saved to it after the retries, the Game shall tell the user that the game is lost due to an error and can't be recovered, remove it from the app with no rating change, and move its history file to the damaged folder without deleting or altering it. [UQ-5] | SRC-DB-11, -12 | PV-DB-24 |
| DAT-37 | While the database is busy or unavailable, the Game shall declare no game lost | SRC-DB-12 | PV-DB-24 |

Design conditions (D): each log has an explicit state (saved, pending, held by a live process, lost). A queued apply is pending (today it can read as reconciled). Pending is normal after a spent 10 s scan budget, so the check retries. "The database works" must be shown by a successful write check, and the failure must be specific to that game; busy, locked, disk-full and I/O causes never qualify.

### Stage 4: retry rules for user actions and game endings

| ID | Statement | Source | Cases |
|---|---|---|---|
| DAT-16 | When a database write needed by a user action finds the database busy, the Game shall apply DAT-11 to DAT-13 and DAT-28 to DAT-31 to it, except the analysis-mark save (CR-53) | SRC-DB-0, -4 | PV-DB-09 |
| DAT-38 | While a game ending waits to be saved, the Game shall apply the same rules to it, continuing automatic retries after the manual-retry point | SRC-DB-2, -6 | PV-DB-10, 11 |

### Stage 5: reconnect (after a spike on stuck calls)

| ID | Statement | Source | Cases |
|---|---|---|---|
| DAT-18 | If the health check finds the database unresponsive, the Game shall try to reconnect to it, or restart the database worker only after the old one has ended, and then write again under the retry rules | SRC-DB-0 | PV-DB-12 |
| DAT-39 | Reconnecting or restarting shall not create, replace, repair or delete a database or move log | D | PV-DB-12 |
| DAT-19 | If reconnecting fails, the Game shall stay open, warn that the database cannot be reached, and let play continue with moves kept in the move log | SRC-DB-7 | PV-DB-13 |
| DAT-40 | While a running process holds unsaved games, no other front-end shall treat it as dead in order to restore, import or start fresh | D (DBR-07, `.160`) | PV-DB-25 |

### Stage 6: disk full or read-only, and untracked games (spike first, run early)

| ID | Statement | Source | Cases |
|---|---|---|---|
| DAT-21 | While a full or read-only disk prevents recording, the Game shall tell the user that moves and statistics are not being tracked because of the disk state, and shall let games continue. [UQ-2] | SRC-DB-8 | PV-DB-16 |
| DAT-22 | When an untracked game or game ending finishes, the Game shall show the result clearly marked "not saved" | SRC-DB-9, -15 | PV-DB-17 |
| DAT-23 | The Game shall change no rating or statistic for a result that is not saved | SRC-DB-9, -13 | PV-DB-18 |
| DAT-41 | If the disk becomes writable while the app is open, the Game shall try, by itself and on manual retry, to save each untracked part of a game that has a database record, writing the move log before the database, and apply its rating changes once. [UQ-1] | SRC-DB-9 | PV-DB-18 |
| DAT-49 | The Game shall never write to the database data that its move log does not hold, for a game that is being tracked | D (review 3.1) | PV-DB-18 |
| DAT-42 | When the user quits from the app while untracked data exists, the Game shall first warn what will be lost | SRC-DB-14 | PV-DB-26 |
| DAT-43 | While the server runs, closing a browser tab, detaching or leaving the game screen shall not discard untracked data | SRC-DB-14 | PV-DB-26 |
| DAT-48 | After a close, crash or power failure with untracked data, a tracked game shall return at its last recorded move and clock, unfinished unless the log records its end, with no rating change from unrecorded moves | SRC-DB-14 | PV-DB-26 |
| DAT-44 | If at start-up the database cannot be written because the disk is full or read-only, the Game shall tell the user that the disk is full or read-only and that games will not be recorded, saved, or ratings updated, and shall allow play without tracking | SRC-DB-13 | PV-DB-27 |
| DAT-45 | During such play the Game shall keep all waiting history unchanged and save it under DAT-20 rules once the database can be written | D | PV-DB-27 |
| DAT-46 | During a disk or database failure while the app is open, the Game shall allow the user to start new games untracked. [UQ-4] | SRC-DB-15 | PV-DB-28 |
| DAT-47 | During such a failure the Game shall keep unavailable any analysis that needs its mark saved and any change to players or settings, and say why | SRC-DB-15 | PV-DB-28 |

Design conditions before stage 6 (review 3.1, **TBC-DB-2**, system-architect, before stage 6 approval): the session keeps its journal lock; pending records stay in order; a poisoned log writer can be repaired under that lock (changes D-82); DAT-26 and DAT-27 are built; the in-memory game survives tab close until the process ends (changes D-14); memory has a stated limit (clock records may need thinning). Spike: truncate, full sync, locking and database reading on a full and on a read-only volume `[UNV]`. A bad spike result sends SRC-DB-14 and -15 back to you. Untracked new games also need: player data available without a writable database, no database record, no cross-process one-front-end protection.

Until stage 6 is built, a full or read-only disk keeps today's refusal, and the startup check stays closed. This is short of SRC-DB-8 and -13 in the meantime.

## 5. Where your answers conflict or leave gaps

| # | Between | Tension | Treatment here |
|---|---|---|---|
| AC-1 | SRC-DB-0 "gracefully exit" and SRC-DB-7 | Direct conflict | Later answer wins (DAT-19). The proposal still says exit and needs a superseding note |
| AC-2 | SRC-DB-0 "wait for the user to manually invoke" and SRC-DB-6 | Saving of played moves continues by itself | DAT-14 and DAT-30 together |
| AC-3 | SRC-DB-7 "reconcile first before ... any games" and SRC-DB-11 | A lost game, or one held elsewhere, does not block play | Exceptions written into DAT-20 |
| AC-4 | SRC-DB-7 and SRC-DB-13 | Disk full or read-only at start now allows play | DAT-44. Other causes keep "reconcile first" [UQ-3] |
| AC-5 | SRC-DB-13 and SRC-DB-15 | At start only disk causes allow untracked play; while open, any disk or database failure does | Both applied as worded [UQ-3] |
| AC-6 | SRC-DB-9 "if disk fixed while app open, try to save" and SRC-DB-13/-15 "not recorded, saved" | Whether untracked games are ever saved | [UQ-1] |
| AC-7 | SRC-DB-2 "wait for the database" and SRC-DB-9/-15 | An untracked game shows its result at once, "not saved" | DAT-22 is the exception. "Not saved" now also covers untracked new games during a database failure, wider than safe default DBQ-3/-5. A tracked game in a database failure still shows "waiting to save" |
| AC-8 | SRC-DB-8 "any games" and SRC-DB-15 | Neither says whether a saved game may be reopened during a failure; option B added only new games to "games already open" | [UQ-2] |
| AC-9 | SRC-DB-9 "ratings unchanged unless fixed while open" and the default that logged data is never called lost | If only the database is unwritable and the ending is in the log, the next start saves and rates it | Show "waiting to save", not "not saved", when the ending is logged |
| AC-10 | SRC-DB-11 "drop" and SRC-DB-10 "keep the original file untouched" | None if "untouched" means bytes: the file may be moved | DAT-36 |
| AC-11 | SRC-DB-11 "after applying the retries" and SRC-DB-6 "keeps retrying" | Retrying ends only for a lost game | DAT-37. Risk: a program defect that looks game-specific would remove a good game; the kept file is not restorable from within the app |
| AC-12 | SRC-DB-15 and the CR-53 rule ("unchanged for now") and SRC-DB-1 "never" | A move can still wait about 1.5 s while its own game's analysis mark saves | Named limit (DBQ-1) under `.146`; not accepted for release |

## 6. Conflicts with approved text, with proposed redlines

Approved text is not edited. Each redline would be a dated "Amended (CR-TBD)" note with Decision Log and RELEASE_NOTES entries.

| ID | Approved text | Conflict | Proposed redline | Stage, gate |
|---|---|---|---|---|
| CF-01 | NFR-2 "No completed move shall be lost after any interruption..." | Untracked data is lost on close, crash or power loss; a lost game is removed | "Exceptions: data held untracked under DAT-21, DAT-44 or DAT-46; and a game declared lost under DAT-36, whose history file is kept." Same exclusion in its verification | 3 and 6, G3 |
| CF-02 | RULE-5 Q54: resumed game holds every completed move and recorded clock | Same | Same exceptions | 3, 6, G3 |
| CF-03 | Architecture principle 5; 7.6 write step 2 (flush before acknowledgement) | Untracked moves are acknowledged from memory | Exception for untracked data, marked as such | 6, G2 (G3 if log or protocol format changes) |
| CF-04 | Architecture 4.8, 5.5 `JournalWriteFailed`; D-80, D-82, D-89 | Refusal and degraded state replaced by continued play; D-82: a poisoned writer is only left by releasing the lock | "Disk full or read-only: DAT-21 applies"; amend D-82 for repair under the lock | 6, G2 |
| CF-05 | ELO-1, DAT-3: each completed game rated and counted | Untracked and lost games may never be | "Rated and counted only if saved" | 3, 6, G2 |
| CF-06 | GAME-4: one unfinished game per mode (per human; per computer in computer games); ends only by finish, resign, abort or reset | Untracked games cannot be limited; a "not saved" finished game is unfinished again after restart; a lost game frees its slot | "The limit applies to tracked games"; add "lost (DAT-36)" as a way a slot is freed | 3, 6, G2 |
| CF-07 | DAT-7: a store-changing action completes in full or not at all, with a message | "Fails" now comes after retries | "A busy database is retried before the action is reported failed" | 4, G1 text, stage G2 |
| CF-08 | Architecture 5.5 `StoreBusy` retry once; 4.8 apply retry and 30 s notice; `busy_timeout` 5 s | New counts and waits | Refer to DAT-11 to -14, -24, -28. Exclusive and open-time writes: DBQ-19 | 1, 2, G2 |
| CF-09 | D-145 and backlog code: game parks after 50 timer retries; also 256 batches per game, 4 096 in all (estimate about 4 minutes for a timed game, not measured) | A long outage stops automatic saving | "A busy or unavailable database never parks or refuses." Design a bound, for example drop the queue and re-read the log | 2, G2 (G3 as stored-value rule) |
| CF-10 | CR-53 G2 items 12 to 15 | Analysis-mark try holds the shared writer about 1.5 s; stage 1 removes other games' waits only if acknowledgement leaves that queue `[INF]` | None; named limit (AC-12) | 1, G2 |
| CF-13 | SRC-DB-2 with SRC-DB-7 | Settled: play and app continue; the finished game waits to save | Published "waiting to save" state; held slot; no client time-out | 1, G2 (protocol) |
| CF-14 | NFR-1 startup to playable within 3 s (CLI 1 s) | The startup check can delay play without limit | "Measured to the first usable screen; with waiting history, games are enabled when DAT-20 is met" | 3, G3 |
| CF-15 | DAT-5, DAT-6 | Order against the check | "DAT-20 runs after DAT-5 and DAT-6 succeed" | 3, G1 text, stage G3 |
| CF-16 | PLAT-4 stop, CR-19/CR-20: stop signals including SIGHUP suspend each game, "game suspended", exit 0 | Untracked state cannot be recorded; signals get no warning; a stuck write may hang exit (`.159`) | "If state cannot be recorded, say which games are not saved, and still stop" | 5, 6, G3 |
| CF-17 | CLI-5 and CR-19/CR-20 exit classes for every run form | A scripted run cannot retry by hand or answer a warning | "After the retry cycle: message, exit 3, game resumable; no automatic untracked start" (DBQ-17) | 4, 6, G3 |
| CF-18 | NFR-8 (feedback stated for search and analysis); 10 s client time-out | Waits of 44 s and longer | "Also while an action waits for the database"; waiting is not a client time-out | 1, 4, G2 |
| CF-19 | Architecture 4.8 "a busy or locked database never delays a move" | Text agrees; code does not (`.155`) | None to intent; new store hand-off method in 5.7 | 1, G2 |
| CF-20 | DAT-7 "offer to void" when neither log nor store holds a readable game; GAME-4 void | SRC-DB-11 says tell and drop | Replace the offer with DAT-36 [UQ-5] | 3, G3 |
| CF-21 | DAT-7 acts "at resume"; "a second resume gives the same result" | SRC-DB-10 acts at start | "At start-up, or at resume if not yet done"; message kept until dismissed | 3, G2 |
| CF-22 | DAT-5 CR-5: a game that cannot be finalised after restore keeps its journal, never deleted | After DAT-36 it moves to the damaged folder, which restore does not replay; an older backup could show the removed game again `[INF]` | "Moved, not deleted"; design: a lost game stays removed after restore, or is reported | 3, G3 |
| CF-23 | RULE-5 Q66, D-14, NFR-2 "closed browser tab": tab close suspends and records the game | Would discard untracked data | "An untracked game is held in memory until the server stops" | 6, G2 |
| CF-24 | DAT-4 one front-end per live game; heartbeat liveness 30 s | Untracked new games have no shared record; a read-only volume may not give a lock `[UNV]`; a stalled heartbeat makes a live process look dead | Exception for untracked games; DAT-40 | 5, 6, G3 |

CF-11 and CF-12 of v0.1 are now AC-1 and AC-2.

## 7. CR-56 and the held item 2

### 7.1 Conflicts

| ID | CR-56 | Against | Effect |
|---|---|---|---|
| CR-A | Item 2 (held): leave a rejected unfinished journal until resume | SRC-DB-7, -10 | Replaced by 7.2 |
| CR-B | `Waiting`: no result for a resumed ended game until saved | SRC-DB-2 agrees; DAT-22 differs on a full disk, where disk full also gives queued | Stage 6 change |
| CR-C | A rebase needs the saved notice first; resume appends to the log | SRC-DB-8: a damaged game cannot continue on a full or read-only disk | Stage 6 design; [UQ-2] |
| CR-D | `k = 0`: resume returns unreadable; void offer (tests T-6, T-14, within passed work) | SRC-DB-11 | [UQ-5]; CF-20 |
| CR-E | Item 4 (passed): restore leaves a rejected journal for "the next resume" | With 7.2 the next start handles it | Wording follow-up at stage 3; ruling not reopened |
| CR-F | Item 3 (passed): finished game with a bad file: set aside, database unchanged | Consistent: the database already holds the final game; it is not lost | None |
| CR-G | Backlog parks after 50 retries | SRC-DB-6, -12 | DAT-32 |

### 7.2 Proposed new wording of item 2 (not passed; needs design, independent review and your approval)

> At start-up, before any game may be started or continued, and when the database can be written, an unfinished game whose history has a bad record is saved up to the last good record. The original file is kept byte for byte and nothing after the bad record is used. The user is told how many moves were recovered, by the saved message of item 5 until dismissed. If the good part ends the game, its result and rating change are recorded once, in end-time order, and the user is told both. While the database is busy or unavailable, the game stays pending and nothing is dropped. If the disk is full or read-only, neither the file nor the database is changed for this game, and it waits; untracked play follows DAT-44. If the database works but the game still cannot be saved after the retries, or nothing readable remains [UQ-5], the user is told the game is lost due to an error and can't be recovered; it is removed with no rating change and its history file is moved to the damaged folder, not deleted.

Gate: startup rebase G2; the lost-game part G3. The reason in CR-56 5.2 for deferring ("nothing to tell the user at resume") must not be copied (C56v3-02). Risk (CR-56 R-1): a wrong judgement of "bad" would now shorten a good game without asking.

### 7.3 `.137.10` and passed items

- C56v3-01: needed for the startup check. Fix in build (scan and `end` test "holds a terminal record"); extend T-24.
- C56v3-02: overtaken by 7.2. C56v3-03: carried by 7.1; close on review of this draft.
- C56v2-02 still applies: the startup notice write uses the remaining startup budget.
- Items 1 and 3 to 6 may be built under their own conditions and re-estimate; keep the startup treatment of item 2 separable. Item 6 text must state the CR-56 rule only.

## 8. Remaining questions for you

I recommend; you decide. None is decided here.

| # | Question | Choices | Recommendation | Needed before |
|---|---|---|---|---|
| UQ-1 | The disk or database starts working again while the app is open. What gets saved? | A: games that were already in the database catch up; games started without tracking are never saved. B: save everything, including new untracked games (much more design; the earlier message would have been wrong). C: save nothing played untracked | A. It keeps your "not saved unless fixed while open" answer for existing games and "new games are not recorded" for new ones. The message must say which games can still be saved. A game continued after a start with a full disk counts as already in the database | Stage 6 |
| UQ-2 | During a failure, may you reopen a saved unfinished game and play it without tracking? | A: yes, when it can be read; a damaged one continues from its good moves; it returns to the last recorded move if not saved. B: no, only games already open and new games | A. It matches "allow any games to continue". Cost: more design | Stage 6 |
| UQ-3 | At start, the database cannot be used for a reason other than a full or read-only disk (busy, not responding, damaged, missing). May you play untracked? | A: no. Retry, restore or start fresh where it applies, view if possible, or quit. B: yes, as for a full disk | A. These are your "reconcile first" words; your override named only the disk. Note this differs from what is allowed once the app is open. The same answer covers a first launch on a full disk, where no players exist yet (recommend: no play) | Stage 3 (confirm), stage 6 |
| UQ-4 | When the database is only busy, when are you offered a new untracked game? | A: only after the whole retry cycle has failed, or reconnect has failed; you must choose it. B: as soon as the first message appears | A. A short busy spell should not create games that are never saved. A full or read-only disk offers it at once | Stage 6 |
| UQ-5 | A game's history has nothing readable at all. Today's approved rule offers to void it, which keeps an entry. Treat it as lost instead? | A: yes, same as any lost game (removed, file moved to the damaged folder). B: keep the void offer for this case | A, for one behaviour matching your latest words | Stage 3 |

### 8.1 Safe defaults (stand unless you object; each still needs its stage approval)

| Ref | Default | After your answers |
|---|---|---|
| DBQ-1 | About 1.5 s analysis-mark delay is a named limit under `.146`; measure; not accepted for release without your ruling | Unchanged |
| DBQ-2 | Game-ending list as in section 2 | Unchanged |
| DBQ-3, -5 | Finished game shows "waiting to save", retries, shows result and ratings once saved, from stage 1. "Not saved" only for disk full or read-only | "Not saved" widened to untracked new games (AC-7) |
| DBQ-4 | Leave or quit at any time; quit within 5 s (`ESTIMATE`); saved later from the log | Quit warns first if untracked data exists (DAT-42) |
| DBQ-6, -7 | Disk mode after one failed write and one failed retry with a full, read-only or permission cause. If only the database is unwritable, moves stay logged and are not called lost | See AC-9. During SRC-DB-13/-15 untracked games nothing is recorded, as you worded it |
| DBQ-8 | When the disk returns, save automatically, manual retry too | Scope is UQ-1 |
| DBQ-14 | A log held by another running front-end is left to it | In DAT-20 |
| DBQ-15 | Check at every start; viewing allowed, marked possibly out of date | In DAT-20, -33; CF-14 |
| DBQ-16 | Keep trying to reconnect, at most every 5 s; never a second writer beside a stuck one | Unchanged |
| DBQ-17 | Scripted run: after the cycle, message and exit 3; resumable (G3) | No automatic untracked start |
| DBQ-18 | Internal constants until measured; `config.toml` keys later (G3) | Unchanged |
| DBQ-19 | Import, restore, backup, upgrade: no automatic repeat. First launch: cycle, then retry or quit. Background work: silent | First launch on full disk: UQ-3 |
| DBQ-20 | Damaged or missing database while running: no reconnect or repair; keep the move log; restore or start fresh at next start | New untracked games allowed meanwhile (SRC-DB-15) |

Closed: DBQ-9, -10 by SRC-DB-14; DBQ-11 by SRC-DB-15 (rest is UQ-2); DBQ-12 by SRC-DB-13 (rest is UQ-3); DBQ-13 by SRC-DB-11, -12. The side effects of a set-aside log in DBR-09 (out-of-order rating, stuck slot) end because a lost game is removed; CF-22 remains.

**Assumptions.** A-1: manual retry runs the whole cycle. A-2: "10 retries" is after the first try. A-3: one health cycle and message sequence per process, not per write. A-4: "any attempt to write" means database writes. A-5: background writes show no message.

## 9. Review disposition

| Finding | Where handled |
|---|---|
| DBR-01 | Section 7; CR-A to -G |
| DBR-02 | DAT-32, CF-09, PV-DB-07 |
| DBR-03 | Stage 3: DAT-20, -33, design conditions, PV-DB-22 |
| DBR-04 | DAT-26, PV-DB-20 |
| DBR-05 | DAT-27, PV-DB-21 |
| DBR-06 | Stage 6 conditions and spike; CF-04, CF-23; TBC-DB-2 kept open |
| DBR-07 | DAT-40, CF-24, PV-DB-25; tracked as `.160` |
| DBR-08 | DAT-24 restores proposal S2 to stage 1; PV-DB-19 |
| DBR-09 | Section 8.1 note, CF-22 |
| DBR-10 | CF-16, CF-17 |
| DBR-11 | Splits DAT-28 to -31, -41; DAT-31 |
| DBR-12 | Sections 4 and 11 |
| Section 2 fidelity items | "Restart" (DAT-18); derived label (DAT-39); "ending action is recorded" (DAT-17); wider than words and exceptions (DAT-20); DBQ-3 treated as settled |

## 10. Verification cases (all proposed, Not Run)

U unit, I integration, E end to end; T test, D demonstration. Timed cases use an injected clock with short values plus one run at default values. Timing tolerance **TBR-DB-2** (SE; before stage 2 test design); move-delay margin **TBR-DB-3** (SA, SE; before stage 1 test design). Process kill and injected errors are not power-loss evidence.

| ID | For | Method | Procedure | Pass criteria |
|---|---|---|---|---|
| PV-DB-01 | DAT-9 | T/I | Another process holds the write lock 60 s; ordinary moves in two games | Each move acknowledged after log flush, within NFR-8 plus margin; no database wait; each saved once, in order, after release |
| PV-DB-02 | DAT-9 | T/I | Stall the writer 60 s; also fail a log flush | As above; a move whose flush failed is not acknowledged |
| PV-DB-03 | DAT-10 | T/I | Inject busy, writer lost, full backlog on apply; busy on finalize of a mating move | Session stays open; moves remain logged; message; database matches log after recovery |
| PV-DB-04 | DAT-11, -28 | T/U,I | Hold the lock; count and time tries | No message before 11 failures; lock wait at most 0.25 s; pauses 0.2 to 1.0 s; first message about 11 s |
| PV-DB-05 | DAT-12, -29 | T/I | Lock held; stalled; healthy at check | First message never says "unresponsive"; check ends within 2 s; state message matches |
| PV-DB-06 | DAT-13, -30, -31 | T/I,E | Lock through all rounds; release in round 2; manual retry | Three rounds; busy state visible; retry offered about 44 s; success ends cycle; no duplicate write |
| PV-DB-07 | DAT-14, -32 | T/I | Outage beyond 50 tries, over 256 batches in one game and 4 096 in all; then release with no user action | No game parked or refused; everything saved once, in order |
| PV-DB-08 | DAT-15 | I,T/U | Change each value | Behaviour follows; invalid values rejected |
| PV-DB-09 | DAT-16 | T/I per action | Busy during each store-changing action; also the analysis-mark save | Cycle observed; completes once or changes nothing; CR-53 unchanged |
| PV-DB-10 | DAT-17, -25, -38 | T/I,E | End games by each ending action under a held lock; release after 20 s and after the manual-retry point | Ending recorded at once; "waiting to save"; no result or rating before save; both then appear; ratings once; session never errors |
| PV-DB-11 | DAT-25, -38 | T/E per front-end | Waits over 10 s | No client time-out; feedback within 100 ms |
| PV-DB-12 | DAT-18, -39 | T/I | Unresponsive then recoverable; database removed, replaced, corrupt; old worker stuck | Saves once on recovery; no second worker beside a stuck one; nothing created, replaced, repaired, deleted |
| PV-DB-13 | DAT-19 | T/I; D/E | Reconnect fails; play; quit | Stays open with warning; every acknowledged move logged; quit completes; next start shows them |
| PV-DB-14 | DAT-20 | T/I,E | Close with waiting history in several logs, including two finished games against one computer; restart | Start and continue refused until done; saved once; finalized in end-time order |
| PV-DB-15 | DAT-20 | T/I | Restart: database busy; log held by live front-end; nothing waiting | Busy: closed, nothing dropped, retry and quit offered. Held: left alone, others enabled. Nothing waiting: NFR-1 met |
| PV-DB-16 | DAT-21 | T/I full and read-only volumes; D/E | Fill or lock the disk mid-game | Message stays visible; play continues; earlier saved data undamaged |
| PV-DB-17 | DAT-22 | T/E per front-end | Finish untracked games | "Not saved" mark everywhere the result appears |
| PV-DB-18 | DAT-23, -41, -49 | T/I | Free the disk with app open; close first in a second run; keep only the database unwritable | Open: eligible games saved once, log before database (set per UQ-1). Closed: no rating or statistic change. Database never ahead of log |
| PV-DB-19 | DAT-24 | T/I | Each existing write under a held lock, with another game moving | No writer occupancy over 0.25 s per try (analysis mark excepted); total about 5 s; other work runs between tries |
| PV-DB-20 | DAT-26 | T/I | Leave or close a waiting game, then release | Saved without resume or restart; order by end time |
| PV-DB-21 | DAT-27 | T/I | Make every database read fail; end a game each way | Ending record is in the log; saved after recovery |
| PV-DB-22 | DAT-20, -33 | T/I per front-end | Queued apply for an unfinished game; spent scan budget; failing scan | Check stays closed; listed commands refused, allowed ones work; opens by retry |
| PV-DB-23 | DAT-34, -35 | T/I,E | Bad record: after valid prefix; prefix ends the game; database busy; kill during rebase | Prefix only saved; original bytes retrievable; message with count and any result and rating; applied once; busy leaves pending |
| PV-DB-24 | DAT-36, -37 | T/I,E | Game-specific save failure with a working database; busy, locked, full, I/O causes; unknown player after restore | First and last: told, removed, no rating change, file byte-identical in damaged folder, slot free. Other causes: nothing dropped |
| PV-DB-25 | DAT-40 | T/I two processes | Block heartbeat writes over 30 s with unsaved games; second front-end tries restore, import, start fresh | All refused |
| PV-DB-26 | DAT-42, -43, -48 | T/I,E; D | Untracked game: close tab and reopen; quit; kill | Tab: data present. Quit: warning names losses. Kill: tracked game at last recorded move, unfinished, ratings unchanged |
| PV-DB-27 | DAT-44, -45 | T/I,E | Start on a full and on a read-only volume with waiting history | Message as worded; play allowed; log and database bytes of waiting history unchanged; saved once after repair and per DAT-20 |
| PV-DB-28 | DAT-46, -47 | T/I,E | During each failure type, start new games; try analysis with mark, player and settings changes | New games offered per UQ-4, marked untracked; the others refused with reason |

Validation (D, you): walk through busy, unresponsive, lost-game and disk-full scenarios with final wording.

## 11. Gate classes and approval order

Estimates under SWE-001; the human gate is yours. Each requirement change needs your approval; each design needs independent review first.

| Order | Ask | Items | Gate |
|---|---|---|---|
| 0 | Confirm section 3 (TBC-DB-1) | SRC-DB-0 to -15 | record check |
| 1 | Stage 1 text and design; no question needed | DAT-9, -10, -17, -24 to -27; CF-10, -13, -18, -19 | G2 |
| 2 | Stage 2 | DAT-11 to -15, -28 to -32; CF-08, -09 | G2; G3 park and backlog rules, any config keys |
| 3 | Startup check; answer UQ-3, UQ-5; pass redone item 2 | DAT-20, -33 to -37; CF-01, -02 (lost game), -05, -06, -14, -15, -20 to -22 | G3 (item 2 rebase part G2) |
| 4 | Retries for actions and endings | DAT-16, -38; CF-07, -17 | G2; G3 retry command and exit status |
| 5 | Stuck-call spike, then reconnect | DAT-18, -19, -39, -40; CF-16, -24 | G2; G3 exit behaviour |
| 6 | Volume spike (run early); accept CF-01 as text; answer UQ-1, -2, -4 | DAT-21 to -23, -41 to -49; CF-01 to -06, -16, -17, -23, -24 | G3 (requirement change before design) |

Stage 3 needs only a retry and Quit screen.

## 12. Self-check, trace and open items

- **Self-check (not independent):** DAT-9, -20, -34, -36, -41, -44, -48 still carry several clauses or actions; split at registration. Timing values sit inside DAT-24, -28, -29, -13. "Clearly marked", "tell the user" and "disk or database failure" need exact definitions (the last: UQ-4, DBQ-6). DAT-15 awaits DBQ-18; DAT-18 awaits the spike; DAT-41, -46 and PV-DB-18, -28 await UQs. No hazard, accessibility or use-case update was done.
- **Trace:** parents NFR-1, -2, -8, -9, RULE-5, GAME-4, ELO-1, DAT-3 to -7, PLAT-4, CLI-5. Not yet updated: functional decomposition, architecture 4.8, 5.5, 5.7, 7.6, D-14/80/82/89/145, SDDs (store, app, cli, server, ui, desktop-tauri), use cases, test strategy. Every proposed DAT has at least one PV case; none has been run. Allocation unconfirmed.
- **Open:** TBC-DB-1 (coordinator; step 0). TBC-DB-2 (system-architect; before stage 6). TBR-DB-1 (SA, SE; each merge). TBR-DB-2 (SE; stage 2 test design). TBR-DB-3 (SA, SE; stage 1 test design). UQ-1 to -5 (Brian; section 8). CR numbers (PM; change request). Count: 2 TBC, 3 TBR, 5 questions.
- **Not verified:** source-code behaviour is taken from the proposal, the review and CR-56 and was not re-read by me; behaviour on full or read-only volumes, stuck calls and power loss `[UNV]`; requirement text was read from the working tree with uncommitted changes.
