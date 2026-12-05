# Database behaviour: proposed requirements and verification

**ID:** DB-SE-REQ-01 (local) · **Version:** 0.5 DRAFT · **Date:** 2026-12-04 · **Owner:** systems-engineer · **Stance:** Engineer (v0.4 reviewed in `docs/engineering/review-cr58-registered-requirements.md`; v0.5 edits for DB04-R01 to -R03 checked by the system architect, FC-05 then applied (DP-7), not rechecked; v0.4 copy `...-v0.4.md`)
**Beads:** `chess-a0r.3.154`; related `.146`, `.137.10`, `.155` to `.160`.
**Inputs:** v0.1 (kept unchanged as `DB-behaviour-requirements-draft-2026-12-04-v0.1.md`), v0.2 and v0.3 (copies `...-v0.2.md`, `...-v0.3.md`), review `REVIEW-2026-12-04-DB-requirements.md` (the "review": findings DBR-01 to -12; section 7 re-review of v0.2, DBR2-01 to -06; section 8 re-check of v0.3, C3-01 to -03), proposal `DB-write-retry-health-proposal-2026-12-03.md`, `CR-56-DAT7-design.md` v0.3, `REVIEW-2026-12-04-CR56v2-ENGINESTART.md`, bead comments.
**Status:** Draft. Apart from stage 1 (registered, CR-58), nothing is approved, registered or baselined. No baselined document or code was edited. Nothing was built, run or measured.
**IDs:** `DAT-9` to `DAT-60` are **proposed**. `PV-`, `CF-`, `SRC-`, `DBQ-`, `UQ-` and `A-` IDs are local. None is renumbered or reused. Stage 1 IDs are registered under CR-58; no CR or `GATE-` number is allocated for the later stages.

## 0. Result

- **Stage 1 is registered** in `docs/requirements.md` (CR-58, 2026-12-04; Brian: "Item 0 is correct. I pass G2 and G3 for database stage 1, items 1 to 6."). For DAT-9, -10, -14, -17, -24 to -27, -32 and -50 to -55 the requirements document now governs. Statements below that nothing is approved or registered refer to the rest of this draft.
- All review findings are carried into this version (section 9). Section 3 records every answer you have given.
- Your answers conflict with approved text (section 6) and in places with each other (section 5).
- Held CR-56 item 2 has complete proposed wording (section 7.2) and follow-up changes to passed items (7.4). It is not passed.
- The five follow-up questions UQ-1 to UQ-5 are answered (section 8). Open points they leave are in 8.2.
- v0.3 re-check: the stage 1 list may be put to you with the conditions in review 8.3. v0.4 does not change what that list asks; it applies your answers to later stages and adds two limits.

### 0.1 Stage 1: what you were asked to approve (history; passed 2026-12-04, CR-58)

| # | In plain words | Items |
|---|---|---|
| 1 | A move never waits for the database | DAT-9, -10 |
| 2 | Other database writes stop holding each other up | DAT-24, -55 |
| 3 | A finished game that cannot be saved yet shows "waiting to save". Result and ratings appear once saved. It cannot be changed meanwhile, and games are rated in the order they ended | DAT-17, -25, -26, -27, -50, -51 |
| 4 | Saving keeps retrying by itself; a long busy spell never makes the app give up. This changes a stored-value rule (G3). If you prefer to wait for stage 2, the stated limit is: "after about 4 minutes (estimate, not measured) a game may stop retrying and is saved at next start" | DAT-14, -32 |
| 5 | You are told when saving is stopped, or delayed over 30 s, and play goes on | DAT-52 |
| 6 | You can leave or quit at any time. Scripted runs that end unsaved exit with status 3 (G3) | DAT-53, -54 |

Gate: G2, with G3 for items 4 and 6. This approves requirement wording and direction; the design (review 7.6) follows, is independently reviewed, and comes back to you.

Limits while only stage 1 exists: no start-up check yet, so play can start while old history is still waiting; a full or read-only disk still refuses moves; a move can wait about 1.5 s while its own game's analysis mark saves; a history held by another running app window can be rated out of order; errors other than busy or unavailable can still stop a game's saving, and then no later game ending is saved or rated until that is cleared, which stage 1 gives no way to do (C3-01).

## 1. Changes

v0.4: applied your answers to UQ-1 to UQ-5; completed item 2; added 7.4, DAT-57 to -60, PV-DB-32 and -33, CF-25 and -26; review notes C3-01 to -03.

v0.3: see section 9.1. v0.2 against v0.1: added your five review answers and follow-up; the work left out of stage 1; CR-56; new stage order (startup check moved forward, reconnect split out); safe defaults; DAT-24 to DAT-49. Reworded or split: DAT-11 to -13, -17, -18, -20, -23.

## 2. Terms

- **Move log:** the per-game move journal (architecture 7.6). **Waiting history:** logged data not yet in the database.
- **Ordinary move:** a move that does not end the game. **Game-ending action:** anything that gives a result or abort, including computer moves. Reset and void are ordinary actions.
- **Saved:** committed to the database. **Waiting to save:** logged, not yet saved, being retried.
- **Untracked:** held in memory only; not recorded, saved or rated.
- **Lost game:** a game the database cannot hold although the database itself works (DAT-36).
- **Damaged folder:** `journal/damaged/`.

## 3. What you decided (source record)

All of this is **direction only**. It approves no requirement, design or code. For "A"/"B" replies, the meaning is the recorder's bead summary; for SRC-DB-10 to -15 the options are in review section 5.1; for SRC-DB-16 to -20 they are the UQ choices in v0.3 section 8. I did not see the wording shown to you (**TBC-DB-1**; coordinator; before any requirement approval).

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
| SRC-DB-16 (UQ-1) | "A" | When the disk or database recovers while the app is open, games already in the database catch up; games started untracked are never saved |
| SRC-DB-17 (UQ-2) | "B" | During a failure a saved unfinished game may not be reopened untracked; only games already open, plus new untracked games (recommendation had been A) |
| SRC-DB-18 (UQ-3) | "B, and inform the user that there is an error with the database and games will not be saved, ratings will not be updated, etc." | At start-up, untracked play is also allowed when the database is busy, not responding, damaged, missing or lacks write permission. Overrides "reconcile first" for these causes. Saved history waiting must not be discarded. First launch with a full disk: retry or quit (as stated to you; applies unless you say otherwise) |
| SRC-DB-19 (UQ-4) | "A" | Untracked play is offered only once the failure is confirmed, and only if you choose it: busy, after the full retry cycle (about 44 s); unresponsive, after the first failed reconnect (reconnecting continues); full or read-only disk and damaged or missing database, immediately |
| SRC-DB-20 (UQ-5) | "A" | When neither a game's history file nor the database holds a readable game, treat it as lost instead of offering to void it. Changes behaviour in the passed CR-56 design (T-6, T-14) |

