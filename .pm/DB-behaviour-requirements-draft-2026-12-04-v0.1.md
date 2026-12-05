# Database behaviour: proposed requirements and verification

**ID:** DB-SE-REQ-01 (local) · **Version:** 0.1 DRAFT · **Date:** 2026-12-04 · **Owner:** systems-engineer · **Stance:** Engineer (not reviewed)
**Beads:** `chess-a0r.3.154`; related `.146`, `.157`. **Background:** `.pm/DB-write-retry-health-proposal-2026-12-03.md` (the "proposal").
**Status:** Draft. Nothing is approved, registered or baselined. No baselined document or code was edited. Nothing was built, run or measured.
**IDs:** `DAT-9` to `DAT-23` are **proposed**. A search of `docs/`, `RELEASE_NOTES.md` and `.pm/` found no earlier use. `SRC-`, `PV-`, `CF-`, `DBQ-` and `A-` IDs are local to this file. No CR or `GATE-` number is allocated.

## 1. What you decided (source record)

Your words were read in the bead description and comments. For items marked "letter", the bead records your reply letter and the recorder's summary of the option. I have not seen the option wording shown to you (**TBC-DB-1**, owner: coordinator, close before any requirement approval).

| ID | Your words (verbatim) | Recorded meaning (bead comment) |
|---|---|---|
| SRC-DB-0 | "I would like the architect to think a little bit more about this timing issue. If the database is busy during any attempt to write, the writer should silently retry some configurable number of times (say 10) before letting the user know the database is unresponsive. Upon informing the user, the system should investigate the health of the database and inform the user what the state of the database is. If the database is busy but otherwise healthy, the writer should inform the user the database is busy and wait some amount of time and try again. If the database remains busy, the system should wait and try two more times and if after waiting and trying three times, the database is still busy, the system shoudl inform the user and wait for the user to manually invoke the system to try writing to the database again. If the database is found to be unresponsive, the system should try to reconnect to it or restart it and try writing again (following the response process above). If the database cannot be reconnected or restarted for any reason, the system should inform the user and gracefully exit the application." | A request for analysis. The last sentence is replaced by SRC-DB-7 |
| SRC-DB-1 | "A" (letter) | An ordinary move never waits for the database; fix this first |
| SRC-DB-2 | "B" (letter) | For a game-ending move, wait for the database before showing the result; the final move is confirmed; result and ratings appear together once saved; retry rules apply while waiting |
| SRC-DB-3 | "A" (letter) | Deliver in stages |
| SRC-DB-4 | "A" (letter) | First try plus 10 silent retries (0.25 s lock wait, pauses 0.2 to 1 s, about 11 s); message and health check (up to 2 s); if busy but healthy, three rounds of "wait 10 s, try once" (about 44 s); then manual retry. Adjustable; tune after measuring. CR-53 analysis-mark rule unchanged for now |
| SRC-DB-5 | "A" (letter) | First message says the database is not responding yet and is being checked; "unresponsive" only after the check. Wording settled in screen design |
| SRC-DB-6 | "A" (letter) | Saving of already-played moves keeps retrying by itself while other actions wait for a manual retry. A game-ending result still shows only once saved |
| SRC-DB-7 | "B. Additionally, if the database is unresponsive all the way until the application is closed, then, upon the next time the app is opened, it should check the move log for any uncommitted data for the database and first reconcile that before allowing the user to start or continue any games." | B = if reconnect fails, stay open with a warning and keep playing from the move log |
| SRC-DB-8 | "A. In the case of disk full or read-only, the application should inform the user that moves, stats, etc. are no longer being tracked because of the disk state, but allow any games to continue." | Conflicts with NFR-2 and journal-before-acknowledgement |
| SRC-DB-9 | "A" (letter) | A game that ends while the disk is full or read-only shows its result marked "not saved"; ratings unchanged unless the disk is fixed while the app is still open, then the app tries to save it. Architect to confirm unsaved moves can be held in memory and written later |

All are **direction only**. Your CR-53 G2 statement ("... still stands for the brand build with the shared-writer limit", read by the recorder as "branch build") does not approve any of this.

## 2. Terms

