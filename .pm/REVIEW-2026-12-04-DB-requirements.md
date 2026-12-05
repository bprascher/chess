# Review: database behaviour requirements draft (DB-SE-REQ-01 v0.1)

**Date:** 2026-12-04 · **Reviewer:** system-architect, fresh invocation (wrote neither the draft nor the proposal) · **Stance:** Review Board; sections 3 to 5 add architect advice and questions · **Beads:** `chess-a0r.3.154`
**Input:** `.pm/DB-behaviour-requirements-draft-2026-12-04.md`, sha256 prefix `8620c229`.
**Method:** desk check against the bead description and comments, the proposal, `docs/requirements.md`, `docs/architecture.md`, CR-56 design v0.3 and its review, and targeted source reading of the working tree (uncommitted changes included). Nothing built, run or measured.
**Evidence:** `[OBS]` read, `[INF]` inferred, `[UNV]` unverified. Finding IDs `DBR-` are local.
**Gate:** the follow-on designs are at least G2, parts G3 (section 4). No `GATE-` ID allocated. This review approves nothing.

## 1. Verdict

**Rework to v0.2 before any requirement or design approval.** The question round in section 5 can go to Brian Prascher now. No Blocker; 8 Major, 4 Minor.

## 2. Fidelity to the recorded words

SRC-DB-0, -7 and -8 match the bead text. The letter answers match the bead comments. The option wording behind the letters is not on record here either, so TBC-DB-1 stays open.

| Item | Result |
|---|---|
| Stage 1 content | **Lost** (DBR-08) |
| SRC-DB-0 "try to reconnect to it or restart it" | DAT-18 keeps only "reconnect". Say that "restart" means a new database worker only after the old one has ended (proposal 4.5) |
| DAT-18 "shall not create, replace, repair or delete" | Not your words. Sound safety rule; label it as derived by the architect |
| SRC-DB-2 "final move is confirmed" | DAT-17 applies it to every game-ending action. Resignation, flag fall, abort and agreed draw have no final move; reword to "the ending action is recorded" |
| SRC-DB-7 "if the database is unresponsive all the way until ... closed" | DAT-20 checks at every start. Right in practice (the app cannot know without checking), but say it is wider than the words |
| SRC-DB-7 "before allowing the user to start or continue **any** games" | DBQ-13 and DBQ-14 recommend exceptions. They must be presented as departures from your words |
| SRC-DB-8 "allow **any** games to continue" | DBQ-11 recommends "only games already open". A reading, correctly asked |
| DBQ-3 | Largely answered already: SRC-DB-2, and the SRC-DB-6 record "a game-ending result still shows only once saved". Treat as a confirmation, not an open choice |

## 3. Findings