Also on record: "B: I pass G2 for the CR-56 design, items 1, 3-6" (item 2 held). Your CR-53 G2 statement approves nothing here.

## 4. Proposed requirements by stage

Stage order follows review section 4. Priority: Must (TBR). Level: system. Allocation (TBC, system-architect): `chess-store`, `chess-app`, front-ends. Timing values are untested (**TBR-DB-1**; SA and SE; before each stage merges). **D** = derived (architect or SE safety rule, not your words).

### Stage 1: moves never wait; a game ending never ends the session in error

| ID | Statement | Source | Cases |
|---|---|---|---|
| DAT-9 | When an ordinary move has been written and flushed to its move log, the Game shall acknowledge and show the move without waiting for any database operation. Named limit: DBQ-1 | SRC-DB-1 | PV-DB-01, 02 |
| DAT-10 | If a database write fails or is delayed after a move is in the move log, the Game shall keep that game session open with the move kept | SRC-DB-1, -2 (`.156`, `.157`) | PV-DB-03 |
| DAT-24 | No try of the following writes shall wait more than 0.25 s for a database lock while holding the shared writer: move apply; finalize, abort, void and reset; game start; player, settings and variation writes; heartbeat, lease and analysis-job writes. Excluded: the analysis-mark save (CR-53); import, restore, backup, upgrade and start fresh; writes made while opening the store, including first launch (DBQ-19). A try may also take its commit time and any queued-move drain | SRC-DB-3; proposal S2, B1 (`.146`) | PV-DB-19 |
| DAT-55 | When a write listed in DAT-24 finds the database busy, the Game shall repeat it off the shared writer for up to the present 5 s in total before reporting it failed; saving of logged data continues under DAT-14 | proposal B1 | PV-DB-19 |
| DAT-17 | When a game-ending action occurs, the Game shall write the ending to the move log at once, and shall show the declared result and rating changes only after the database has saved them | SRC-DB-2, -6 | PV-DB-10 |
| DAT-25 | While a game ending is not saved, the Game shall show that game as "waiting to save" | SRC-DB-2; D | PV-DB-10, 11 |
| DAT-26 | The Game shall keep retrying an unsaved game ending after its session is closed | D (DBR-04) | PV-DB-20 |
| DAT-50 | The Game shall finalize game endings in end-time order (D-72) and shall not finalize a later ending while an earlier one it holds or has found in a move log is unsaved. Limit: a log held by another running front-end | D (DBR2-02) | PV-DB-20, 29 |
| DAT-51 | While a game's ending is unsaved, the Game shall accept no change to that game (move, takeback, reset of its players, void, analysis), shall keep its unfinished-game slot taken, shall show "waiting to save" on resume, and shall say why it refuses each request | D (DBR2-02) | PV-DB-29 |
| DAT-27 | The Game shall write a game's ending record to its move log without needing a database read at that moment | D (DBR-05) | PV-DB-21 |
| DAT-14 | While logged data is not yet saved, the Game shall keep trying to save it without a user action | SRC-DB-6 | PV-DB-07 |
| DAT-32 | A busy or unavailable database, for any length of time, shall not cause the Game to park a game or refuse to queue its logged data (covers the 50-try cap and the 256-per-game and 4 096-total backlog limits) | D (DBR-02); SRC-DB-6, -12 | PV-DB-07 |
| DAT-52 | If saving of logged data is stopped, or delayed for more than 30 s (architecture 4.8), the Game shall tell the user which, name the game, and let play continue | SRC-DB-6; proposal S1; D (DBR2-04) | PV-DB-30 |
| DAT-53 | The Game shall let the user leave a game or quit at any time while logged data is unsaved, completing a quit or signal stop within 5 s (`ESTIMATE`, **TBR-DB-4**) even if a write is stuck | D (DBQ-4; DBR2-05) | PV-DB-31 |
| DAT-54 | When a game is left or the Game stops with logged data unsaved, it shall give the message and exit status of the table below | D (DBQ-4, DBQ-17; DBR2-05) | PV-DB-31 |

A board position showing mate cannot be hidden; "result" means the declared result and ratings. DAT-14 and DAT-32 moved here from stage 2 (DBR2-03).

**Design points for stage 1 (review section 8).** C3-01: because of DAT-50, an ending stopped by an error that is not busy or unavailable holds back all later endings and ratings, and stage 1 has no way to clear it (lost-game rule is stage 3). The design shall show which game blocks. C3-03: the 5 s of DAT-53 and the scripted "up to 5 s of trying" shall be one time budget, not two (TBR-DB-4).

Table for DAT-54 (recommended; exit behaviour is G3). Every message names the games not yet saved and says they are logged and that saving will be tried again later (C3-02).

| Case | Message | Exit status |
|---|---|---|
| Leave a game, app keeps running | Shown on screen; retry continues | none |
| Quit in terminal screen or plain mode at a terminal, including `quit` | Before the program ends | 0, as today |
| Scripted run: headless, or plain mode with input not from a terminal reaching `quit` or end of input | Standard error, after up to 5 s of trying; no finished-game PGN for an unsaved ending | 3 |
| SIGINT, SIGTERM, SIGHUP stop (CR-19, CR-20) | Standard error where one exists | As today: `chess serve` 0; other run forms 4 |
| Desktop quit or window close | Shown before closing | normal |
| Browser tab closed or disconnected | None possible; the server keeps retrying; shown on reopening | none |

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
| DAT-15 | The Game shall allow the retry count, lock wait, pauses, health-check limit, round wait and round count to be changed without changing program logic | SRC-DB-0, -4 | PV-DB-08 |

### Stage 3: startup check (before reconnect; unblocks CR-56)