- **Move log:** the per-game move journal (architecture 7.6).
- **Ordinary move:** a move that does not end the game.
- **Game-ending action:** a step that ends a game with a result or abort. Its exact list is DBQ-2.
- **Saved:** committed to the database. A move in the move log is durable but may not yet be saved.
- **Untracked:** accepted while disk full or read-only prevents writing it to disk; held in memory only.

## 3. Proposed requirements by stage

Stages 1 to 4 follow the proposal's B1 to B4, changed where your answers differ. Stage 5 (disk full or read-only) is my addition: the proposal had no such stage. All times are untested estimates, **TBR-DB-1** (owner: SA and SE; close after measurement, before each stage merges). Priority: Must (TBR). Level: system. Allocation (TBC by SA): `chess-store`, `chess-app`, front-ends.

| Stage | Proposed ID | Statement | Rationale | Source | Cases |
|---|---|---|---|---|---|
| 1 | DAT-9 | When an ordinary move has been written and flushed to its move log, the Game shall acknowledge and show the move without waiting for any database operation. | A busy database must not delay play; brings behaviour to architecture 4.8 | SRC-DB-1; NFR-2 | PV-DB-01, 02 |
| 1 | DAT-10 | If a database write fails or is delayed after a move is in the move log, the Game shall keep that game session open with the move kept. | Today a Busy finalize or a failed apply ends the session (`.157`; FND-DB-02, -03; source reading, not run) | SRC-DB-1, -2; arch 5.5 | PV-DB-03 |
| 2 | DAT-11 | When a database write finds the database busy, the Game shall retry it up to 10 times after the first try, with a lock wait of at most 0.25 s per try and pauses growing from 0.2 s to 1.0 s, before showing any database message. | Short locks stay unseen | SRC-DB-0, -4 | PV-DB-04 |
| 2 | DAT-12 | When the silent retries are used up, the Game shall tell the user that the database is not responding yet and is being checked, check its health within 2 s, and then tell the user the state found, using "unresponsive" only if the check finds it so. | Accurate message | SRC-DB-0, -5 | PV-DB-05 |
| 2 | DAT-13 | If the health check finds the database busy but healthy, the Game shall make up to three further rounds, each a 10 s wait and one try, and then tell the user and offer a manual retry; a manual retry starts the cycle of DAT-11 again (A-1). | Bounded automatic effort | SRC-DB-0, -4 | PV-DB-06 |
| 2 | DAT-14 | While already-played moves are not yet saved, the Game shall keep trying to save them without a user action, including while other actions wait for a manual retry. | NFR-2 "written once it becomes available" | SRC-DB-6; NFR-2 | PV-DB-07 |
| 2 | DAT-15 | The Game shall make the number of silent retries and the lock wait, pauses, health-check limit, round wait and number of rounds adjustable without changing program logic (where: DBQ-18). | Tuning after measurement | SRC-DB-0, -4 | PV-DB-08 |
| 3 | DAT-16 | When a database write needed by a user action finds the database busy, the Game shall apply DAT-11 to DAT-13 to it, except the analysis-mark save, which keeps the CR-53 rule. | One behaviour for all writes | SRC-DB-0, -4 | PV-DB-09 |
| 3 | DAT-17 | When a game-ending action occurs, the Game shall confirm the final move at once and shall show the result and the rating changes together only after both are saved, applying DAT-11 to DAT-13 while it waits. Exception: DAT-22. | Your choice B | SRC-DB-2, -6 | PV-DB-10, 11 |
| 4 | DAT-18 | If the health check finds the database unresponsive, the Game shall try to reconnect to the same database and, on success, write again under DAT-11 to DAT-13; reconnecting shall not create, replace, repair or delete a database or move log. | Safe recovery (FND-DB-04) | SRC-DB-0 | PV-DB-12 |
| 4 | DAT-19 | If reconnecting fails, the Game shall stay open, warn the user that the database cannot be reached, and let play continue with moves kept in the move log. | Replaces "gracefully exit" | SRC-DB-7 | PV-DB-13 |
| 4 | DAT-20 | At start-up, the Game shall check the move logs for data not yet saved and save it to the database before it allows the user to start or continue any game. | No play on a database that lags the move log | SRC-DB-7 | PV-DB-14, 15 |
| 5 | DAT-21 | While a full or read-only disk prevents moves or statistics from being recorded, the Game shall tell the user that they are no longer being tracked because of the disk state, and shall let games continue. | Your choice A | SRC-DB-8 | PV-DB-16 |
| 5 | DAT-22 | When a game ends while a full or read-only disk prevents saving it, the Game shall show the result clearly marked "not saved". | The user sees the outcome and its status | SRC-DB-9 | PV-DB-17 |
| 5 | DAT-23 | The Game shall leave ratings unchanged for a result marked "not saved"; if the disk becomes writable while the app is still open, the Game shall try to save the game and, only once saved, apply its rating changes and statistics once. | No rating without a record | SRC-DB-9 | PV-DB-18 |