| ID | Sev | Finding | Required action |
|---|---|---|---|
| DBR-01 | Major | **CR-56 is absent.** The draft does not mention the CR-56 design, `.137.10`, review section 5.4, or (recorded about the same time) Brian's G2 pass of items 1 and 3 to 6 with item 2 held for the startup rule. Conflicts missed: item 2 against DAT-20; CR-56 `Waiting` (no result shown for a resumed ended game) against DAT-22; a rebase needs a saved notice first, so a damaged game cannot continue on a full disk, against DAT-21 | Add a CR-56 section and conflict rows; see 3.3 |
| DBR-02 | Major | **A second parking limit breaks DAT-14 and DAT-19.** Besides the 50-try cap (CF-09), the backlog parks a game at 256 batches, or refuses at 4 096 in all. The source estimates about 4 minutes of a stalled database for a timed game (one clock batch a second) `[OBS backlog.rs; estimate, not measured]`. A parked game is not retried | Extend CF-09, DAT-14 and PV-DB-07: an outage of any length must not park a game. Design a bound (for example, drop the queue and re-read the move log) |
| DBR-03 | Major | **The startup gate cannot rely on today's scan report.** For an unfinished game, the scan reports `Reconciled` even when the apply was only queued: the apply outcome is dropped for non-terminal journals `[OBS recover.rs, Fate::Interrupted]`. CR-56 `Recovered.end = Open` does not separate this either. The draft also does not say which other commands wait | Each log needs an explicit state: saved, pending, held by a live process, set aside. Gate enforced in `chess-app` (not per front-end), closed if the scan itself fails. While closed, block start, resume, reset and import; keep restore and start fresh (DAT-5), viewing and Quit. The 10 s scan budget means "pending" is normal on a slow start, so the gate needs its own retry |
| DBR-04 | Major | **Nothing retries a game ending once its session is gone.** The backlog holds move batches only; finalize and abort are direct calls from the session `[OBS session.rs persist_step]`. If the user leaves a waiting game (DBQ-4) or closes the tab, the result waits for a resume or restart `[INF]`, against DAT-14 and DAT-23 | Give pending endings an owner in the core that outlives the session and finalizes in end-time order (D-72) |
| DBR-05 | Major | **A game ending needs database reads before its end record is written.** The content hash and the analysis flag are read from the database first `[OBS session.rs persist_step, content_hash]`. If those reads fail (unreachable, possibly read-only volume `[UNV]`), the end record is not journaled, and DAT-17, -19 and -22 cannot be met | Cache those values when the session opens; add a case with all reads failing |
| DBR-06 | Major | **TBC-DB-2 and its conflicts are incomplete** (details in 3.1). CF-04 misses D-82 (a poisoned writer can only be left by releasing the lock). No row for D-14 / RULE-5 Q66 / NFR-2 "closed browser tab": today a closed tab suspends and ends the session, which would discard untracked moves although the app is still running | Add the rows and conditions; keep TBC-DB-2 open until the spike |
| DBR-07 | Major | **FND-DB-06 is not carried.** With "stay open", a process that cannot write its heartbeat for 30 s counts as dead, which could let another front-end restore, import or start fresh while this one holds unsaved games `[OBS coord.rs is_live; consequence UNV]` | Add a requirement or a stage 4 design condition and a case; record the finding in the tracker if it is not there |
| DBR-08 | Major | **Stage 1 is smaller than the proposal stage 1 that Brian chose ("A", questions 1 and 3).** The proposal's B1 also shortens the lock wait of the other existing writes and repeats them off the shared writer (S2), so they cannot hold moves. The draft's stage 1 has only DAT-9 and -10. SRC-DB-3 says stages follow the proposal "changed where your answers differ"; no answer removed S2 | Restore S2 to stage 1, or ask for the change explicitly. Also bears on `.146` |
| DBR-09 | Minor | A set-aside log (DBQ-13) has two effects not stated: later games are rated without it, so saving it later applies ratings out of end-time order (D-72); and a parked game refuses resign and void, so its slot (GAME-4) stays taken `[OBS D-152 note; INF]` | State both; define a way out |
| DBR-10 | Minor | CF-16 and CF-17 miss CR-19 and CR-20: exit classes cover every run form, SIGHUP is a stop signal, and a signal stop promises "game suspended", which cannot be recorded under DAT-21 | Extend both rows |
| DBR-11 | Minor | Self-noted: DAT-11, -13, -23 carry several values or actions. DAT-12 and DAT-13 should also keep "the database is busy" visible during the rounds (SRC-DB-0 "inform the user the database is busy and wait") | Split and add |
| DBR-12 | Minor | Gate classes and order need the corrections in section 4 | Apply |

Checked and agreed: CF-01, -02, -04 (quote), -07, -08, -09 (50-try part), -11, -14, -18, -19. PV-DB-04 and -06 timing sums (about 11 s and 44 s) add up `[INF]`. CF-03, -10 and -15 were not re-verified line by line.

### 3.1 Feasibility: hold unsaved moves in memory and write later (TBC-DB-2)

**Possible in design `[INF]`; not available today and not verified.** Conditions:

1. The session keeps its journal lock for the whole time. Releasing it lets another process resume from the shorter log.
2. Pending records are kept in order. When the disk returns: write them to the move log with full sync, then to the database, then finalize in end-time order. **Never write the database ahead of the log**, including when only the log is unwritable; otherwise the next start treats it as damage (D-66).
3. The store needs a way to repair a poisoned writer while the lock is held (changes D-82; G2).
4. DBR-04 and DBR-05 are fixed.
5. The in-memory game survives tab close, detach and leaving the screen, until the process ends (changes D-14 behaviour in this state).
6. Memory has a stated limit; clock records (one a second) may need thinning before they are written.
7. After close or crash, the game returns at the last logged move and clock, unfinished. No promise that the loss is detected (DBQ-9 is right).

Spike before stage 5: truncate, full sync and lock behaviour on a full volume and a read-only one, and whether the WAL database can still be read there `[UNV]`.