| ID | Statement | Source | Cases |
|---|---|---|---|
| DAT-20 | At every start-up, the Game shall allow no game to be started or continued until each move log is saved, left to another running front-end that holds it, declared lost (DAT-36), or left unchanged and reported because it holds no readable game while the database holds moves. Exception: new untracked games under DAT-44 and DAT-59. "Every start" is wider than your words, because the app cannot know without checking; the last three outcomes are exceptions to "any games" (SRC-DB-11, DBQ-14, section 7.2) | SRC-DB-7, -11, -13, -18 | PV-DB-14, 15, 22 |
| DAT-33 | The Game shall apply DAT-20 in the shared core for all front-ends and, until it is met or if the log scan fails, shall refuse start, resume, reset and import while allowing restore, start fresh, viewing (marked possibly out of date), quit, and a new untracked game under DAT-44 or DAT-59 | D (DBR-03) | PV-DB-22 |
| DAT-34 | When start-up finds a bad record in an unfinished game's history and the database can be written, the Game shall save the moves before it, keep the original file byte for byte, use nothing after it, and tell the user how many moves were recovered | SRC-DB-10 | PV-DB-23 |
| DAT-35 | If those moves end the game, the Game shall record the result and rating change once, in end-time order, and tell the user both | SRC-DB-10 | PV-DB-23 |
| DAT-36 | If a successful write check shows that the database works, and either a game still cannot be saved to it after the retries because of a failure specific to that game, or neither its history file nor the readable database holds a readable game for it, the Game shall tell the user that the game is lost due to an error and can't be recovered, remove it from the app with no rating change, and move its history file to the damaged folder without deleting or altering it | SRC-DB-11, -12, -20; D | PV-DB-24a, -24c |
| DAT-37 | While the database is busy or unavailable, the Game shall declare no game lost | SRC-DB-12 | PV-DB-24b |
| DAT-56 | The Game shall keep the lost-game message of DAT-36 until the user dismisses it, including after a crash or restart | D (DBR2-06) | PV-DB-24a, -24c |

Design conditions (D): each log has an explicit state (saved, pending, held by a live process, lost, left unchanged). A queued apply is pending (today it can read as reconciled). Pending is normal after a spent 10 s scan budget, so the check retries. A history file that holds no readable game while the database holds moves is left unchanged (7.2 point 5). "The database works" must be shown by a successful write check, and the failure must be specific to that game; busy, locked, disk-full and I/O causes never qualify.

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

### Stage 6: untracked games (disk or database failure) (spike first, run early)

| ID | Statement | Source | Cases |
|---|---|---|---|
| DAT-21 | While a full or read-only disk prevents recording, the Game shall tell the user that moves and statistics are not being tracked because of the disk state, and shall let games already open continue | SRC-DB-8, -17 | PV-DB-16 |
| DAT-22 | When an untracked game or game ending finishes, the Game shall show the result clearly marked "not saved" (exception to DAT-17, added at this stage) | SRC-DB-9, -15 | PV-DB-17 |
| DAT-23 | The Game shall change no rating or statistic for a result that is not saved | SRC-DB-9, -13, -18 | PV-DB-18 |
| DAT-41 | If the disk or database becomes writable while the app is open, the Game shall try, by itself and on manual retry, to save each untracked part of a game that has a database record, writing the move log before the database, and apply its rating changes once | SRC-DB-9, -16 | PV-DB-18 |
| DAT-58 | The Game shall never save a game that was started untracked, or count it in ratings or statistics, even after the disk or database recovers | SRC-DB-16 | PV-DB-33 |
| DAT-49 | The Game shall never write to the database data that its move log does not hold, for a game that is being tracked | D (review 3.1) | PV-DB-18 |
| DAT-42 | When the user quits from the app while untracked data exists, the Game shall first warn what will be lost | SRC-DB-14 | PV-DB-26 |
| DAT-43 | While the server runs, closing a browser tab, detaching or leaving the game screen shall not discard untracked data | SRC-DB-14 | PV-DB-26 |
| DAT-48 | After a close, crash or power failure with untracked data, a tracked game shall return at its last recorded move and clock, unfinished unless the log records its end, with no rating change from unrecorded moves | SRC-DB-14 | PV-DB-26 |
| DAT-44 | If at start-up the database cannot be written because the disk is full or read-only, the Game shall tell the user that the disk is full or read-only and that games will not be recorded, saved, or ratings updated, and, once the failure is confirmed (DAT-60), shall offer new untracked games and start one only if the user chooses it. Exception: first launch with a full disk: retry or quit | SRC-DB-13, -17, -19 | PV-DB-27 |
| DAT-59 | If at start-up the database is busy, not responding, damaged, missing or lacks write permission, the Game shall tell the user that there is an error with the database and that games will not be saved and ratings will not be updated, and, once the failure is confirmed (DAT-60; for lack of write permission the point is open, DP-4), shall offer new untracked games and start one only if the user chooses it. Proposed, open as DP-2: first launch with these causes is retry or quit | SRC-DB-18, -19; D | PV-DB-32 |
| DAT-45 | During untracked play after such a start the Game shall keep all waiting history unchanged and save it under DAT-20 rules once the database can be written | D | PV-DB-27 |
| DAT-46 | During a disk or database failure while the app is open, once the failure is confirmed (DAT-60), the Game shall offer new untracked games and start one only if the user chooses it | SRC-DB-15, -19 | PV-DB-28 |
| DAT-60 | The Game shall treat a failure as confirmed: for a busy database, when the full retry cycle has ended; for an unresponsive database, after the first failed reconnect, with reconnecting continuing; for a full or read-only disk or a damaged or missing database, immediately | SRC-DB-19 | PV-DB-28, 32 |
| DAT-57 | During a disk or database failure, including after a start under DAT-44 or DAT-59, the Game shall not reopen a saved unfinished game for untracked play | SRC-DB-17 | PV-DB-33 |
| DAT-47 | During such a failure the Game shall keep unavailable any analysis that needs its mark saved and any change to players or settings, and say why | SRC-DB-15 | PV-DB-28 |

Design conditions before stage 6 (review 3.1, **TBC-DB-2**, system-architect, before stage 6 approval): the session keeps its journal lock; pending records stay in order; a poisoned log writer can be repaired under that lock (changes D-82); DAT-26 and DAT-27 are built; the in-memory game survives tab close until the process ends (changes D-14); memory has a stated limit (clock records may need thinning). Spike: truncate, full sync, locking and database reading on a full and on a read-only volume `[UNV]`. A bad spike result sends SRC-DB-14 and -15 back to you. Untracked new games also need: player data without a usable database (a damaged or missing one may give none; see 8.2), no database record, no cross-process one-front-end protection. Also (D): a game the running process still holds open counts as already open, not reopened (DAT-43, -57); after recovery, no tracked game is started or continued until DAT-20 is met, and untracked games stay untracked; the start message must not suggest that waiting history is lost.