DAT-23 depends on holding unsaved moves in memory and writing them later: **TBC-DB-2** (owner: system-architect; close before stage 5 requirements are approved). It affects record order, sequence numbers (D-82) and finalize order (D-72).

**Assumptions.** A-1: after a manual retry the whole cycle runs (proposal AMB-5; your words do not say). A-2: "10 retries" means after the first try (SRC-DB-4 record). A-3: one health cycle and one message sequence per running process, not per write (proposal AMB-8). A-4: "any attempt to write" means database writes; move log failures keep today's rules except under DAT-21 (proposal AMB-7). A-5: background writes show no message of their own.

## 4. Verification cases (all proposed, Not Run)

Levels: U unit, I integration, E end to end. Method: T test, D demonstration, I inspection. Timed cases use an injected clock and short values, plus one run with the default values. Tolerance on timed results: **TBR-DB-2** (SE; before stage 2 test design). Process kill and injected errors are not power-loss evidence.

| ID | For | Method / level | Procedure | Pass criteria |
|---|---|---|---|---|
| PV-DB-01 | DAT-9 | T / I | Hold the database write lock from another process for 60 s; play ordinary moves in two games, both front of queue and queued | Every move is acknowledged after its log flush and within NFR-8 plus **TBR-DB-3** margin; no database wait in the trace; after release every move is saved once, in order |
| PV-DB-02 | DAT-9 | T / I | Hold the writer thread with a test seam for 60 s; also make a log flush fail | As PV-DB-01. A move whose log flush failed is not acknowledged (existing rule) |
| PV-DB-03 | DAT-10 | T / I | Inject busy, writer lost, backlog full, parked game on apply; busy on finalize of a mating move | Session stays open; moves remain in the log; a message names the delay or failure; after clearing the fault (or restart for a parked game) the database matches the log |
| PV-DB-04 | DAT-11 | T / U, I | Keep the lock held; count tries and measure waits | No message before 11 tries have failed; each lock wait at most 0.25 s; pauses 0.2 s growing to at most 1.0 s; with defaults first message at about 11 s |
| PV-DB-05 | DAT-12 | T / I | Make the database in turn lock-held, stalled, and healthy again by the check | First message does not say "unresponsive"; check ends within 2 s; the state message matches the injected state |
| PV-DB-06 | DAT-13 | T / I; E | Lock held through all rounds; release during round 2; then manual retry | Exactly three rounds of 10 s and one try; manual retry offered at about 44 s; success ends the cycle at once; manual retry restarts at the first try; no duplicate write |
| PV-DB-07 | DAT-14 | T / I | Leave the cycle waiting for manual retry, release the lock, do nothing; also hold beyond the present 50-try park point | Played moves become saved with no user action; busy never parks a game; other user actions still wait |
| PV-DB-08 | DAT-15 | I, T / U | Set each value to a non-default and repeat PV-DB-04 and -06 | Behaviour follows each value; invalid values are rejected with a message (rule TBD with DBQ-18) |
| PV-DB-09 | DAT-16 | T / I per action | Busy during start game, register, rename, archive, settings, generate, variation, reset; repeat each; run the analysis-mark save | DAT-11 to -13 observed; each action completes once or leaves the store unchanged (DAT-7); a lost reply causes no duplicate effect; the analysis mark follows CR-53 unchanged |
| PV-DB-10 | DAT-17 | T / I, E | Hold the lock; end a game by each game-ending action; release after 20 s and after the manual-retry point | Final move shown at once; no result or rating change shown anywhere before the save; then both appear together; session never ends with an error; ratings applied once |
| PV-DB-11 | DAT-17 | T / E per front-end | As PV-DB-10 with waits longer than 10 s | No client request timeout or false "core not responding"; waiting state is visible; input gets feedback within 100 ms |
| PV-DB-12 | DAT-18 | T / I | Unresponsive database, then recoverable; database file removed, replaced, corrupt | Reconnects and saves all moves once; no file created, replaced, repaired or deleted |
| PV-DB-13 | DAT-19 | T / I; D / E | Reconnect fails; continue games; then quit | App stays open with the warning; every acknowledged move is in the log; quit completes (time limit: DBQ-4); restart shows every move |
| PV-DB-14 | DAT-20 | T / I, E per front-end | Close with unsaved moves in several logs, including two finished games against one computer Player; restart; try to start and to continue a game during reconcile | Both refused until reconcile ends; all moves saved once; finished games finalized in end-time order (D-72) |
| PV-DB-15 | DAT-20 | T / I | Restart with the database still busy; with a log that can never be applied (parked, damaged, rejected record, unknown Player); with a log locked by a live front-end; with nothing to reconcile | Expected results depend on DBQ-12 to DBQ-15 (**TBD**). With nothing to reconcile, NFR-1 still holds |
| PV-DB-16 | DAT-21 | T / I on a full test volume and a read-only one; D / E | Fill the disk mid-game; make it read-only; keep playing | Message states that moves and statistics are not tracked because of the disk state, and stays visible; play continues; no earlier saved data is damaged |
| PV-DB-17 | DAT-22 | T / E per front-end | End a game while untracked | Result shown with a visible "not saved" mark everywhere it appears |
| PV-DB-18 | DAT-23 | T / I | (a) Free the disk with the app open; (b) close the app first and restart | (a) game saved, ratings and statistics applied once, mark removed; (b) ratings and statistics unchanged; resumed state per DBQ-9 |