### 3.2 Result display while staying open

SRC-DB-2 and SRC-DB-7 fit together if "result" means the declared result and ratings: play and the app continue, the finished game shows "waiting to save". The board itself will show a mate; that cannot be hidden. This needs a new published state (protocol change, G2), a held slot, DBR-04, and no client time-out (CF-18). If the app closes first, the next start saves it from the log. A scripted run cannot wait for ever: exit class 3 (existing "store error") is the natural default.

### 3.3 Startup rule, CR-56 item 2 and `.137.10`

**Recommended replacement for item 2:** at start, when the database can be written, rebase a bad unfinished log to its good part: save the notice first, keep the original file byte for byte, and if the good part ends the game, record result and ratings in end-time order. If it cannot be written, the log is "pending" and the gate stays closed. If there is no readable game, the log is "set aside" and the void offer remains. This reuses passed items 1 and 5; resume still shows the saved notice, which meets DAT-7 "at resume" (systems engineer to confirm; the reason text in CR-56 5.2 must go). Trade-off: a defect in replay would then cut good games at start without any user action (CR-56 R-1). Brian decides (question 1).

| `.137.10` minor | Disposition for this work |
|---|---|
| C56v3-01 ending that is not the last record is not closed by the scan | Becomes necessary for the gate: the log would read as unfinished business at a later start. Fix in build ("holds a terminal record"), extend T-24 |
| C56v3-02 stale reason for leaving a bad log at startup | Overtaken if item 2 is replaced; do not copy it into baselined text |
| C56v3-03 database directions missing from CR-56 5.7 | Carried by DBR-01; close when v0.2 has the rows |

CR-56 build of items 1 and 3 to 6 can proceed under its own conditions and re-estimate; keep the startup-scan treatment of item 2 separable.

## 4. Gate classes and stage order

| Stage | Draft | Review |
|---|---|---|
| 1 | G2 | Agree (new store method, new "saving" state). Requirement text still needs Brian |
| 2 | G2; G3 park rule and config keys | Agree; the 256 / 4 096 bounds (DBR-02) fall under the same D-145 rule |
| 3 | G2; G3 retry command, exit status | Agree |
| 4 | G3 | G3 for the startup gate (refusal behaviour of public commands) and exit changes; reconnect alone G2 |
| 5 | G3 (A-6) | Confirm: treat as G3. It weakens the no-lost-move promise; the approver is Brian in either class |

**Recommended order** (differs: startup gate moves forward and is split from reconnect):

1. Record check (TBC-DB-1).
2. Stage 1: DAT-9, DAT-10, S2 (DBR-08), the minimum "waiting to save" ending with a retry owner and cached reads (DBR-04, -05; fixes `.157`).
3. Stage 2: DAT-11 to -15, no parking on outage (DBR-02).
4. Startup gate: DAT-20 with CR-56 item 2 redone (DBR-03). Needs only a retry and Quit screen. It unblocks CR-56.
5. Stage 3: DAT-16, -17.
6. Reconnect: DAT-18, -19, after the stuck-call spike; includes DBR-07.
7. Disk full or read-only: DAT-21 to -23, after the 3.1 spike. Run that spike early, since a bad result would send question 4 back to Brian.

Stage 1 needs none of the questions below.

## 5. Questions

### 5.1 Only you can answer these (in the order needed)

**Question 1. A game's move history has a bad record. What should happen at the next start?** (replaces held CR-56 item 2)
- **A.** The app keeps the good moves, drops what follows (the original file is kept), saves that to the database before you play, and tells you. If the good moves already finish the game, the result and ratings are recorded then.
- **B.** Leave that game untouched until you resume it. Other games can be played. The database stays out of date for that game.
- **C.** Leave it untouched, and allow no games until you have resumed or voided it.
- **Recommendation: A.** It matches your "reconcile first" instruction. Risk: if the app wrongly judged a record bad, it would shorten a good game without asking.

**Question 2. One game's history can never be saved. Does it block all play?**
- **A.** No. The app names it, keeps its file, and lets you play other games. This is an exception to your words "any games". That game stays unplayable, its player may be unable to start another game in that mode, and if it is saved later, ratings are applied out of order.
- **B.** Yes. No games until it is fixed; the app may have no way for you to fix it.
- **Recommendation: A.**