Until stage 6 is built, a full or read-only disk keeps today's refusal, and the startup check stays closed for every cause. This is short of SRC-DB-8, -13, -15 and -18 in the meantime.

## 5. Where your answers conflict or leave gaps

| # | Between | Tension | Treatment here |
|---|---|---|---|
| AC-1 | SRC-DB-0 "gracefully exit" and SRC-DB-7 | Direct conflict | Later answer wins (DAT-19). The proposal still says exit and needs a superseding note |
| AC-2 | SRC-DB-0 "wait for the user to manually invoke" and SRC-DB-6 | Saving of played moves continues by itself | DAT-14 and DAT-30 together |
| AC-3 | SRC-DB-7 "reconcile first before ... any games" and SRC-DB-11 | A lost game, one held elsewhere, or one left unchanged (7.2 point 5) does not block play | Exceptions written into DAT-20; untracked new games added by SRC-DB-13, -18 |
| AC-4 | SRC-DB-7 "reconcile first before ... any games" and SRC-DB-13, -18 | At start, new untracked games are now allowed for every listed cause | Later answers win (DAT-44, -59). "Reconcile first" still governs all tracked play |
| AC-5 | Start-up and running behaviour | v0.3 difference removed by SRC-DB-18: both allow new untracked games, timed by SRC-DB-19 | DAT-46, -59, -60 |
| AC-6 | SRC-DB-9 "try to save" and SRC-DB-13, -15 "not recorded, saved" | Settled by SRC-DB-16 | DAT-41, -58. The v0.3 caveat about a saved game continued after a failed start falls away (SRC-DB-17) |
| AC-7 | SRC-DB-2 "wait for the database" and SRC-DB-9/-15 | An untracked game shows its result at once, "not saved" | DAT-22 is the exception. "Not saved" now also covers untracked new games during a database failure, wider than safe default DBQ-3/-5. A tracked game in a database failure still shows "waiting to save" |
| AC-8 | SRC-DB-8 "any games to continue" and SRC-DB-17 | "Any games" does not include reopening a saved game | Later answer wins: DAT-21, -57. After a failed start only new games can be played |
| AC-9 | SRC-DB-9 "ratings unchanged unless fixed while open" and the default that logged data is never called lost | If only the database is unwritable and the ending is in the log, the next start saves and rates it | Show "waiting to save", not "not saved", when the ending is logged |
| AC-10 | SRC-DB-11 "drop" and SRC-DB-10 "keep the original file untouched" | None if "untouched" means bytes: the file may be moved | DAT-36 |
| AC-11 | SRC-DB-11 "after applying the retries" and SRC-DB-6 "keeps retrying" | Retrying ends only for a lost game | DAT-37. Risk: a program defect that looks game-specific would remove a good game; the kept file is not restorable from within the app |
| AC-12 | SRC-DB-15 and the CR-53 rule ("unchanged for now") and SRC-DB-1 "never" | A move can still wait about 1.5 s while its own game's analysis mark saves | Named limit (DBQ-1) under `.146`; not accepted for release |
| AC-13 | SRC-DB-18 "games will not be saved, ratings will not be updated" and history waiting to be saved | Waiting history is kept and saved later, ratings included | The message refers to games played now (DAT-45, -59) |
| AC-14 | SRC-DB-19 "damaged or missing: immediately" and "lacks write permission" (SRC-DB-18) | Timing for no permission was not stated | Derived default: as for a read-only disk, after one failed retry (DBQ-6); 8.2 |

## 6. Conflicts with approved text, with proposed redlines

Approved text is not edited. Each redline would be a dated "Amended (CR-TBD)" note with Decision Log and RELEASE_NOTES entries.