Validation (D / E, you): walk through busy, unresponsive and disk-full scenarios with the final message wording.

## 5. Conflicts with approved text, with proposed redlines

Approved text is not edited in place. Each redline would be added as a dated "Amended (CR-TBD)" note, with a Decision Log and RELEASE_NOTES entry. `[DBQ-n]` marks wording that depends on an open question.

| ID | Approved text (quoted or summarised) | Conflict | Proposed redline (add) | Stage, gate |
|---|---|---|---|---|
| CF-01 | NFR-2: "No completed move shall be lost after any interruption: ... After restart, each clock is restored to its last recorded value". Also: store unavailable → "the move shall still be kept and written to the store once it becomes available" | DAT-21 to -23 accept moves held only in memory. Closing, crash or power loss loses them. This is a direct contradiction. The second sentence is unaffected by stages 1 to 4 | "Exception: moves and clock values accepted while a full or read-only disk prevents recording them (DAT-21) are kept only while the app runs. They are saved if the disk becomes writable first; otherwise an interruption or close may lose them. The user shall have been told (DAT-21) `[DBQ-6, DBQ-7, DBQ-9]`." NFR-2 verification: add the same exclusion | 5, G3 (A-6) |
| CF-02 | RULE-5 (Q54): "the resumed game shall contain every move completed before the interruption, and each clock shall be restored to its last recorded value" | Same | "except moves and clock values not tracked under DAT-21; the game resumes from the last recorded move `[DBQ-9]`" | 5, G3 |
| CF-03 | Architecture principle 5: "Every state change is durable before it is acknowledged ... flushed to disk (`F_FULLFSYNC`) before the event is broadcast"; 7.6 write path step 2 | Untracked moves are acknowledged without a flush | "Except under DAT-21, where the change is acknowledged from memory and marked untracked" | 5, G2 (G3 if the log or protocol format changes) |
| CF-04 | Architecture 4.8: "If the journal write fails (disk full or read-only), the old state stays and the command returns `JournalWriteFailed`"; 5.5 row "The move isn't made"; D-80, D-82, D-89 degraded state (clocks hold, only queries, `Detach`, `Shutdown`) | For disk full and read-only, refusal and degraded state are replaced by continued play | "For disk full or read-only, DAT-21 applies instead. Other append failures keep D-82 and D-80 `[DBQ-6]`" | 5, G2 |
| CF-05 | ELO-1: "After each completed rated game, the Game computes a new rating ... and stores a rating-history entry"; DAT-3 per-game statistics | A completed game marked "not saved" changes no rating and may never be stored | "A game marked 'not saved' (DAT-22) is rated and counted only when saved (DAT-23); if never saved it changes no rating or statistic" | 5, G2 |
| CF-06 | GAME-4: an interruption "leaves the game unfinished"; one unfinished game per mode | After restart, a game whose result was shown "not saved" is unfinished again, holds the slot, and could end differently | "A game whose result was not saved is unfinished after restart `[DBQ-9]`" | 5, G2 |
| CF-07 | DAT-7: each store-changing action "shall either complete in full or leave the store as it was, and when it fails" show a message | No contradiction, but "fails" now comes after retries | "A busy database is retried under DAT-11 to DAT-13 before the action is reported as failed; the manual retry is the user's next step" | 3, G1 text with stage G2 |
| CF-08 | Architecture 5.5 `StoreBusy`: "Transparent retry once in the core, then show"; 4.8: apply retried 0.1 s → 5 s, "backlog is shown ... if it exceeds 30 s"; `busy_timeout` 5 s | New counts, 0.25 s lock wait, first message at about 11 s | Replace by reference to DAT-11 to -14; state which writes keep the 5 s wait (exclusive and open-time writes are not covered by your answers `[DBQ-19]`) | 2 and 3, G2 |
| CF-09 | D-145 and store code: transient errors never park on first sight, but a game parks after 50 failed timer retries (about 3.8 minutes; `backlog.rs`, read) | A long busy period would stop automatic saving, against DAT-14 | "A busy database does not park a game" | 2, G2 (G3 as a stored-value rule, per D-145) |
| CF-10 | CR-53 G2 (items 12 to 15): analysis-mark save keeps up to 5 retries in about 10 s, about 1.5 s per try on the shared writer. SRC-DB-4: "unchanged for now" | DAT-9 says never. A move can still wait: a move of a game whose own analysis-mark try is running waits up to about 1.5 s (handled inline). Other games' waits behind the shared writer (`.146`, about k × 1.5 s) are removed by stage 1 only if acknowledgement leaves that queue `[INF, from the proposal; not measured]` | None yet. Either record an exception in DAT-9 or change CR-53 `[DBQ-1]`. Also CF-08: two different retry rules will exist | 1, G2 |
| CF-11 | SRC-DB-0 "If the database cannot be reconnected or restarted for any reason, the system should inform the user and gracefully exit" | Replaced by SRC-DB-7 for the reconnect-failed case. The proposal still says exit (sections 3, 4.6, 4.8, Q7) | No approved text to redline. Proposal needs a superseding note. SRC-DB-0 stays verbatim | 4 |
| CF-12 | SRC-DB-0: after three rounds "wait for the user to manually invoke" | SRC-DB-6 keeps saving played moves automatically | Covered by DAT-13 and DAT-14 | 2 |
| CF-13 | SRC-DB-2 (result only once saved) vs SRC-DB-7 (keep playing when the database cannot be reached) | While unreachable, a finished game shows no result for an unlimited time | None until `[DBQ-3]` | 3, 4 |
| CF-14 | NFR-1: startup to playable ≤ 3 s (CLI ≤ 1 s), measured to "the first screen accepting input" | The gate (DAT-20) can delay play without limit | "Measured with no unsaved data. With unsaved data, the first screen shall accept input within the same limit and show that saving is in progress; games are enabled when DAT-20 is met `[DBQ-15]`" | 4, G2 |
| CF-15 | DAT-5 start-up integrity check and restore offer; DAT-6 upgrade backup | Order against the gate is not stated | "DAT-20 runs after DAT-5 and DAT-6 succeed" | 4, G1 text with stage G3 |
| CF-16 | PLAT-4 stop: "suspends each open game as an interruption (... state recorded ...), and exits with status 0" | Under DAT-21 state cannot be recorded; unsaved results are dropped. With a stuck write, exit may hang (FND-DB-05) | "If state cannot be recorded because of the disk, the server says so, and still stops `[DBQ-4, DBQ-10]`" | 4 and 5, G3 |
| CF-17 | CLI-5: headless run "shall exit with status 0 when the game reached a result"; exit 3 store error | A headless run has no one to retry by hand; DAT-17 could wait for ever; a "not saved" result has no stated class | None until `[DBQ-17]` | 3 and 5, G3 |
| CF-18 | NFR-8 100 ms feedback is stated only for engine search and analysis; architecture 4.8 and SDD-ui: 10 s client request timeout, then "core not responding" | Waits of about 44 s and longer | NFR-8: add "or while an action waits for the database". Architecture 4.8: a waiting action reports progress and is not a client timeout | 3, G2 |
| CF-19 | Architecture 4.8 "a busy or locked database never delays a move"; 7.6 steps 2 to 4 | The approved text agrees with DAT-9; the code does not (FND-DB-01, source reading) | No text change to intent. A new `chess-store` hand-off method changes 5.7 | 1, G2 |