**Question 3. At the next start the database still cannot be written, for example the disk is still full. What can you do?**
- **A.** See the state, retry, view past games if possible, or quit. No games until the saved history is in the database (your "reconcile first" instruction).
- **B.** If there is nothing waiting to be saved, or after a clear warning, play untracked. This overrides "reconcile first" and needs much more design, because starting a game now requires the database.
- **Recommendation: A.**

**Question 4. During a full or read-only disk, moves exist only in memory. Do you accept that they can be lost?** This changes the current promise that no completed move is ever lost.
- **A.** Yes. If the app is closed or crashes, or power fails, before the disk is fixed, the game returns at the last recorded move, unfinished, with no rating change, even if it had finished. Quitting from the app first warns you what will be lost. Closing a browser tab alone does not discard it while the server runs.
- **B.** As A, and also offer to save the game as a PGN file somewhere else before quitting (extra work).
- **C.** No. Keep today's behaviour: refuse moves while they cannot be recorded. This reverses your disk-full answer.
- **Recommendation: A**; consider B later.

**Question 5. During a disk or database failure, what does "let games continue" cover?**
- **A.** Only games already open. No new or reopened games, no changes to players or settings, no analysis that needs its mark saved.
- **B.** Also start new games, untracked. A large extra design: no database record, and the one-unfinished-game limit cannot be enforced.
- **Recommendation: A.**

### 5.2 Safe defaults (used unless you object; each still goes through the normal approval of its stage)

| Draft IDs | Default |
|---|---|
| DBQ-2 | Game-ending: anything that gives a result or abort, including computer moves. Reset and void are ordinary actions |
| DBQ-3, DBQ-5 | A finished game shows "waiting to save", retries, and shows result and ratings once saved, from stage 1 on. "Not saved" only for disk full or read-only |
| DBQ-4 | You may leave or quit at any time; quit within 5 s (`ESTIMATE`); the result is saved later from the log |
| DBQ-1 | The about 1.5 s analysis-mark delay stays a named limit under `.146`; measure; not accepted for release without your ruling |
| DBQ-6, DBQ-7 | Disk mode after one failed write and one failed retry with a disk-full, read-only or permission cause. If only the database is unwritable, moves remain logged and are not called lost |
| DBQ-8 | When the disk returns, save unfinished and finished games automatically, with a manual retry too (subject to 3.1) |
| DBQ-14 | A history held by another running front-end is left to it |
| DBQ-15 | Check at every start; viewing allowed, marked possibly out of date; startup time limit measured to the first usable screen (requirement amendment) |
| DBQ-16 | Keep trying to reconnect, at most every 5 s; never a second writer beside a stuck one |
| DBQ-17 | Scripted run: after the retry cycle, message and exit 3; game resumable (public behaviour, G3) |
| DBQ-18 | Internal constants until measured; `config.toml` keys later as a G3 request |
| DBQ-19 | Import, restore, backup, upgrade: no automatic repeat. First launch: retry cycle, then retry or quit. Background work: silent |
| DBQ-20 | Damaged or missing database while running: no reconnect or repair; keep the move log; restore or start fresh at next start |

DBQ-9 and DBQ-10 are merged into question 4, DBQ-11 into 5, DBQ-12 into 3, DBQ-13 into 2. Question 1 is new.

## 6. Not analyzed

Builds, tests, timing, fault injection; behaviour of full or read-only volumes, stuck or interrupted SQLite calls, power loss; protocol and screen design; use cases, hazards, accessibility; FND-DB-04 and -05 were not re-read in source; effort estimates; whether the other FND-DB records are filed.

---

## 7. Targeted re-review of v0.2 (2026-12-04)

**Reviewer:** system-architect, fresh invocation (wrote neither the draft nor sections 1 to 6). **Input:** `DB-behaviour-requirements-draft-2026-12-04.md` v0.2, sha256 prefix `5977c3d7`. **Method:** desk check against bead `.3.154`, proposal section 4, CR-56 design 5.2 and 10, D-145/D-152 notes, and `persist_step`/`content_hash` in `chess-app/src/session.rs` (working tree). Nothing built or run. Not re-read: SDDs, most of requirements.md, full CF table. Approves nothing.

### 7.1 Verdict