| ID | Approved text | Conflict | Proposed redline | Stage, gate |
|---|---|---|---|---|
| CF-01 | NFR-2 "No completed move shall be lost after any interruption..." | Untracked data is lost on close, crash or power loss; a lost game is removed | "Exceptions: data held untracked under DAT-21, DAT-44, DAT-46 or DAT-59; and a game declared lost under DAT-36, whose history file is kept." Same exclusion in its verification | 3 and 6, G3 |
| CF-02 | RULE-5 Q54: resumed game holds every completed move and recorded clock | Same | Same exceptions | 3, 6, G3 |
| CF-03 | Architecture principle 5; 7.6 write step 2 (flush before acknowledgement) | Untracked moves are acknowledged from memory | Exception for untracked data, marked as such | 6, G2 (G3 if log or protocol format changes) |
| CF-04 | Architecture 4.8, 5.5 `JournalWriteFailed`; D-80, D-82, D-89 | Refusal and degraded state replaced by continued play; D-82: a poisoned writer is only left by releasing the lock | "Disk full or read-only: DAT-21 applies"; amend D-82 for repair under the lock | 6, G2 |
| CF-05 | ELO-1, DAT-3: each completed game rated and counted | Untracked and lost games may never be | "Rated and counted only if saved" | 3, 6, G2 |
| CF-06 | GAME-4: one unfinished game per mode (per human; per computer in computer games); ends only by finish, resign, abort or reset | Untracked games cannot be limited; a "not saved" finished game is unfinished again after restart; a lost game frees its slot | "The limit applies to tracked games"; add "lost (DAT-36)" as a way a slot is freed. Stage 1: "A game whose ending is not yet saved accepts no change, including reset or void, and keeps its slot" | 1, 3, 6, G2 |
| CF-07 | DAT-7: a store-changing action completes in full or not at all, with a message | "Fails" now comes after retries | "A busy database is retried before the action is reported failed" | 4, G1 text, stage G2 |
| CF-08 | Architecture 5.5 `StoreBusy` retry once; 4.8 apply retry and 30 s notice; `busy_timeout` 5 s | New counts and waits | Refer to DAT-11 to -14, -24, -28. Exclusive and open-time writes: DBQ-19 | 1, 2, G2 |
| CF-09 | D-145 and backlog code: game parks after 50 timer retries; also 256 batches per game, 4 096 in all (estimate about 4 minutes for a timed game, not measured) | A long outage stops automatic saving | "A busy or unavailable database never parks or refuses." Design a bound, for example drop the queue and re-read the log | 1, 2, G2 (G3 as stored-value rule) |
| CF-10 | CR-53 G2 items 12 to 15 | Analysis-mark try holds the shared writer about 1.5 s; stage 1 removes other games' waits only if acknowledgement leaves that queue `[INF]` | None; named limit (AC-12) | 1, G2 |
| CF-13 | SRC-DB-2 with SRC-DB-7 | Settled: play and app continue; the finished game waits to save | Published "waiting to save" state; held slot; no client time-out | 1, G2 (protocol) |
| CF-14 | NFR-1 startup to playable within 3 s (CLI 1 s) | The startup check can delay play without limit | "Measured to the first usable screen; with waiting history, games are enabled when DAT-20 is met" | 3, G3 |
| CF-15 | DAT-5, DAT-6 | Order against the check | "DAT-20 runs after DAT-5 and DAT-6 succeed" | 3, G1 text, stage G3 |
| CF-16 | PLAT-4 stop, CR-19/CR-20: stop signals including SIGHUP suspend each game, "game suspended", exit 0 | Untracked state cannot be recorded; signals get no warning; a stuck write may hang exit (`.159`) | Stage 1: DAT-53, -54. Later: "If state cannot be recorded, say which games are not saved, and still stop" | 1, 5, 6, G3 |
| CF-17 | CLI-5 and CR-19/CR-20 exit classes for every run form | A scripted run cannot retry by hand or answer a warning | Stage 1: DAT-54 (after up to 5 s: message, exit 3; plain mode end of input no longer always 0). Stage 4: after the retry cycle. Stage 6: no automatic untracked start (DBQ-17) | 1, 4, 6, G3 |
| CF-18 | NFR-8 (feedback stated for search and analysis); 10 s client time-out | Waits of 44 s and longer | "Also while an action waits for the database"; waiting is not a client time-out | 1, 4, G2 |
| CF-19 | Architecture 4.8 "a busy or locked database never delays a move" | Text agrees; code does not (`.155`) | None to intent; new store hand-off method in 5.7 | 1, G2 |
| CF-20 | DAT-7 "offer to void" when neither log nor store holds a readable game, including its CR-54 verification case; GAME-4 void | SRC-DB-20 treats it as lost | Replace the offer, at start and at resume, with DAT-36. The void offer remains where only the database holds moves (7.2 point 5) | 3, G3 |
| CF-21 | DAT-7 acts "at resume"; "a second resume gives the same result" | SRC-DB-10 acts at start | "At start-up, or at resume if not yet done"; message kept until dismissed | 3, G2 |
| CF-22 | DAT-5 CR-5: a game that cannot be finalised after restore keeps its journal, never deleted | After DAT-36 it moves to the damaged folder, which restore does not replay; an older backup could show the removed game again `[INF]` | "Moved, not deleted"; design: a lost game stays removed after restore, or is reported | 3, G3 |
| CF-23 | RULE-5 Q66, D-14, NFR-2 "closed browser tab": tab close suspends and records the game | Would discard untracked data | "An untracked game is held in memory until the server stops" | 6, G2 |
| CF-24 | DAT-4 one front-end per live game; heartbeat liveness 30 s | Untracked new games have no shared record; a read-only volume may not give a lock `[UNV]`; a stalled heartbeat makes a live process look dead | Exception for untracked games; DAT-40 | 5, 6, G3 |
| CF-25 | DAT-5: failed integrity check offers restore; missing store asks start fresh or import | SRC-DB-18 adds a third choice, new untracked games | "The Game shall also offer new untracked games." The damaged file stays unmodified | 6, G3 |
| CF-26 | DAT-6 and PLAT-5: a failed pre-upgrade backup offers retry or exit | Your answers do not name an upgrade failure, though a full disk can cause it | None proposed; approved text stands (8.2) | 6 |

CF-11 and CF-12 of v0.1 are now AC-1 and AC-2.

## 7. CR-56 and the held item 2

### 7.1 Conflicts

| ID | CR-56 | Against | Effect |
|---|---|---|---|
| CR-A | Item 2 (held): leave a rejected unfinished journal until resume | SRC-DB-7, -10 | Replaced by 7.2 |
| CR-B | `Waiting`: no result for a resumed ended game until saved | SRC-DB-2 agrees; DAT-22 differs on a full disk, where disk full also gives queued | Stage 6 change |
| CR-C | A rebase needs the saved notice first; resume appends to the log | A damaged game cannot continue on a full or read-only disk | Consistent with SRC-DB-17: it waits and is not reopened untracked |
| CR-D | `k = 0`: resume returns unreadable; void offer (tests T-6, T-14, within passed work) | SRC-DB-20 | Follow-up change, 7.4 |
| CR-E | Item 4 (passed): restore leaves a rejected journal for "the next resume" | With 7.2 the next start handles it | Wording follow-up at stage 3; ruling not reopened |
| CR-F | Item 3 (passed): finished game with a bad file: set aside, database unchanged | Consistent: the database already holds the final game; it is not lost | None |
| CR-G | Backlog parks after 50 retries | SRC-DB-6, -12 | DAT-32 |

### 7.2 Proposed new wording of item 2 (complete; not passed: needs design, independent review and your approval)

> At start-up, before any game may be started or continued with tracking, an unfinished game whose history has a bad record is handled as follows.
> (1) A history held by another running front-end is left to it.
> (2) If the disk is full or read-only, or the database is busy, not responding, damaged, missing or lacks write permission, neither the history file nor the database is changed for this game. It waits, nothing is dropped, and it cannot be reopened without tracking. New untracked games are offered only once the failure is confirmed and are started only if you choose them; only new games can be played this way. On a first launch with a full disk the choice is retry or quit.
> (3) Otherwise, if the history has a readable good part, the message for you is saved first; if it cannot be saved, nothing is changed. Then the game is saved up to the last good record. The original file is kept byte for byte, nothing after the bad record is used, and stored moves after that point are removed from the database without any action by you. You are told how many moves were recovered, until you dismiss the message. If the good part ends the game, its result and rating change are recorded once, in end-time order, and you are told both.
> (4) If the database works but the good part still cannot be saved after the retries, you are told the game is lost due to an error and can't be recovered. It is removed with no rating change, and its history file is moved to the damaged folder, not deleted. That message stays until you dismiss it, even after a crash.
> (5) If the history file holds no readable game but the database holds moves, both are left unchanged and you are told. Other games can be played. That game can be voided, as today, when you try to resume it.
> (6) If the database works and neither the history file nor the database holds a readable game, the game is lost and is handled as in (4), instead of being offered for voiding.

**Disclosure.** "Original file kept" does not cover the database. Moves stored after the bad record are removed at start without your action. Those also in the original file remain there; any that are only in the database (possible after physical damage, D-66) would survive only in a backup (CR-56 5.2).