A-6: I treat the NFR-2 and RULE-5 change as G3 because it changes what is durably stored and one-way user expectations. The bead says G2/G3. The architect should confirm.

## 6. Gaps and ambiguities: questions for you

I recommend; you decide.

| # | Question | Recommendation | Needed before |
|---|---|---|---|
| DBQ-1 | You want ordinary moves never to wait, and the CR-53 analysis-mark rule unchanged. A move can still wait up to about 1.5 s while its own game's analysis mark is being saved. Is that exception acceptable? | Accept it as a named, temporary exception; measure; not accepted for release until you decide | Stage 1 |
| DBQ-2 | Which actions count as "game-ending": checkmate and automatic draws, agreed draw, resignation, flag fall, watcher abort, the computer's move? Reset and void too? | All that give a game a result or abort it, including computer moves. Not reset or void (they follow DAT-16) | Stage 3 |
| DBQ-3 | A game ends while the database cannot be reached. Wait with no result, or show it marked "not saved"? | Wait, as your choice B says: show the final move, a "waiting to save" state and a retry. Keep "not saved" for disk full or read-only only | Stage 3 |
| DBQ-4 | May the user leave a waiting game or quit at any time, and how long may quitting take? | Yes; quit finishes within 5 s even with a stuck write; the result is saved at next start | Stage 3 |
| DBQ-5 | Until stage 3 is built, what happens when a game-ending move finds the database busy? | In stage 1: keep the session, show "saving", retry automatically, show the result once saved | Stage 1 |
| DBQ-6 | When does "disk full or read-only" mode start: on the first failed move log write, or after a retry? What about other disk errors? | After one failed write and one failed retry with a disk full, read-only or permission cause. Other errors keep today's refusal | Stage 5 |
| DBQ-7 | What if only the database cannot be written but the move log still can? | Moves stay tracked in the log. Say that statistics and results are not being saved; do not claim moves are lost | Stage 5 |
| DBQ-8 | When the disk is fixed with the app open, should moves of unfinished games also be written, and should the app notice the fix by itself? | Yes to both, in order, then tell the user; keep a manual retry too (subject to TBC-DB-2) | Stage 5 |
| DBQ-9 | The app is closed before the disk is fixed. After restart, does the game resume at the last recorded move, even if it had ended "not saved"? | Yes, unfinished, no rating effect. Tell the user where a record of this can be written; do not promise the next start can detect the loss | Stage 5 |
| DBQ-10 | Should quitting with unsaved data ask for confirmation first? | Yes in the app screens, naming what will be lost; no prompt for stop signals (PLAT-4) | Stage 5 |
| DBQ-11 | "Allow any games to continue" (disk) and "keep playing" (unreachable): may the user also start new games, open saved games, or change players and settings? Training analysis? | Only games already open continue. No new or newly opened games and no store changes. No analysis that cannot save its mark (CR-47 unchanged) | Stages 4, 5 |
| DBQ-12 | At next start the database still cannot be written (busy, unreachable, or disk full). What then? | Stay on a screen with the retry cycle, the state, and Quit. No games until reconciled, including on a full disk | Stage 4 |
| DBQ-13 | One move log can never be saved (damaged, rejected record, parked, unknown Player). Does it block all games for ever? | No. The gate is met when each log is saved or reported as set aside, kept unchanged, with the game named. Only that game stays unplayable. The DAT-7 void offer remains | Stage 4 |
| DBQ-14 | What about a move log held by another running front-end? | Not part of this start's gate; DAT-4 already refuses that game | Stage 4 |
| DBQ-15 | Run the gate at every start (also after a crash)? What stays usable during it, and what happens to the startup time limit? | Every start. Viewing stats and history allowed, marked possibly out of date. Redline CF-14 | Stage 4 |
| DBQ-16 | After reconnect fails, should the app keep trying to reconnect by itself? | Yes, at most every 5 s while moves are unsaved (matches your question 6 answer); never start a second writer while one is stuck | Stage 4 |
| DBQ-17 | Scripted (headless) runs cannot retry by hand. What do they do, and with which exit status? | After the cycle, message to standard error and exit 3; the game stays resumable. A "not saved" result also exits 3 | Stage 3 |
| DBQ-18 | "Configurable": by you in `config.toml`, or only by the developers? | `config.toml` keys with checked ranges, after measurement (public surface, G3). Internal constants until then | Stage 2 |
| DBQ-19 | Do the retry rules cover import, restore, backup, upgrade, first launch and background analysis writes? | Import, restore, backup, upgrade: no automatic repeat, report and let you repeat. First launch: busy cycle, then manual retry or quit. Background: silent | Stage 2 |
| DBQ-20 | Does your "A" on the question about disk full also cover a damaged or missing database found while the app is running (proposal Q8)? | Yes (TBC-DB-1): stop database writes, keep the move log, tell the user, restore or start fresh at next start | Stage 4 |