- **v0.2 is a sound basis. Findings DBR-01 to -12 are carried.** New findings below.
- **Stage 1 requirement text is not ready for Brian's G2.** One small v0.3 edit limited to stage 1 is needed (DBR2-01 to -05), then a short check. The direction ("moves never wait") is sound and needs no new answer from him.
- Other stages: not ready for approval in any case (open UQs, spikes). Redone CR-56 item 2 is not ready to pass (DBR2-06).

### 7.2 DBR-01 to -12

| DBR | Result |
|---|---|
| 01 | Resolved (section 7, CR-A to -G). New text has defects: DBR2-06 |
| 02 | Resolved for stage 2 (DAT-32). Stage 1 exposure: DBR2-03 |
| 03 | Resolved (DAT-20, -33, design conditions) |
| 04 | Partly: owner and retry added; ordering and the waiting game's state are not (DBR2-02) |
| 05, 06, 07 | Resolved; TBC-DB-2 rightly open |
| 08 | Resolved in substance (DAT-24); its wording is wrong (DBR2-01) |
| 09 | Mostly: lost games replace set-aside. "Effects end" overclaims: a log held elsewhere is still excepted, so later games can be rated first (Minor) |
| 10 | Resolved |
| 11 | Resolved as far as claimed; DAT-17 and the self-noted compounds remain |
| 12 | Mostly: approval order row 1 omits CF-08, which the CF table puts in stages 1 and 2 |

### 7.3 Brian's words

Checked by script: SRC-DB-0 to -15 quoted strings all occur in the bead description or comments (long quotes exact apart from whitespace; "shoudl" kept). Letter answers and recorded meanings agree with the comments. No word of his is altered. TBC-DB-1 (wording shown behind letters) stays open; for SRC-DB-10 to -15 the options are in 5.1 above. "Also on record" omits that the CR-56 pass carries conditions `.137.10` and an unapproved re-estimate (7.3 of the draft covers the first).

### 7.4 New findings

| ID | Sev | Finding | Required action |
|---|---|---|---|
| DBR2-01 | Major | DAT-24 and PV-DB-19 bound writer **occupancy** to 0.25 s. S2 bounds only the **lock wait**; a try also costs its commit, and the D-152(2) drain before finalize adds work. "No existing database write" also sweeps in import, restore, backup, upgrade and open-time writes (DBQ-19) | "No try of [listed writes] shall wait more than 0.25 s for a database lock while holding the shared writer." List the excluded exclusive and open-time writes; correct PV-DB-19 |
| DBR2-02 | Major | Waiting-to-save ending is under-specified. DAT-26 orders only pending endings among themselves: a later ending that finds the database free may be rated first (D-72) `[INF]`. Nothing says what the user may do: the database still shows the game unfinished, so reset or void could void a finished game (the drain covers queued batches, not a finalize call) `[INF]`; resume, takeback, analysis grant and a new game in the slot are unstated | Add: no later ending sharing a rated side is finalized first (or simply: end-time order across all endings); while waiting, the game accepts no change (move, takeback, reset, void, analysis), resume shows "waiting to save", its slot stays taken, each refusal says why. Add to GAME-4 redline (CF-06) at stage 1 |
| DBR2-03 | Major | DAT-26 promises continued retry, but no-parking (DAT-32) is stage 2. Under today's 50-try and 256/4096 limits a parked game refuses finalize (`GameParked`) `[OBS D-145 build note]`; the estimate of about 4 minutes is unmeasured. Moves that no longer wait can fill the queue unnoticed | Move DAT-32 (and DAT-14 for endings and moves) into stage 1 (the park-rule change is G3 as a stored-value rule), or state the limit in stage 1 text: "after parking, saved at next start" |
| DBR2-04 | Major | Stage 1 has no user message requirement, though PV-DB-03 passes on "message", proposal S1 gives a "saving delayed or stopped" notice, and DAT-10 keeps the session open even on a permanent error. Messages otherwise arrive in stage 2 | Add a stage 1 requirement: if saving of a logged move is stopped or delayed (keep the 4.8 30 s notice at least), tell the user; the game continues |
| DBR2-05 | Major | Stage 1 creates "ended but not saved" with no rule for leaving: quit, signal stop, tab close, scripted plain mode reaching end of input (today exit 0 or error). CF-16/-17 are placed in stages 4 to 6; DBQ-4 and DBQ-17 ("after the cycle") have no stage 1 form. Also DAT-17: "both" is unclear, "record at once" does not say in the move log, and it cites exception DAT-22, which is not being approved | Add DBQ-4 as a stage 1 requirement with message and exit status for each front-end (exit behaviour is G3; recommend exit 3 for a scripted run that ends unsaved, after the present 5 s). Reword: "shall write the ending to the move log at once, and shall show the declared result and rating changes only after the database has saved them." Add DAT-22's exception at stage 6 |
| DBR2-06 | Major | Redone CR-56 item 2 (draft 7.2): (a) omits "save the notice before changing anything"; (b) omits a log held by another front-end; (c) "nothing readable remains" is undefined: approved CR-56 gives `k = 0` as unreadable **even when database rows hold moves**, and D-66 `k' = 0`, so with UQ-5 A a game with readable database moves could be removed; (d) "original file kept" does not cover database rows past the cut, now removed at start without user action (CR-56 5.2); (e) a removed game has no row to hold a notice, so a crash can lose the "game is lost" message; (f) carries an open "[UQ-5]" inside text offered for passing | Fix (a), (b); define (c): lost only if neither log nor database holds a readable game, otherwise leave unchanged; disclose (d); require the lost-game notice to persist until dismissed (e); resolve UQ-5 before passing |