Point (5) is an exception to "any games". Gate: startup rebuild G2; lost-game parts (4) and (6) G3. The CR-56 5.2 reason for deferring ("nothing to tell the user at resume") must not be copied (C56v3-02). Risk (CR-56 R-1): a wrong judgement of "bad" would now shorten a good game without asking.

### 7.3 `.137.10` and passed items

- C56v3-01: needed for the startup check. Fix in build (scan and `end` test "holds a terminal record"); extend T-24.
- C56v3-02: overtaken by 7.2. C56v3-03: carried by 7.1; close on review of this draft.
- C56v2-02 still applies: the startup notice write uses the remaining startup budget.
- Items 1 and 3 to 6 may be built under their own conditions and re-estimate; keep the startup treatment of item 2 separable. Item 6 text must state the CR-56 rule only.

### 7.4 Follow-up changes to passed CR-56 items (not approved)

Your G2 pass of items 1 and 3 to 6 stands. These later answers need a follow-up change, with design, review and your approval (G3 for lost-game behaviour). Item numbers are from CR-56 section 10.

| Passed work | Change needed | From |
|---|---|---|
| Void offer when nothing is readable: design 5.2, tests T-6 (rows-empty part) and T-14 | Declare the game lost: no void entry; game removed, file to the damaged folder, lasting message | SRC-DB-20 |
| T-6, rows-full part (`k = 0`, database holds moves) | At start the outcome stays "unchanged" (7.2 point 5). CR-56 5.2 treats those moves as coming from rejected history, so "readable in the database" must be defined (8.2) | SRC-DB-20 |
| Item 4 (restore): a rejected journal is left for "the next resume"; `k = 0` cases | The next start handles it, including 7.2 point 6 | SRC-DB-10, -20 |
| Item 5 (saved message) | The lost-game message needs a place that survives removal of the game | SRC-DB-11; DAT-56 |
| Item 6 (document changes): DAT-7 text and its CR-54 case "the void offer appears" | Apply item 6 as the CR-56 rule only; then amend by CF-20 | SRC-DB-20 |
| Items 1 and 3 | No change identified | |

## 8. Follow-up questions: answered

| # | Your answer | Applied in |
|---|---|---|
| UQ-1 | A: games already in the database catch up; untracked-started games are never saved | DAT-41, -58 |
| UQ-2 | B: a saved unfinished game is not reopened untracked | DAT-21, -57; 7.2 point 2 |
| UQ-3 | B, with your message (SRC-DB-18) | DAT-20, -33, -59; CF-25 |
| UQ-3 (first launch) | Retry or quit for a full disk, as stated to you; applies unless you say otherwise | DBQ-19 |
| UQ-4 | A: offered once confirmed, only if you choose | DAT-46, -59, -60 |
| UQ-5 | A: nothing readable means lost | DAT-36; 7.2 point 6; 7.4; CF-20 |

### 8.1 Safe defaults (stand unless you object; each still needs its stage approval)

| Ref | Default | After your answers |
|---|---|---|
| DBQ-1 | About 1.5 s analysis-mark delay is a named limit under `.146`; measure; not accepted for release without your ruling | Unchanged |
| DBQ-2 | Game-ending list as in section 2 | Unchanged |
| DBQ-3, -5 | Finished game shows "waiting to save", retries, shows result and ratings once saved, from stage 1. "Not saved" only for disk full or read-only | "Not saved" widened to untracked new games (AC-7) |
| DBQ-4 | Leave or quit at any time; quit within 5 s (`ESTIMATE`); saved later from the log | Stage 1: DAT-53, -54. Quit warns first if untracked data exists (DAT-42) |
| DBQ-6, -7 | Disk mode after one failed write and one failed retry with a full, read-only or permission cause. If only the database is unwritable, moves stay logged and are not called lost | See AC-9, AC-14. During SRC-DB-13/-15 untracked games nothing is recorded, as you worded it. "Immediately" in DAT-60 means no further waiting once the cause is established; whether the one retry is part of establishing it is open (DP-4) |
| DBQ-8 | When the disk returns, save automatically, manual retry too | Scope settled by SRC-DB-16 |
| DBQ-14 | A log held by another running front-end is left to it | In DAT-20 |
| DBQ-15 | Check at every start; viewing allowed, marked possibly out of date | In DAT-20, -33; CF-14 |
| DBQ-16 | Keep trying to reconnect, at most every 5 s; never a second writer beside a stuck one | Unchanged |
| DBQ-17 | Scripted run: after the cycle, message and exit 3; resumable (G3) | Stage 1 form: after up to 5 s (DAT-54). No automatic untracked start |
| DBQ-18 | Internal constants until measured; `config.toml` keys later (G3) | Unchanged |
| DBQ-19 | Import, restore, backup, upgrade: no automatic repeat. First launch: cycle, then retry or quit. Background work: silent | First launch on full disk: retry or quit. Same default for other first-launch failures (8.2) |
| DBQ-20 | Damaged or missing database while running: no reconnect or repair; keep the move log; restore or start fresh at next start | New untracked games allowed meanwhile and at start (SRC-DB-15, -18, -19) |

Closed: DBQ-9, -10 by SRC-DB-14; DBQ-11 by SRC-DB-15, -17; DBQ-12 by SRC-DB-13, -18; DBQ-13 by SRC-DB-11, -12. DBR-09: for a lost game the side effects of a set-aside log (out-of-order rating, stuck slot) end, because it is removed. They remain for a log held by another front-end or left unchanged (7.2 point 5): later games can be rated first, and a left-unchanged game keeps its slot until voided. CF-22 remains.

### 8.2 Open points left by the answers (design, owner system-architect, before the stage shown)

No decision is made here. Any that changes what you see comes back to you.

| ID | Point | Proposed default | Stage |
|---|---|---|---|
| DP-1 | A damaged or missing database may give no player list, yet untracked play is allowed at once | Temporary players, never saved; confirm with you at design | 6 |
| DP-2 | First launch failing for a reason other than a full disk | Retry or quit, as for a full disk | 6 |
| DP-3 | A pre-upgrade backup or upgrade that fails | Approved retry or exit stands (CF-26) | 6 |
| DP-4 | When a full or read-only disk, and "no write permission", count as established and confirmed | As a read-only disk, after one failed retry | 6 |
| DP-5 | What makes database moves "readable" when the history file is rejected from its first record | Until defined, leave unchanged (7.2 point 5) | 3 |
| DP-6 | C3-01: show which game blocks later endings; C3-03: one 5 s budget | See section 4, stage 1 | 1 |
| DP-7 | Is a game whose Player is unknown after a restore "lost"? Restore keeps a journal with missing Players in `journal/unrestored/` (Store SDD 3.11.10, per review FC-05), another backup may hold the Player, SRC-DB-12 does not name the case, and DAT-20 has no outcome for an unrestored journal | Until settled, keep the journal and declare nothing lost | 3 |