## 7. Gate class and order of approval

Gate classes are estimates (SWE-001); the human gate is yours. Every requirement addition or amendment also needs your approval under change control. Each design needs independent review first.

| Order | Ask | Items | Gate |
|---|---|---|---|
| 0 | Confirm section 1 records your choices (TBC-DB-1) | SRC-DB-0 to -9 | none (record check) |
| 1 | Answer DBQ-1 and DBQ-5; approve stage 1 text | DAT-9, DAT-10; CF-10, CF-19; PV-DB-01 to -03 | G2 for design |
| 2 | Answer DBQ-18, DBQ-19; approve stage 2 text | DAT-11 to -15; CF-08, CF-09, CF-12; PV-DB-04 to -08 | G2; G3 for the park rule and any `config.toml` keys |
| 3 | Answer DBQ-2 to -4, DBQ-17; approve stage 3 text | DAT-16, -17; CF-07, CF-13, CF-17, CF-18; PV-DB-09 to -11 | G2; G3 for a public retry command and exit status |
| 4 | Answer DBQ-11 to -16, DBQ-20; architect spike on stuck calls; approve stage 4 text | DAT-18 to -20; CF-11, CF-14 to -16; PV-DB-12 to -15 | G3 |
| 5 | First, confirm you accept the NFR-2 exception (CF-01) with TBC-DB-2 answered; answer DBQ-6 to -11; then approve stage 5 text | DAT-21 to -23; CF-01 to -06, CF-16; PV-DB-16 to -18 | G3 (requirement change before design) |