### 7.5 Questions UQ-1 to UQ-5

None blocks stage 1. All five are real, with these changes.

| # | Needed? | Wording and recommendation |
|---|---|---|
| UQ-1 | Yes, but narrower: SRC-DB-9 covers existing games and the option behind SRC-DB-15 said new ones are "not recorded, saved or rated" | A sound. Say that B changes your Q5 answer and C reverses your disk-full answer. A's last sentence (a game continued after a full-disk start catches up) goes against the start message "games will not be recorded, saved"; say so and require the message to match |
| UQ-2 | Yes | A conflicts with draft 7.2 and CR-C ("a damaged one continues" against "it waits"). Recommend: A for readable, undamaged games; a damaged one waits until the disk is fixed. Say another window could open the same game if the disk gives no lock `[UNV]` |
| UQ-3 | Yes (SRC-DB-7 already points to A for "unresponsive") | A sound. Say where "no permission to write" falls (DBQ-6 treats it as a disk cause; your words named full or read-only). Show the first-launch case as its own line |
| UQ-4 | Yes: "failure" has no trigger | A sound. Define "failed" for the unresponsive path, where reconnect repeats without end (DBQ-16): suggest after the first failed reconnect |
| UQ-5 | Yes | "Keeps an entry" is unclear: say "keeps the game in history as void". Say it changes behaviour already passed in CR-56 (T-6, T-14). Limit A to the case where neither log nor database holds a readable game (DBR2-06 c); with that limit A is sound |

### 7.6 Design that must follow stage 1 (after the text is approved)

One design (G2; G3 for park rule and exit status), independent review, then Brian:

1. Ordered, non-waiting hand-off of move records: new `chess-store` method (architecture 5.7), per-game order, and drain rules for terminal commands and readers (proposal B-2).
2. Writer lock wait of 0.25 s with tries repeated off the writer up to 5 s total; effect on the D-152(2) drain; CR-53 values unchanged (`.146`).
3. Pending-ending owner in `chess-app` that outlives the session, keeps the journal lock, closes the journal after save, orders finalization, and refuses the actions in DBR2-02.
4. Cache what an ending needs at session open (names, start time, analysis flag) for both `persist_step` and `finalize_terminal_replay`; keep the cached flag true to any later grant, since the content hash and ratings depend on it.
5. Backlog and park rule (DBR2-03), including clock records (about one a second).
6. Protocol "waiting to save" and "saving delayed" events, no client time-out, quit, signal and scripted exits.
7. Amend architecture 4.8, 5.5, 5.7, D-145/D-152 and the store, app, cli, server, ui and desktop-tauri SDDs; fix `.155` to `.157`.
8. Tests: held-writer trace, order and kill tests, measured move delay (TBR-DB-3), PV-DB-01 to -03, -10, -19 to -21. Stage 1 alone has no start-up check: state the interim limit.

---

## 8. Short re-check of v0.3 (2026-12-04)

Same reviewer as section 7. **Input:** draft v0.3, sha256 prefix `13f2a289`. **Scope:** DBR2-01 to -06, DBR-04/-09/-12, section 0.1 and the approval order, section 7.2, UQ wording. Desk check; `backlog.rs` retry cap, CLI SDD exit rules and CR-20 spot-read. Nothing built or run. Approves nothing.