**Assumptions.** A-1: manual retry runs the whole cycle. A-2: "10 retries" is after the first try. A-3: one health cycle and message sequence per process, not per write. A-4: "any attempt to write" means database writes. A-5: background writes show no message.

## 9. Review disposition

| Finding | Where handled |
|---|---|
| DBR-01 | Section 7; CR-A to -G |
| DBR-02 | DAT-32, CF-09, PV-DB-07 |
| DBR-03 | Stage 3: DAT-20, -33, design conditions, PV-DB-22 |
| DBR-04 | DAT-26 (retry owner), DAT-50 (ordering), DAT-51 (state of a waiting game); PV-DB-20, 29 |
| DBR-05 | DAT-27, PV-DB-21 |
| DBR-06 | Stage 6 conditions and spike; CF-04, CF-23; TBC-DB-2 kept open |
| DBR-07 | DAT-40, CF-24, PV-DB-25; tracked as `.160` |
| DBR-08 | DAT-24 restores proposal S2 to stage 1; PV-DB-19 |
| DBR-09 | Section 8.1 note (claim narrowed), CF-22, DAT-50 limit |
| DBR-10 | CF-16, CF-17 |
| DBR-11 | Splits DAT-28 to -31, -41; DAT-31 |
| DBR-12 | Sections 4 and 11; CF-08 now listed in approval step 1 |
| Section 2 fidelity items | "Restart" (DAT-18); derived label (DAT-39); "ending action is recorded" (DAT-17); wider than words and exceptions (DAT-20); DBQ-3 treated as settled |

### 9.1 Re-review of v0.2 (review section 7)

| Finding | v0.3 change |
|---|---|
| DBR2-01 | DAT-24 bounds the lock wait, lists writes and exclusions; DAT-55; PV-DB-19 corrected |
| DBR2-02 | DAT-50, -51; CF-06 stage 1 redline; PV-DB-29 |
| DBR2-03 | DAT-14, -32 moved to stage 1, with the alternative limit in 0.1 row 4 |
| DBR2-04 | DAT-52; PV-DB-30 |
| DBR2-05 | DAT-53, -54 and table; DAT-17 reworded; DAT-22 exception at stage 6; CF-16, -17; PV-DB-31 |
| DBR2-06 | Section 7.2 rewritten with disclosure and no open marker inside the text; DAT-20, -56 |
| 7.5 | UQ-1 to UQ-5 wording, scope and recommendations; first launch on its own line |

Design that follows stage 1 text approval: review 7.6.

### 9.2 Re-check of v0.3 (review section 8)

| Note | v0.4 change |
|---|---|
| C3-01 | Limit added to 0.1; design point under stage 1 and DP-6 |
| C3-02 | DAT-54 message says saving "will be tried again later" |
| C3-03 | Design point under stage 1 and DP-6 |

## 10. Verification cases (all proposed, Not Run)

U unit, I integration, E end to end; T test, D demonstration. Timed cases use an injected clock with short values plus one run at default values. Timing tolerance **TBR-DB-2** (SE; before stage 2 test design); move-delay margin **TBR-DB-3** (SA, SE; before stage 1 test design). Process kill and injected errors are not power-loss evidence.