The startup gate (DAT-20) does not depend on reconnect. It could move earlier if the architect agrees.

## 8. Self-check, trace and open items

- **Self-check (not independent):** DAT-11, DAT-13 and DAT-23 carry more than one value or action and may need splitting. DAT-11 and DAT-12 state timing values inside the statement (TBR-DB-1). DAT-15 and DAT-18 are not fully testable until DBQ-18 and the stuck-call spike. "Clearly marked" and "tell the user" wording waits for screen design. No hazard, accessibility or use-case update (`docs/use_cases/`) was done.
- **Trace:** parents NFR-2, NFR-9, RULE-5, DAT-5, DAT-7. Downstream, not yet updated: functional decomposition, architecture 4.8, 5.5, 5.7, 7.6 and D-80/82/89/145, SDDs (store, app, cli, server, ui, desktop-tauri), use cases, test strategy. Without a verification case: none of DAT-9 to -23. Allocation: unconfirmed for all.
- **Open items** (owner; close by): TBC-DB-1 (coordinator; before step 1). TBC-DB-2 (system-architect; before step 5). TBR-DB-1 timing values (SA, SE; before each merge). TBR-DB-2 timing tolerance (SE; before stage 2 test design). TBR-DB-3 move-delay margin (SA, SE; before stage 1 test design). DBQ-1 to -20 (Brian; at the step shown). CR numbers (PM; at change request).
- **Not verified:** the proposal's source readings and findings FND-DB-01 to -06 were not re-checked by me except the 50-retry comment in `backlog.rs`; requirement and architecture text was read in the working tree with uncommitted changes.