### 8.1 Verdict

**The stage 1 list may be put to Brian, with the four presentation conditions in 8.3.** No draft change is required first. If he picks the item 4 alternative, DAT-32 is withdrawn and the limit must be written into DAT-14 and DAT-26 before registration. The SRC-DB rows are identical to v0.2.

### 8.2 Findings

| ID | Result |
|---|---|
| DBR2-01 | Resolved (DAT-24, -55, PV-DB-19) |
| DBR2-02 | Resolved (DAT-50, -51, CF-06, PV-DB-29). New consequence: C3-01 |
| DBR2-03 | Resolved (DAT-14, -32 in stage 1, stated alternative). The 50-retry cap is about 3.8 minutes `[OBS backlog.rs comment]`; the 256 bound is an estimate: say "after a few minutes, possibly sooner than 4" |
| DBR2-04 | Resolved (DAT-52, PV-DB-30) |
| DBR2-05 | Resolved (DAT-53, -54, table, DAT-17, CF-16, -17, PV-DB-31). Signal and quit statuses agree with CLI SDD ER-1/ER-2 |
| DBR2-06 | Resolved. Section 7.2 text is sound. It stays not ready to pass until UQ-5 supplies the "neither readable" sentence; then design, independent review, Brian |
| DBR-04, -09, -12 | Resolved. Step 1 of section 11 lists the same DAT items as 0.1, and CF-08 |
| UQ-1 to -5, first launch | Section 7.5 points carried; recommendations sound. When asked, replace "Q5", "DBQ-6", "CR-56", "T-6, T-14" with plain words |

| New | Sev | Finding | Action |
|---|---|---|---|
| C3-01 | Major, disclose | DAT-50 holds back every later ending while an earlier one is unsaved. If the earlier one is stopped by an error that is not busy or unavailable, no later result or rating is saved, and nothing in stage 1 clears it (lost-game rule is stage 3) `[INF]`. The 0.1 limits line does not say so | State it when asking (8.3). Design: show which game blocks |
| C3-02 | Minor | DAT-54 "will be saved later" is not certain for saving stopped by an error | Message wording: "will be tried again later" |
| C3-03 | Minor | 5 s in DAT-53 and the scripted "up to 5 s of trying" should be one budget | Settle in design (TBR-DB-4) |

### 8.3 Conditions when asking

1. First have him confirm the recorded meaning of the four answers stage 1 rests on (SRC-DB-1, -2, -3, -6; TBC-DB-1).
2. State the C3-01 limit.
3. Say that item 6 changes an exit rule he confirmed (end of scripted input now exits 3, not 0, when something is unsaved), and that item 3 changes the one-unfinished-game rule.
4. Word item 4's alternative as "after a few minutes".

### 8.4 Plain-language list

0. Did we record these correctly? A normal move never waits for the database. A game-ending move waits for the database before the result shows. The work is delivered in stages. Saving of moves already played keeps retrying by itself.
1. A move never waits for the database.
2. Other database writes stop holding each other up: each try waits at most a quarter second for the database, and keeps trying for up to 5 seconds in all. (Saving the "analysis used" mark and big jobs such as import and restore are not changed.)
3. A finished game that cannot be saved yet shows "waiting to save". Result and ratings appear once saved. Until then the game cannot be changed and still counts as your unfinished game. Games are rated in the order they ended.
4. Saving keeps retrying by itself; a long busy spell never makes the app give up. (Changes a rule about stored data, the higher approval level.) Alternative: wait for the next stage, and until then the app may stop retrying after a few minutes and save at the next start.
5. You are told when saving has stopped, or is delayed more than 30 seconds, and play goes on.
6. You can leave or quit at any time. A scripted run that ends with something unsaved reports failure (exit status 3). (Changes public behaviour, the higher approval level.)

Limits until later stages: no check at start-up yet, so you can play while older history is still unsaved; a full or read-only disk still refuses moves; a move can wait about 1.5 s while its own game's analysis mark saves; a game open in another app window can be rated out of order; some errors can still stop a game's saving, and then no later result or rating is saved until it is cleared, which this stage gives no way to do.

You would be approving wording and direction only. The design comes next, gets an independent review, and returns to you.