| ID | For | Method | Procedure | Pass criteria |
|---|---|---|---|---|
| PV-DB-01 | DAT-9 | T/I | Another process holds the write lock 60 s; ordinary moves in two games | Each move acknowledged after log flush, within NFR-8 plus margin; no database wait; each saved once, in order, after release |
| PV-DB-02 | DAT-9 | T/I | Stall the writer 60 s; also fail a log flush | As above; a move whose flush failed is not acknowledged |
| PV-DB-03 | DAT-10 | T/I | Inject busy, writer lost, full backlog on apply; busy on finalize of a mating move | Session stays open; moves remain logged; message per DAT-52; database matches log after recovery |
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
| PV-DB-15 | DAT-20 | T/I | Restart: database busy; log held by live front-end; nothing waiting | Busy: closed, nothing dropped, retry and quit offered (from stage 6 also untracked new games, PV-DB-32). Held: left alone, others enabled. Nothing waiting: NFR-1 met |
| PV-DB-16 | DAT-21 | T/I full and read-only volumes; D/E | Fill or lock the disk mid-game | Message stays visible; play continues; earlier saved data undamaged |
| PV-DB-17 | DAT-22 | T/E per front-end | Finish untracked games | "Not saved" mark everywhere the result appears |
| PV-DB-18 | DAT-23, -41, -49 | T/I | Free the disk with app open; close first in a second run; keep only the database unwritable | Open: eligible games saved once, log before database (only games with a database record). Closed: no rating or statistic change. Database never ahead of log |
| PV-DB-19 | DAT-24, -55 | T/I | Each listed write under a held lock, with another game moving; release before and after 5 s | Lock wait per try at most 0.25 s (commit and drain time recorded separately); other work runs between tries; failure reported after about 5 s; excluded writes unchanged |
| PV-DB-20 | DAT-26, -50 | T/I | Leave or close a waiting game; end a second game sharing a rated player; release; repeat across a restart | Saved without resume; finalized in end-time order; the later one never first |
| PV-DB-21 | DAT-27 | T/I | Make every database read fail; end a game each way | Ending record is in the log; saved after recovery |
| PV-DB-22 | DAT-20, -33 | T/I per front-end | Queued apply for an unfinished game; spent scan budget; failing scan | Check stays closed; listed commands refused, allowed ones work (untracked new game from stage 6); opens by retry |
| PV-DB-23 | DAT-34, -35 | T/I,E | Bad record: after valid prefix; prefix ends the game; database busy; kill during rebase | Prefix only saved; original bytes retrievable; message with count and any result and rating; applied once; busy leaves pending |
| PV-DB-24a | DAT-36, -56 | T/I,E | Database passes a write check; save fails for a cause specific to one game (unknown player after restore is excluded until DP-7 is settled) | Told; removed; no rating change; file byte-identical in damaged folder; slot free; message persists across a kill until dismissed; other games unaffected |
| PV-DB-24b | DAT-37 | T/I,E | Database busy, locked, full, I/O error or unavailable, including with an unreadable history file | Nothing declared lost, removed or moved |
| PV-DB-24c | DAT-36, -56 | T/I,E | Database works and is readable; neither it nor the history file holds a readable game | As 24a; no void offer |
| PV-DB-24d | 7.2 point 5 | T/I,E | History file unreadable; working database holds moves ("readable" per DP-5, to be settled before this stage's decision) | Both unchanged; user told |
| PV-DB-25 | DAT-40 | T/I two processes | Block heartbeat writes over 30 s with unsaved games; second front-end tries restore, import, start fresh | All refused |
| PV-DB-26 | DAT-42, -43, -48 | T/I,E; D | Untracked game: close tab and reopen; quit; kill | Tab: data present. Quit: warning names losses. Kill: tracked game at last recorded move, unfinished, ratings unchanged |
| PV-DB-27 | DAT-44, -45 | T/I,E | Start on a full and on a read-only volume with waiting history | Message as worded; new untracked games offered once confirmed and started only on choice; first launch with a full disk: retry or quit; saved games not reopened; waiting history files and database files compared before launch and again just before the repair: unchanged; writes allowed only after the database can be written; saved once after repair and per DAT-20 |
| PV-DB-28 | DAT-46, -47, -60 | T/I,E | During each failure type, start new games; try analysis with mark, player and settings changes | New games offered only at the DAT-60 point and started only on choice, marked untracked; the others refused with reason |
| PV-DB-29 | DAT-50, -51 | T/I per front-end | On a waiting game try move, takeback, reset, void, analysis, resume, a new game in its slot; try from a second front-end | Each refused with reason; resume shows "waiting to save"; nothing changed |
| PV-DB-30 | DAT-52 | T/I,E | Delay saving past 30 s; stop it with a non-busy error | Message says delayed or stopped and names the game; play continues; no delayed message before 30 s |
| PV-DB-31 | DAT-53, -54 | T/E per run form; D | Each row of the DAT-54 table, with a stuck write for quit and stop | Quit or stop within 5 s; message and exit status as tabled; ending is in the log and saved at a later run |
| PV-DB-32 | DAT-59, -60 | T/I,E | Start with the database busy, not responding, damaged, missing, without write permission; first launch | Message states a database error, games not saved, ratings not updated; offer appears at the DAT-60 point (no permission per DP-4); started only on choice; waiting history files compared before launch and just before recovery: byte-identical (full or read-only disk is PV-DB-27); writes allowed only after the database can be written; first launch with these causes: retry or quit (proposed, DP-2) |
| PV-DB-33 | DAT-57, -58 | T/I,E | During each failure try to reopen a saved unfinished game; play an untracked new game; recover with the app open; restart | Reopen refused with reason; open games continue; untracked-started game never saved or rated; eligible games catch up |

Validation (D, you): walk through busy, unresponsive, lost-game and disk-full scenarios with final wording.

## 11. Gate classes and approval order

Estimates under SWE-001; the human gate is yours. Each requirement change needs your approval; each design needs independent review first.

| Order | Ask | Items | Gate |
|---|---|---|---|
| 0 | Confirm the section 3 rows not covered by item 0. SRC-DB-1, -2, -3, -6 are recorded as confirmed with stage 1 (history) | remaining SRC-DB rows (TBC-DB-1) | record check |
| 1 | **Done, history:** stage 1 passed 2026-12-04 and registered as CR-58; corrections tracked on `chess-a0r.3.154.1` | DAT-9, -10, -14, -17, -24 to -27, -32, -50 to -55; CF-06, -08, -09, -10, -13, -16 to -19 | G2; G3 (passed) |
| 2 | Stage 2 | DAT-11 to -13, -15, -28 to -31; CF-08, -09 | G2; G3 any config keys |
| 3 | Startup check; pass redone item 2 and the CR-56 follow-up (7.4) | DAT-20, -33 to -37, -56; CF-01, -02 (lost game), -05, -06, -14, -15, -20 to -22 | G3 (item 2 rebuild part G2) |
| 4 | Retries for actions and endings | DAT-16, -38; CF-07, -17 | G2; G3 retry command and exit status |
| 5 | Stuck-call spike, then reconnect | DAT-18, -19, -39, -40; CF-16, -24 | G2; G3 exit behaviour |
| 6 | Volume spike (run early); accept CF-01 as text; settle DP-1 to -4 | DAT-21 to -23, -41 to -49, -57 to -60; CF-01 to -06, -16, -17, -23 to -26 | G3 (requirement change before design) |

Stage 3 needs only a retry and Quit screen.

## 12. Self-check, trace and open items

- **Self-check (not independent):** DAT-9, -17, -20, -24, -34, -36, -41, -44, -48, -51 to -53 still carry several clauses or actions; split at registration. Timing values sit inside DAT-24, -28, -29, -13. "Clearly marked", "tell the user" and "disk or database failure" need exact definitions (the last: DAT-60, DBQ-6). DAT-15 awaits DBQ-18; DAT-18 awaits the spike; DAT-59 and -60 carry several cases; split at registration. No hazard, accessibility or use-case update was done.
- **Trace:** parents NFR-1, -2, -8, -9, RULE-5, GAME-4, ELO-1, DAT-3 to -7, PLAT-4, CLI-5. Not yet updated: functional decomposition, architecture 4.8, 5.5, 5.7, 7.6, D-14/80/82/89/145, SDDs (store, app, cli, server, ui, desktop-tauri), use cases, test strategy. Every proposed DAT has at least one PV case; none has been run. Allocation unconfirmed.
- **Open:** TBC-DB-1 (coordinator; step 0; rows other than SRC-DB-1, -2, -3, -6). TBC-DB-2 (system-architect; before stage 6). TBR-DB-1 (SA, SE; each merge). TBR-DB-2 (SE; stage 2 test design). TBR-DB-3 (SA, SE; stage 1 test design). TBR-DB-4 quit time limit (SA, SE; stage 1 design). DP-1 to -7 (system-architect; stage shown in 8.2). CR numbers (PM; change request). Count: 2 TBC, 4 TBR, 7 design points, no unanswered question.
- **Not verified:** source-code behaviour is taken from the proposal, the review and CR-56 and was not re-read by me; behaviour on full or read-only volumes, stuck calls and power loss `[UNV]`; requirement text was read from the working tree with uncommitted changes.
