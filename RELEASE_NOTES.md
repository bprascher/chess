# Release Notes

## Documents: requirements and architecture cleanup (CR-60): 2026-12-05

History moved out of the two documents into change logs. No requirement statement, verification case, architecture decision, ID or approval changed. Requested by Brian Prascher (`chess-a0r.3.188`).

- `docs/requirements-changelog.md` (new): amendment narratives, change-history table, baseline-v1.0 state summary, long status cell and the Decision Log. New decision entries are added there.
- `docs/architecture-changelog.md` (new): opening history, §10.3, §10.4, §11.2, §11.4 (the Amendment 8 record), the earlier §13 notes, and closed rows and answered questions from §14. Section numbers are kept.
- `docs/architecture.md`: the §3.2 diagram now shows `shakmaty` only, as D-93 decided. §10.1 notes that the CR-58 requirements are not yet allocated.

Checks: no requirement or decision ID lost; links and anchors to the four files resolve; the 14 architecture Mermaid diagrams parse; the crate-edge check and the `chess-store` drift guard (2 tests) pass. The full gate was not run.

Not done: dated amendment notes inside requirement entries and architecture sections were left in place, and no independent requirements or architecture review has been held.

## Design: chess-engine cancel note (chess-a0r.3.145): 2026-12-05

- G0 additive dated note in SDD-chess-engine 3.10.9: scope of `stop()` on an analysis handle. The code fix passed a G1 desk review by the system-architect agent (docs/engineering/review-chess-engine-cancel.md).

## Design: public `Core` API (CR-59): 2026-12-05

*Dated note 2026-12-05 (FIND-CR59-09, -10):* Brian Prascher later confirmed the `.175` reading ("confirm my .3.175 answer as stated") and the `.172` reading (reply "A"), per comments on those beads; this supersedes "FIND-CR59-01 is with Brian" below. SDD-chess-app gained a §6 `CoreClosed` pointer (FIND-CR59-08) and a revision row for §11.10.1.

By the system architect. Brian Prascher passed G2, verbatim: "Sorry, option A and I pass G2 to ask me to reopen after a recovery that can't finish starting (chess-a0r.3.172)" (`chess-a0r.3.172`); "I pass G2 to build the basic command interface first (chess-a0r.3.173)."; "I pass G2 to ask me to reopen after a recovery that can't finish starting (chess-a0r.3.174)"; "A, I pass G2 to ask me to reopen after a recovery that can't finish starting (chess-a0r.3.175)". Where a sentence was copied from another approval, the reading recorded on the bead applies (`.172`: record startup definitions, one vetted async stream library only if needed; `.175`: atomic first-launch roster).

### Changed (dated additive amendments)
- SDD-chess-app §11.10: startup types including the front-end kind; a recovery that cannot finish starting closes the core and asks to reopen; atomic first-launch roster; basic command interface built before part B.
- SDD-chess-store §7.5: new method `insert_roster_if_none`. Dated note in `docs/architecture.md`; Decision Log CR-59 in `docs/requirements.md`.

### Review additions (`docs/engineering/review-cr59-app-interface.md`)
- FIND-CR59-02 to -07: SDD-chess-app §11.10.1 (teardown, refusal, open error mapping, test means, pointers); SDD-chess-store pointers and failpoint. FIND-CR59-01 is with Brian; Q-CR59-1 is open. The additions are not re-reviewed.

- Q-CR59-1 answered (option B, Brian Prascher, G2, `chess-a0r.3.174`): new `CoreClosed` error for a closed core, also after `shutdown`; this supersedes "Q-CR59-1 is open" above. UT-APP-54 planned, Not Run.

- `chess-a0r.3.181`: SDD-chess-app §11.10.2 records the `EngineFactory` conformance fix (proposal 1b, G1; desk review pending), superseding "1b not covered" below. FIND-CR59-01 is closed by Brian's confirmations on `.172` and `.175`.

- 2026-12-05 desk check (system-architect, fresh Reviewer stance): §11.10.1 and `CoreClosed` accepted with one UT-APP-53 correction; §11.10.2 G1 desk review passed with conditions (SDD-chess-app, end of §11.10.2). Supersedes "desk review pending" above. Nothing built.

- CR-59 factory-supplied shutdown handle (`chess-a0r.3.187`). App SDD §11.10.3 records Brian Prascher’s G2 option A. Core awaits the shutdown handle from its test-support `EngineFactory` after joining the worker and sessions and before releasing the Store. Existing deadline and failure reporting apply. Design text only. Independent review pending and verification Not Run.

### Not done, not verified
- Nothing is built, reviewed or vetted. UT-APP-52, UT-APP-53, CT-APP-39, UT-ST-094 and CT-ST-094 are planned, Not Run. Proposal item 1b (G1) is not covered. The `.3.14` split needs a program-manager plan change.

## Requirements: CR-58 corrections: 2026-12-04

By the systems engineer, `chess-a0r.3.154.1`. Brian Prascher, 2026-12-04, answered three correction questions "A" and approved applying the corrections, as recorded on the bead.

### Changed (`docs/requirements.md`, dated additive amendments)
- DAT-14, DAT-26 and "waiting to save" now carry the stated limit: some errors can still stop saving, and then every later result and rating is held back.
- If saving of a finished game has stopped, "saving has stopped" is shown again when you return to it, with "waiting to save" (DAT-52).
- Nothing is mentioned on reopening a browser tab about saves completed while it was closed (DAT-54).
- All 15 stage 1 requirements are confirmed as Must.
- Fuller verification cases: moves seen during the stall, refusal of a reset of an affected Player, end order, scripted and terminal end of input (CLI-5), notice contents and browser timing.
- Correction to the entry below: what is refused is a reset of the affected **Player**, not a reset of a game.

### Not done, not verified
- All verification is Not Run. No design is approved. The applied register text has not been independently checked. Review: `docs/engineering/review-cr58-registered-requirements.md`.

## Requirements: database behaviour, stage 1 (CR-58): 2026-12-04

Registered by the systems engineer. Brian Prascher, 2026-12-04 session, as recorded on `chess-a0r.3.154`: "Item 0 is correct. I pass G2 and G3 for database stage 1, items 1 to 6." This approves requirement wording and direction only. No design is approved.

### Added (`docs/requirements.md`)
- DAT-9, DAT-10: a move never waits for the database, and a delayed save does not end the game.
- DAT-24, DAT-55: listed writes wait at most 0.25 s per try on the shared writer and retry for up to 5 s (estimates).
- DAT-17, DAT-25 to DAT-27, DAT-50, DAT-51: a finished game shows "waiting to save" until saved, cannot be changed, and endings are saved in the order they happened.
- DAT-14, DAT-32: saving keeps retrying; a busy or unavailable database never makes the app give up.
- DAT-52 to DAT-54: a message when saving is delayed or stopped; leaving and quitting stay possible.
- TBR-6, TBR-7 (timing values).

### Changed
- CLI-5: a scripted run that ends with something unsaved exits 3 (before: 0 at end of input).
- GAME-4, PLY-7: a game with an unsaved ending cannot be changed, voided or reset, and keeps its slot.
- PLAT-4: a stop completes within 5 s (estimate) and names games not yet saved; exit status stays 0.

### Limits of stage 1
- No start-up check yet. A full or read-only disk still refuses moves. A move can wait about 1.5 s while its own game's analysis mark saves. A game open in another app window can be rated out of order. Some errors can still stop a game's saving, and then no later result or rating is saved until it is cleared, which this stage gives no way to do.

### Not done, not verified
- All verification (PV-DB-01 to -03, -07, -10, -11, -19 to -21, -29 to -31) is Not Run. Nothing was built.
- The registered text is not independently checked. Architecture, designs, use cases, functional decomposition and test strategy are not updated. Later stages are not approved. Nothing is committed or pushed.

## Done-journal collection after a startup recovery failure (2026-12-04)

Store SDD §3.11.8 now records that a startup which reports `Failed` for a game may still collect its done journal if the newest verified backup contains the final game with the matching `journal_seq`. This records the architect's G0 clarification in `chess-a0r.3.140`.

## "Start fresh" and restore with an empty database beside a leftover log: 2026-12-04

Code and dated design notes by the software engineer. Brian Prascher, 2026-12-03 session, as recorded on `chess-a0r.3.132`: "I pass G2 for 'start fresh' moving the log aside (chess-a0r.3.132)." The case: `chess.db` is zero-length and `chess.db-wal` has content, which needs outside damage.

### Changed
- **Start fresh** (`chess-a0r.3.132`, G2): completes in this case and moves the `-wal` into the `missing-<date>` folder. Before, it refused every time. Opening the app still reports the store as missing.
- **Restore** (`chess-a0r.3.143`, G1): no longer opens a zero-length database, so SQLite no longer deletes the `-wal`; the old files are kept as `chess.db.pre-restore-<ms>[-wal]`. A zero-length file chosen as the backup is refused as corrupt and left untouched.
- **Documents:** dated notes on architecture D-119, D-126 and section 11.4.24, store SDD notes 14, 27(a), 36 and new note 37, and a requirements Decision Log and change-history row. No requirement statement changed.

### Not done, not verified
- No independent review; the G1 desk review of the restore fix is pending. Power loss, other volumes, concurrent recovery commands and Intel Macs are not tested. No built command reads the archived `-wal`. A `chess.db` that is a symlink to a zero-length file keeps the earlier restore check. Nothing is committed or pushed.

### Dated addition, 2026-12-04: unreadable files and a symlinked database (`chess-a0r.3.143.1`, `.3.143.2`)
- **Fixed:** with a zero-length database or backup that the app may not open, restore succeeded or reported the backup as corrupt, and "start fresh" moved the log into the archive before failing. Each now refuses as it did before these changes, and nothing is moved or deleted. "Start fresh" also refuses a read-only zero-length database for the same reason.
- **Wording:** "no longer opens a zero-length database" above means SQLite does not open a `chess.db` that is itself an empty regular file, or an empty file chosen as the backup.
- **Still open:** if `chess.db` is a symlink to an empty file, restore keeps a log beside the link but SQLite deletes a log beside the target.
- Tests in `zero_db_wal_refusal.rs`. No requirement statement, error code or stored format changed. Not independently reviewed.

### Known limitation accepted, 2026-12-04 (`chess-a0r.3.143.2`)
- Brian Prascher, 2026-12-04, reply "B", relayed (`chess-a0r.3.143.2`). Restore over a `chess.db` that is a symlink to an empty file deletes the `-wal` beside the link target, which holds the only remaining data, whether the restore succeeds or fails. No statement that restore keeps the `-wal` covers this case. No code change; review condition R1-04 and the `.3.132` G2 ruling are unchanged. This replaces "Still open" above and qualifies "SQLite no longer deletes the `-wal`".

### Qualification, 2026-12-04: opening the app with a symlinked empty database (`chess-a0r.3.143.3`)
- "Opening the app still reports the store as missing" above does not always hold if `chess.db` is a symlink to an empty file. If a log with committed data sits beside the link target and none beside the link, opening the store deletes the target's log. With no other trace of earlier data, or `store.id` only, it then opens as a new store; with other traces it reports the store as missing after the deletion. With a log beside the link, it reports missing and keeps the target's log. Found by the independent review (RV-1, run 2026-12-04); judged to predate these changes, not run on the last commit.
- Awaiting Brian Prascher's ruling. Nothing is decided and no code changed. The accepted restore limitation above does not cover it.

### Fixed, 2026-12-04: a symlinked empty database (`chess-a0r.3.143.3`)
- Brian Prascher, 2026-12-04, in his own words: "I pass G2 to fix the linked empty database case (chess-a0r.3.143.3)", with reply "A" to the scope question, relayed on the bead (G2). "A" was: fix both opening and restoring; "Reverses your B on restore."
- **Opening** the app with a `chess.db` that links to an empty file now reports the store as missing and changes nothing. This includes a link with no log anywhere, which before opened as a new store.
- **Restore** over such a link no longer lets SQLite open it, so the log beside the target is kept. The link is kept as `chess.db.pre-restore-<ms>`.
- **Start fresh** still refuses and keeps both logs.
- A data folder with such a link and no `store.id` has no in-app way out; remove the link by hand.
- This withdraws the "Still open", "Known limitation accepted" and "Qualification" entries above. No requirement statement, error code or stored format changed. Not independently reviewed. Nothing is committed or pushed.

## Requirements change history reconciled; `mate = 0` notes reviewed: 2026-12-03

Record keeping and review by the systems engineer. No user decision and no approval. No requirement statement, pass criterion, ID, design or code changed.

### Changed
- **Change history** in `docs/requirements.md` (G0, `chess-a0r.3.116`): rows added for the Decision Log entries from tracker CR-42 onward that had none (CR-42 to CR-53 records, GATE-113, F-A04 to F-A08, the D-119/D-127 ruling, the CR-54 option choice and the CR-53 G2 pass), including the addition of DAT-8 under CR-49. A note explains the labels and why the Version and Date cells are unchanged. The document-control status cell now points to these records. Existing rows are unchanged.
- **Review record** (`chess-a0r.3.161`): one Decision Log row and one change-history row.

### Review result
- The `mate = 0` notes under ANA-1, ANA-3 and IF-5: **Accept with comments**. This supersedes "not independently reviewed and the systems engineer has not reviewed the requirement notes" below, for those three notes only.
- Minor, applied: the IF-5 note now says the turn is the one in the position after that move. Editorial, applied: the ANA-3 note now covers any position with no legal move through checkmate, as condition C1 does. Clarification only; the changed wording is not independently reviewed.

### Not done, not verified
- The notes in the architecture, store, UI and CLI designs were not part of this review. The chess-store code comments are not edited.
- Export and import of `mate = 0` is not verified (CT-APP-37, Not Run). Nothing was built or run. Nothing is committed or pushed.

## Meaning of `mate = 0` stated in the design documents: 2026-12-03

Record keeping and dated notes by the system architect. Brian Prascher, relayed by the launching session: "I pass G2 for stating the meaning of mate = 0 (chess-a0r.3.161)." Meaning: the player whose turn it is has been checkmated. No requirement statement, schema, stored format, Store API, protocol or code changed.

### Changed
- Clarifying notes under requirements ANA-1, ANA-3 and IF-5, with a Decision Log and change-history row.
- Dated notes in architecture section 7.2, the store SDD (`move_eval` DDL), the UI and CLI designs, and a pointer in app SDD section 11.9. This supersedes "stated only in the app SDD" below.
- No note in the server, domain, rules, engine or desktop designs: by search, no text found there that defines or displays a stored evaluation (`[INF]`).

### Not done, not verified
- The matching code comments (`crates/chess-store/migrations/0001_init.sql`, `src/api_analysis.rs`) are not edited; `chess-a0r.3.161` stays open for them.
- Export and import of `mate = 0` is not checked (CT-APP-37, Not Run). The notes are not independently reviewed and the systems engineer has not reviewed the requirement notes.

## Centipawn loss for forced-mate evaluations (app SDD version 1.0.5): 2026-12-03

Design text and record keeping by the system architect. Brian Prascher answered question `chess-a0r.3.162` with "A" (relayed by the launching session). No requirement statement, schema, Store API, protocol or code changed.

### Changed
- **App SDD** ALG-APP-12: centipawn loss is empty when the evaluation before or after a move is a mate score, except 0 for the move delivering mate; blunder only if a forced mate is thrown away or newly allowed. Vectors M1 to M17 and UT-APP-51 (planned, Not Run).
- **Records:** requirements Decision Log and change-history row; tracker acceptance of `chess-a0r.3.95.2` and `.3.95.3`; `.162` closed. This supersedes the wait on that finding in the entry below.

### Not done, not verified
- The 1.0.5 text is not independently reviewed. Nothing was built or run. Nothing is committed or pushed.

## CR-44 AnalysisWorker G2 conditions written into the app SDD (version 1.0.4): 2026-12-03

Record keeping and design text by the system architect. Brian Prascher, 2026-12-03, verbatim, relayed by the launching session: "I pass G2 at chess-4wb with conditions C1-C8 using C1 value 1." The conditions are section 3 of `.pm/CHESS-4WB-recheck-2026-12-03.md`. No requirement statement, Store API, schema, public protocol or ID changed. No code changed.

### Changed
- **App SDD** section 11.9 and dated pointers: terminal positions (checkmate stored as `cp` empty, `mate = 0`; stalemate `cp = 0`, `mate` empty; no engine call; `best_uci` and `depth` empty), imported games, job heartbeat, `BackgroundAnalysis`, task split, readiness and retry, seams and shutdown, integration boundary.
- **Planned cases:** UT-APP-44 to UT-APP-46, CT-APP-37 (export and import of `mate = 0`, unverified) and CT-APP-38. All Not Run.
- **Records:** requirements Decision Log and change-history row; tracker acceptance of `chess-a0r.3.95.2`, `.3.95.3` and `.3.12.6`; findings `chess-a0r.3.148` to `.153` linked to their conditions and left open.

### Not done, not verified
- The text is not desk-checked or independently reviewed. `chess-a0r.3.95.2` waits for the desk check.
- The meaning of `mate = 0` is stated only in the app SDD. Store SDD, architecture, requirements and front-end wording are open (`chess-a0r.3.161`).
- The retry and backoff timing is provisional: the database retry proposal (`chess-a0r.3.154`) is not approved.
- Nothing was built or run. Nothing is committed or pushed.

### Desk check, later on 2026-12-03 (fresh system architect, G1 desk review)
- The 1.0.4 text carries C1 to C8 without widening or narrowing the approval. This supersedes "not desk-checked" above. It is not an independent code review.
- App SDD section 11.9 rules the three open points (heartbeat against retry backoff; engine version for a terminal-only resume; named cases) and adds UT-APP-47 to UT-APP-50 (planned, Not Run). Tracker acceptance of `chess-a0r.3.95.2` and `.3.95.3` names them.
- New finding `chess-a0r.3.162`: the stored centipawn loss for moves into or out of a forced mate is not defined. `chess-a0r.3.95.2` waits for Brian Prascher's answer.

## CR-54 corrective acceptance and restore wording amendment (B16): 2026-12-03

Record keeping and a text amendment by the system architect (G0 record, bead chess-a0r.3.135). Brian Prascher's reply of 2026-12-03 is relayed; it is verbatim in decision chess-a0r.3.138. Where the entries below say finding chess-a0r.3.96 is open, acceptance is not given or nothing may be merged, this entry supersedes them.

### Decisions
- **Acceptance:** "1. Yes, I accept the corrected work at gate chess-26s". The original GATE-115 implementation is not retroactively approved.
- **Open work:** "2. Carry as open work": V54-03 and V54-05 stay Not Run. They are not passed or waived. The V54-06 App message is also Not Run.
- **Finding:** "3. Yes": chess-a0r.3.96 is closed.
- **Wording:** "4. Yes, amend them" (restore after an interrupted "start fresh").
- **Merge:** item 7, "Yes, and merge and push": commit the work since b01458c to `wip/phase3-checkpoint-2026-12-02`, merge to `main` and push.

### Changed
- **Restore claim narrowed** by dated amendment: restore is refused after an interruption that comes after `store.id` has moved. Before that nothing has been moved, and restore was observed to succeed (4 of 22 probed states, injected error, `chess.db` absent or empty; limits in architecture section 11.4.24). Nothing is claimed about power loss or concurrency. Amended: architecture (header, D-158 row, sections 11.2, 11.3, 11.4.24), store SDD note 36, app SDD section 11.6, requirements Decision Log. Earlier text is kept. No code change.
- **Records:** GATE-115 addendum 2, CR-54 verification trace version 0.4, README status.

### State of the work being merged
- The offline gate is **red**: `chess-app` does not compile with warnings denied (chess-a0r.3.12.11), `chess-store` tests fail (chess-a0r.3.84, .3.129, .3.130) and Clippy reports an error (chess-a0r.3.131). Test counts are those of the entry below; nothing was run again for this entry.
- The `chess-app` Phase 3 code on the branch is partial and is **not accepted** as a whole. Phase 3 is not complete and gate G-4 is not reached.
- The amendment text is not independently reviewed. This entry was written before the commit and merge.

## CR-54 verification status and document review follow-up (B16): 2026-12-03

Record keeping by the systems engineer (G0, bead chess-a0r.3.114.7). No requirement statement, pass criterion or ID changed. This entry passes no gate, closes no finding and accepts no risk.

### Changed
- **Architecture (edits for document review findings F-03 to F-05, not recorded before):** a DAT-8 allocation row in section 10.1 (F-03), a D-159 door row in section 11.3 (F-04) and a dated pointer in 11.4.22 saying D-158 amends the D-137 provenance traces (F-05; the DAT-8 "Terms" text in the requirements is unchanged). The systems engineer confirmed the three edits are present but did not make them.
- **Review finding F-06 stays open:** DAT-7 ruling A is not built, a tracker search found no implementation task, and app SDD UT-APP-30 / D-79 is not reconciled.
- **Trace:** `docs/engineering/CR-54-DAT-verification-trace.md` version 0.3 records results; not independently reviewed.
- **Requirements:** a dated status note under the DAT-8 verification line, one Decision Log row and one change-history row.
- **README:** CR-54 code review and offline gate status.

### Verification
- DAT-8: V54-01, V54-02 and V54-06 (Store clauses) pass; V54-04 passes with one recorded exception (chess-a0r.3.132); V54-03 and the V54-06 App message are not run. DAT-7 ruling A (V54-05) is not run.
- Independent code review (chess-a0r.3.114.6): APPROVE with four minor findings (chess-a0r.3.132 to .135).
- Process interruption only; nothing is claimed about power loss, other volumes or concurrent recovery.
- The offline gate stays red (see README). Critical finding chess-a0r.3.96 stays open. Nothing is committed or pushed.

## CR-54 architecture, SDD and GATE-115 record edits (B16): 2026-12-02

Applied by the system architect (bead chess-a0r.3.114.2) after G2 at chess-ama and the CR-48 item 9 G2 line (relayed, chess-a0r.3.125). This entry was written by the systems engineer from the architect's tracker record and the document review (`.pm/CR-54-document-review.md`, finding F-01).

### Changed
- **Architecture:** D-158 (interrupted set-aside: move order, syncs, moved set, `chess.db.pre-restore-*` as a sign of a lost store), D-159 (computer-computer draw reply and replay rejection), Addendum P (11.4.24) and the CR-48 wording (a missing thinking time is read back as zero).
- **SDDs:** domain SDD 1.0.3; store SDD note 36 and supersessions; app SDD 11.6, 11.8 and CR-51 banners.
- **GATE-115 record:** addendum with ruling A on replay rejection and the G2 record; history kept.

### Not done, not verified
- The design described here is not built or verified by this entry. Code and tests are separate tasks; they are not committed and their review is pending.
- Architect-reported: `git diff --check` clean and Mermaid parse of the architecture and store SDD passed.
- Document review verdict: pass with conditions. It passes no gate and does not close chess-a0r.3.96. Review findings F-03 to F-06 are not addressed by this entry. (*Update 2026-12-03:* F-03 to F-05 edits are recorded in the entry above; F-06 stays open.)
- Nothing is committed or pushed.

## CR-54 DAT-8 applied; G2 records for CR-54, CR-48 and CR-53 (B16): 2026-12-02

Applied by the systems engineer (bead chess-a0r.3.114.1). Brian Prascher's words are **relayed** through the coordinating session (decisions chess-a0r.3.125 and .126). This entry supersedes the "Not applied" DAT-8 and "no G2 gate" statements in the next entry.

### Changed
- **DAT-8** restated under the same ID, with new-identity and preservation clauses; the marker scope, L1 and D1 are withdrawn and kept as history. Replacement line: "I replace my earlier choice that an interrupted "start fresh" stays unopenable until resumed: yes".
- **Trace:** DAT-8 row and provisional cases V54-01 to V54-04 and V54-06 added to `docs/engineering/CR-54-DAT-verification-trace.md`; the CR-49 trace is marked superseded. DAT-8 added to `docs/functional_decomp.md`, the use-case requirement map and UC-26.
- **Decision Log:** two rows (CR-54 DAT-8 and G2 lines; CR-53 G2), including the supersessions and the current state of risk records chess-a0r.22.11 to .22.15. README status updated.

### Decisions
- **CR-54 G2 (chess-ama), items 5 to 7:** "I pass G2 at chess-ama for items 5, 6 and 7: yes".
- **CR-48 G2, item 9:** "I pass G2 for the CR-48 architecture wording, item 9: yes". Process finding i82.6 closure authorized.
- **CR-53 G2 (chess-53c):** "Retry design above: yes"; "Retry applies to: analysis-mark save only"; "I pass G2 for the CR-53 contract, items 12 to 15, with the retry design above (build on a branch and measure; no merge yet): yes". Two architect confirmations are still owed; the timing numbers are untested.
- Gates chess-45r and chess-kn0 are closed as superseded, not passed.

### Not done, not verified
- Nothing was built or run for this entry. V54-01 to V54-06 are recorded as planned, not run.
- The edits have not been independently verified (chess-a0r.3.114.3); chess-a0r.3.114.1 stays open for review.
- Critical finding chess-a0r.3.96 stays open; corrective acceptance (chess-26s) is not given. Nothing is committed or pushed.
- Architecture, SDD and GATE-115 record edits are covered by the entry above. Code edits belong to other tasks.

## CR-54 requirement amendment, part applied (local baseline B16): 2026-12-02

Applied by the systems engineer (bead chess-a0r.3.114.1). Brian Prascher's approval ("2. Approve", with the premise and ruling below) is **relayed** through the coordinating session (decisions chess-a0r.3.119 to .122). Where the entry below calls CR-54 a draft, this entry supersedes it.

### Changed
- **ASM-SCOPE-1** (register alias ASM-12) recorded in `docs/requirements.md` section 5: no build able to write user data has been distributed, and no existing store or journal must be kept readable. It expires at the first distributed build that can write a store.
- **DAT-7:** the four CR-51 draft bullets are marked withdrawn, history kept. A bullet is added for ruling A on replay rejection ("3. A"): resume the moves before the rejected record and keep the original journal byte for byte. The DAT-7 statement is unchanged.
- **Trace:** new `docs/engineering/CR-54-DAT-verification-trace.md` (V54-05, ASM-SCOPE-1); the CR-51 trace is marked superseded.
- **Register and log:** TBC-12 added (meaning of "distributed", open); one change-history row and one Decision Log entry. No ID renumbered.

### Not applied
- **Every DAT-8 part:** the restatement, its trace rows, the function-map and use-case additions, the supersession of the CR-49 trace and the replacement of chess-a0r.3.81.8.3. They wait for Brian's replacement line (chess-a0r.3.124). DAT-8 still reads as under CR-49. chess-a0r.3.114.1 stays open.
- **Design and code:** no G2 gate has been passed. Architecture, SDDs, the GATE-115 record and code were not edited by this work.

### Verification
Nothing was built or run for this amendment. V54-05 is planned, not run, and its implementation is not tasked. The applied edits have not been independently verified (chess-a0r.3.114.3). The red build and Critical finding chess-a0r.3.96 recorded below are not changed by this entry.

## Phase 3 checkpoint: CR-42 to CR-54, baselines B8 to B15; build red: 2026-12-02

Record keeping by the systems engineer (G0, bead chess-a0r.3.115), covering 2026-11-30 to 2026-12-02. Sources are the tracker beads, the `.pm/` records, `git` and the program manager's close-out plan (`.pm/PHASE3-closeout-plan-2026-12-02.md`). The systems engineer ran no build or test and received none of the decisions below directly. The tracker's actor field does not show who made a decision, because some agent records carry the actor "Brian Prascher" (plan section 6, finding P5). No requirement statement was changed by this entry.

### State in brief
- **Phase 3 is open.** Gate G-4 (chess-a0r.3.25) has not been reached.
- **The offline gate is red** at checkpoint `b01458c`.
- **CR-54 is a draft.** Only the option has been chosen. Nothing in it is approved.
- **Critical finding chess-a0r.3.96 is open:** the GATE-115 code was written before the required G2 approval.

### Checkpoint
- Commit `b01458c` (2026-12-02) on branch `wip/phase3-checkpoint-2026-12-02` saves the uncommitted Phase 3 work. `git diff main..b01458c --stat`: 178 files, 26,192 insertions, 324 deletions (`main` at `a92c814`). Its message says the work is not reviewed or accepted as a whole.
- It is not merged to `main`, and the plan records it as not pushed. It contains the unaccepted GATE-115 `chess-domain` change and must not be merged on the strength of the commit (plan section 6, P12; chess-a0r.3.96).

### Build and test state
All results here are the program manager's, as recorded in plan sections 0, 5 and 7, or in the commit message.
- `chess-app` does not compile with warnings denied (35 dead-code errors; chess-a0r.3.12.11).
- Two `chess-domain` tests fail: `ut_dom_020_ply_5_full_product_equals_the_table_oracle` and `df_08_...` (120 unexplained differences; the cause of all of them is not verified). Finding chess-a0r.3.12.32 (Major). The GATE-115 evidence and its review (chess-a0r.3.12.29) had run only filtered tests.
- Four `chess-store` recovery tests fail and 15 pass (chess-a0r.3.84). The 8 `create_fresh` tests pass.
- The full lower-crate run was stopped after about 25 minutes, so `chess-rules`, `chess-engine` and the rest of `chess-store` were not fully checked. Clippy was not run.

### Change requests and baselines
| CR | Subject | Recorded state | Beads |
|---|---|---|---|
| CR-42 | Untimed-clock wording, architecture 11.4.15 | Approved 2026-11-30, **B8**; done and reviewed (PASS) | chess-a0r.3.74, chess-xww, chess-bix |
| CR-43 | Empty-database fresh start, `Store::create_fresh` | Approved 2026-12-01, **B9**; implementation task blocked; three findings open | chess-a0r.3.81, .3.81.3, .3.81.6 to .8 |
| CR-44 | `AnalysisWorker` sequencing | Approved 2026-12-01, **B10**; its G2 gate is open | chess-a0r.3.95, chess-4wb, chess-a0r.27 |
| CR-46 | Computer-computer draw correction with legacy journal recovery | Approved 2026-12-01, **B11**; GATE-115 G2 open | chess-a0r.21, .21.8, chess-ama |
| CR-45 | Interrupted Store set-aside | Approved 2026-12-01, **B12**; G2 returned; G2 and G3 open | chess-a0r.22, .23, .28, chess-45r, chess-kn0 |
| CR-47 | Keep `analysis_used` in `GameEnd` | Approved 2026-12-01, **B12**; G3 contract choice approved; finding open | chess-19w, chess-a0r.24, .29, chess-d22 |
| CR-48 | `think_ms` canonical form (UT-APP-16) | Approved 2026-12-01, **B12**; G2 direction approved 2026-12-02 | chess-i82, chess-a0r.25, .3.109, chess-zhn |
| CR-49 | Controlled DAT-8 and Store alignment for CR-45 | Approved, **B13**; independent reviews returned rework | chess-a0r.3.101, .3.104, chess-9fd |
| CR-50 | GATE-115 feasibility and independent review | Approved, **B14**; both tasks closed; second review returned rework | chess-a0r.3.103, .3.105, chess-y84 |
| CR-51 | GATE-115 first-run recovery ordering | Approved 2026-12-02 (design and review only), **B15**; first review returned rework; no second pass delivered | chess-a0r.3.106, .3.110, chess-bxr |
| CR-52 | Recovery guard and lock lifetime for CR-45 | Approved 2026-12-02 (design and review only), **B15**; reviews returned rework; revision v0.2 not verified | chess-a0r.3.107, .3.111, chess-kqz |
| CR-53 | `analysis_used` unknown-outcome timeout contract | Approved 2026-12-02 (design and review only), **B15**; no deadline or public error approved; design in progress | chess-a0r.3.108, .3.112, chess-273 |
| CR-54 | Scope reduction for GATE-115 and CR-45 | **DRAFT. Not approved, not baselined.** | chess-a0r.3.113, .3.114, chess-cn6 |

- B8 to B15 are local Beads baselines. None includes a Git commit, push or remote Beads sync. Records: `.pm/baseline-b8.jsonl` to `baseline-b15.jsonl`, and `.pm/B12-` to `B15-baseline-record-*.md`.
- `.pm/CR-49-recovery-guard-decision-2026-12-02.md` is the decision package for what the tracker calls CR-52.
- **Numbering:** the new Decision Log rows in `docs/requirements.md` are labelled "Tracker CR-42" to "Tracker CR-54". From CR-42 on, the tracker numbers continue after the Decision Log's last entry (CR-41), so no separate Decision Log number or Amendment 8 extension number was assigned. Below CR-42 the two series do collide: earlier program change requests CR-1 to CR-4 reuse numbers that the Decision Log uses for other entries. Nothing was renumbered.

### Other decisions (as recorded in the tracker)
- **GATE-113 (`chess-store` part C, G3) approved by Brian Prascher, 2026-11-30** (chess-a0r.3.69, gate chess-e80), after his Option A authorization (chess-a0r.3.68). The missing power-loss test was accepted as an open release risk (chess-a0r.3.70, chess-a0r.3.71).
- **F-A04 to F-A08 Option A confirmed, 2026-11-30** (chess-a0r.3.36). This resolves the open record conflict in the 2026-11-30 entry below. The D-119 empty-database choice is chess-a0r.3.80.
- **Process dispositions:** exception C1 accepted (chess-a0r.3.75); C5 close-record findings dispositioned (chess-a0r.3.76, .3.93, .3.94); the D4R-03 symlink fix accepted as a deliverable (chess-a0r.3.83, gate chess-t38).
- **App A findings:** "fix" chosen for FIND-APP-A-001 and -002 (`.pm/PHASE3-HUMAN-DECISIONS-B8.md`); FIND-APP-A-REV-001 led to CR-47 (chess-a0r.3.12.10) and the UT-APP-16 finding to CR-48 (chess-a0r.3.12.23).
- **GATE-115 is open (chess-ama).** Returned for reconciliation on 2026-12-01 (chess-a0r.21.9) and again for one design and review cycle on 2026-12-02 (chess-a0r.3.102). Brian chose to continue the CR-46 path for chess-a0r.3.96 (chess-a0r.26). Corrective acceptance gate chess-26s is open.
- **CR-44:** Brian ruled gate chess-4wb not ready to pass while chess-a0r.3.96 is open (chess-a0r.27).
- **CR-45:** scope choices L1, D1 and the v1.2 boundary (chess-a0r.22.7 to .9); power-loss, volume-coverage and root-lock evidence gaps accepted as risks (chess-a0r.22.10 to .13). Pre-marker misclassification risk chess-a0r.22.14 is open.
- **Scope simplification, 2026-12-02, relayed:** "Go with option A" (chess-a0r.3.113), passed to the program manager by the coordinating session. It chooses an option only. It is not approval of the CR-54 text or of a B16 baseline, not a gate pass, and not acceptance of any finding or risk. The summary it answered did not mention the two failing `chess-domain` tests. Until CR-54 is approved, the decisions it would replace stand; the program manager has put the affected tasks on hold.

### Built (in the checkpoint; not accepted as a whole)
- **`chess-store` part C** (backup, restore, row import and export): task closed after rework and a fresh Reviewer re-check that passed (chess-a0r.3.8, .3.9). Test counts are in those beads; none were re-run for this entry.
- **GATE-109 condition 3** (three failpoints) implementation condition closed (chess-a0r.3.60). This does not approve a release.
- **`chess-store` `create_fresh`:** code present; the task is blocked and not accepted (chess-a0r.3.81.3).
- **`chess-app` part A:** partly built, does not compile with warnings denied; GATE-114 (G1) is pending.
- **GATE-115 `chess-domain` change:** present and unaccepted.

### Open gates
chess-cn6 (CR-54 approval and B16), chess-ama (GATE-115 G2), chess-26s (corrective acceptance), chess-45r (CR-45 G2), chess-kn0 (CR-45 G3), chess-4wb (`AnalysisWorker` G2), and G-4 (chess-a0r.3.25). The CR-54 draft would close chess-45r and chess-kn0 as superseded, not passed; that has not happened. GATE-114 awaits a System Architect desk review.

### Not done, not verified
- `chess-app` part B, the protocol types, the CLI and the server are not started (plan section 1).
- Not verified by the systems engineer: every test result above, the contents of the checkpoint diff, the baseline snapshots, and the review verdicts.
- Not run: power loss. The plan reports no result for a hosted CI run, Intel, the online `npm audit` path, sanitizers or cargo-mutants.
- Earlier entries below remain history; where they say GATE-113 is pending or F-A04 to F-A08 are unresolved, this entry supersedes them.

## GATE-112 approved; D4 closed; B7 baseline recorded; part C in progress: 2026-11-30

Records brought up to date by the systems engineer (G0 record keeping) after the project continued without the program manager. Sources are the tracker beads named below; the systems engineer re-ran nothing.

### Decisions
- **GATE-112 (`chess-store` part D4, G3 with G2 public surface) approved by Brian Prascher, 2026-11-29**, by direct user message (bead chess-7cq): "with the package's API, SDD and finding dispositions". Approval section added to `docs/engineering/gates/GATE-112-chess-store-D4.md`; its older "OPEN. NOT APPROVED" statuses are kept as history and marked superseded. Recorded as **CR-40**.
- **Option 3+ ruling of 2026-11-28 (relayed; beads chess-658 and chess-a0r.3.66), recorded as CR-39:** accept and document. FIND-D4F-R01 second half and FIND-D4F-R02 accepted by name as risks; the small R03 fix and the eight test gaps authorised; the one-claim redesign not pursued now (revisit when part C file movers or a long-lived multi-process launcher appear). The detect-only safety net was estimated at 6 to 10 engineering hours including review; no work order was authorised. This supersedes the 2026-11-27 route (protocol review, second fix round, third re-check) in CR-38.
- **Accepted by name at GATE-112:** D4R-08 (the built `open_for_resume` signature), `DoneNameCollision`, FIND-D4F-R01 second half, FIND-D4F-R02, FIND-D4V-03 and FIND-D4V-04.
- **Baseline B7 recorded 2026-11-29** (bead chess-a0r.3.67; `.pm/baseline-b7-approval.md`, `.pm/baseline-b7.jsonl`; 253 records stamped; the missing B6 Dolt branch pointer accepted as a recorded exception). Recorded as **CR-41**, with the store and app SDD alignment to the GATE-112 contract (store SDD 3.5.1, 3.7.1, 3.7.3, 3.9.1, 3.9.2, 3.10.1, 3.11.3, 3.11.4; app SDD IFR-APP-03, DD-APP-09). Independent architecture review PASS is a tracker record.

### Built
- **D4 closed (bead chess-a0r.3.40, 2026-11-29).** The R03 fix and the eight test gaps are built. **Engineer-reported evidence:** UT-ST-091, CT-ST-003/009/080/084/088/089 and BM-ST-02 pass; offline CI 1,193 workspace and 679 feature-enabled store tests, zero failures; fresh limited software review and architect G1 desk review passed.
- **The PM gate re-run of 2026-11-30 FAILED at rustfmt**, because the partial edits of part C are not yet formatted. The offline gate is being repaired as part of part C. Until then the 2026-11-29 CI figures above are the engineer's and were not reproduced on the current working tree.
- **Part C (`chess-a0r.3.8`) is in progress; GATE-113 is PENDING.** The backup half is built. Restore and `RowIo` are not built yet. Uncommitted work is in the working tree; nothing was committed or pushed by this record update.

### Open record conflict
- **Bead chess-a0r.3.36 (F-A04..F-A08) was reopened on 2026-11-29 by another model** (process-compliance finding C9: the 2026-11-11 close had no close reason or decision reference), pending Brian's ruling. The program manager had closed these decisions on Brian's relayed rulings of 2026-11-11 (bead chess-a0r.3.48; requirements CR-23 and CR-24; store SDD dated note 11). The two sets of records disagree: `docs/engineering/store-completion-allocation.md` section 9.4 and store SDD note 9 still say F-A04..F-A08 are "not ruled" (written before the ruling). **This is unresolved.** `CreateFreshStore` stays excluded from part C until Brian re-confirms F-A07. No requirement or SDD text was changed here.

### Not done, not verified
- GATE-113 (part C) is not approved; restore, `RowIo`, the failure-mode campaign and CT-ST-070 are not built; the `chess-a0r.3.60` failpoint condition remains open before first release.
- The detect-only safety net is not commissioned. FIND-D4F-R04, R05 and R06 remain deferred to the next protocol review.
- Not verified by the systems engineer: the D4 test counts, the SDD alignment diff and its independent review, the B7 tracker state. All are tracker or engineer statements.
- The offline gate is failing on the working tree (rustfmt) as of 2026-11-30.
- Not run: power loss, a hosted CI run, Intel, the online `npm audit` path, sanitizers and cargo-mutants.
- The 2026-11-27 entry below remains history; where it says GATE-112 is not approved, this entry supersedes it.

## GATE-111 approved with conditions; GATE-110 conditions closed; D4 re-check failed: 2026-11-27

Brian Prascher approved GATE-111 (store part D3, G3 with G2 public items) with conditions on 2026-11-27, in a genuine user message relayed by the coordinator (decision bead chess-a0r.3.63, baseline B6; no verbatim quotation). Brian committed, merged to `main` and pushed. The Decision Log text is entered in `docs/requirements.md` as **CR-38** (change-history extension 28). The edits that record this are the systems engineer's uncommitted G0 record keeping.

### Decisions
- **Gates approved so far:** GATE-108, GATE-109 and GATE-110 (CR-35, CR-36, CR-37) and now **GATE-111 with conditions** (CR-38). **GATE-110: all conditions closed** (condition 1 accepted: the structural source-text pin in `tie_break.rs` stands; conditions 2 and 3 closed).
- **GATE-111 conditions (tracked in bead chess-a0r.3.64):** the four test gaps R17, R29, R37 and R48 closed by tests that fail on the old behaviour: **open**. D3RL-01 **REFUSE**: a later-only batch after `unpark_game` is refused with a typed error, not applied over a hole: **open** (decided, not built). D3RL-04: a retry cap for transient SQLite errors: **open** (decided, not built). The G2 names, bounds (256 and 4 096, ESTIMATES) and the transient list are accepted as built: **closed**. The `ended_at` (D-144) and `matchup` (D-146) rules are part of this approval: **closed**.
- **GATE-112 (D4) not approved.** The limited fresh re-check of the D4 fixes (`docs/engineering/review-chess-store-D4-fixes.md`) returned **FAIL for the fixes**: two more Majors, FIND-D4F-R01 and FIND-D4F-R02. Brian accepted the program manager's route: the System Architect reviews the resume protocol as a whole (one claim protocol, one lock order), then the engineer's second fix round, then a third fresh limited re-check. The D4 protocol review is in progress.

### Not done, not verified
- D3RL-01 REFUSE, the D3RL-04 retry cap and the four test gaps are **not built**.
- GATE-112 is not approved; D4 re-check findings R01 and R02 are open and the `open_for_resume` signature and public surface (FIND-D4R-08) are not decided.
- Store part C and `chess-app` are not started.
- Not verified: the D2 suite status behind GATE-109 condition 1 (a program manager figure, not re-run by the systems engineer).
- Not run: power loss, a hosted CI run, Intel, the online `npm audit` path, sanitizers and cargo-mutants.
- The 2026-11-26 entry below remains history; where it says GATE-111 is not approved or GATE-110 conditions are open, this entry supersedes it.

## GATE-110 approved with conditions; store part D4 review fixes built, re-check pending: 2026-11-26

Brian Prascher approved GATE-110 (store part D5: statistics rows, evaluations, variations, job queue; G2) with three conditions on 2026-11-26, in a genuine user message relayed by the coordinator (decision bead chess-a0r.3.61, baseline B6; no verbatim quotation). Brian committed and merged to `main` locally; it is not yet pushed. The Decision Log text is entered in `docs/requirements.md` as **CR-37** (change-history extension 27). The edits that record this are the systems engineer's uncommitted G0 record keeping.

### Decisions
- **GATE-110 approved with conditions** (the program manager's recommended conditions, accepted; wording in bead chess-a0r.3.61). State of each:
  1. The F2-03 tie-break (`id` for equal `started_at`) is pinned by a test that does not depend on a planted index, or accepted as is: **open**, bead chess-a0r.3.62 (software engineer).
  2. The UT-ST-038 scanner status over `api_analysis.rs` and `store/d5.rs` is stated: **open**, same bead. Stated in the GATE-110 record: the scanner reads `api.rs`, `store.rs`, `error.rs` and `datadir.rs` only, so it does not cover the two D5 files `[OBS]`.
  3. GATE-111's edits to D5 files are listed in GATE-111: **closed** by the GATE-111 record update (GATE-111 names no D5 file in its own scope; the 2026-11-24 rulings touched `repo/stats.rs` and `repo/game.rs`).
- **Superseded wording:** the 2026-11-25 entry below says GATE-110 is not approved; that was true on 2026-11-25. GATE-108, GATE-109 and GATE-110 are now approved with conditions (CR-35, CR-36, CR-37).

### Built
- **Store part D4 review fixes (engineer-reported, committed on `main`):** the fresh reviewer found one Major (a second resumer could move a live journal aside and leave two writers; FIND-D4R-01) and the engineer found a second Major-rated finding in the same family while proving the fix (`settle_rebase_files` ran without a lock; FIND-D4F-01). Both are fixed: a resume claims the game with an exclusive `.rebase` and re-checks under that claim. The review's Minor findings (symlinks, row status, rebase completeness, report, recovery time bound) are fixed by the engineer. 46 of 48 new hand mutants were killed (engineer's figure; the two survivors are argued, not killed). The full gate `CHESS_CI_OFFLINE=1 ci/check.sh` printed "All gates passed" (134 test binaries, 0 failed); the figure is the program manager's, from bead chess-a0r.3.40, and the systems engineer did not re-run it. These fixes are not yet reviewed: the limited fresh re-check has not run.

### Not done, not verified
- **GATE-111 (D3, G3) and GATE-112 (D4, G3) are not approved.** Both are Brian's. D4 has not had its limited fresh re-check of the fixes, and its open points for Brian (the `open_for_resume` signature and public surface, FIND-D4R-08) are not decided. Store part C and `chess-app` are not started.
- GATE-110 conditions 1 and 2 are open (chess-a0r.3.62). GATE-109 condition 1 closes when GATE-111 is decided; its condition 3 (three unwired failpoints) is open before the first release (chess-a0r.3.60).
- Not verified: the 134-binary result and the mutant counts (the systems engineer did not re-run them); whether the UT-ST-038 scanner would pass over the two D5 files (not run).
- Not run: power loss, a hosted CI run, Intel, the online `npm audit` path, sanitizers and cargo-mutants.

## Store part D4 built; GATE-109 approved with conditions: 2026-11-25

Brian Prascher approved GATE-109 (store part D2, G3 with G2 public items) with conditions on 2026-11-25 in a genuine user message relayed by the coordinator (decision bead chess-a0r.3.59, baseline B6). The Decision Log text is entered in `docs/requirements.md` as **CR-36**. The D4 code is committed on branch `feat/step2-store-d4` and merged to `main` (Brian committed, merged and pushed). The documents named below as corrected are uncommitted edits of the systems engineer.

### Built
- **`chess-store` part D4 (chess-a0r.3.40):** `open_for_resume`, rebase orchestration, start-up recovery inside `Store::open`, the B-R03 repair (`close_final`, using `same_file`), the B-R05 repair (an incomplete `.rebase` is moved to `damaged/`, bytes kept), the whole journal applied in one call, and the B-R04 fix (an 80 ms lock grace in `create`).
- **Verification:** `CHESS_CI_OFFLINE=1 ci/check.sh` printed "All gates passed" (130 test binaries, 0 failed), run by the program manager on 2026-11-25; the systems engineer did not re-run it. D4 was verified by two engineers (per the tracker relay; bead chess-a0r.3.40 is still IN_PROGRESS). D4 test counts, hand mutants (57 of 62 killed, 5 survivors judged non-defects by the author) and kill rounds are the engineers' figures and were not re-run. **A fresh Reviewer pass on D4 has not run; D4 is built and engineer-verified, not reviewed or accepted.**

### Decisions
- **GATE-109 (store part D2: game lifecycle writes and ratings): approved with conditions.** Conditions and their state: (1) GATE-111 re-lists its edits to D2 files and the D2 tests stay green: **pending until GATE-111 is decided**; the list is entered in the GATE-111 record (`repo/finalize.rs`, `repo/lifecycle.rs`, `repo/game.rs`, and the queue drain in `store.rs` and `thread.rs`) and the D2 suite is green in the PM full gate of 2026-11-25 (130 test binaries); (2) F2-05 (`set_analysis_used` refuses a game that is not `in_progress`, unless the flag is already set) is accepted as built: **closed**; (3) the three unwired failpoints (`finalize.after_journal_end`, `finalize.after_commit_before_rename`, `reset.after_commit_before_voided_record`) are wired before the first release: **open**, bead chess-a0r.3.60 (a code grep on 2026-11-25 finds no production call site for the three names).
- **GATE-108 condition 3 (B-R04 status) is met:** the D4 engineer states B-R04 fixed and verified (an 80 ms lock grace in `create`; 0 spurious `Locked` in 30 000 in-thread and 4 000 cross-process creates, idle machine; `step2-store-D4-evidence.md` section 6). That is the engineer's claim, not reviewed. The four GATE-108 conditions are closed. B-R03 and B-R05 are fixed in D4 by the engineer and await the Reviewer pass and GATE-112.
- **Decision Log:** CR-36 (GATE-109 approval, G3, public items G2); change-history extension 26. CR-32 to CR-35 are the 2026-11-24 and 2026-11-25 entries entered before it.

### Not done
- **GATE-110 (D5), GATE-111 (D3, G3) and GATE-112 (D4, G3) are not approved.** They are Brian's; the gate records say OPEN, NOT APPROVED. GATE-109 conditions 1 and 3 are not closed.
- D4 has not had a fresh reviewer pass. D4 differs from the SDD in the `open_for_resume` return type and the `StoredMove` and `ClockPair` names; start-up recovery runs inside `Store::open`; the plan applier keeps its 5 s lock wait. These need Brian's review under GATE-112.
- Store part C and `chess-app` are not started.
- Not verified: `README.md` (not edited by the systems engineer) says "Built and reviewed" for D4 parts while noting D4 awaits its reviewer pass; read it as built and not yet reviewed. The relay carries no verbatim quotation.
- Not run: power loss, a hosted CI run, Intel, the online `npm audit` path, sanitizers and cargo-mutants.

## Phase 3 step 2 built through store part D3; GATE-108 approved with conditions: 2026-11-24 (Decision Log text entered 2026-11-25)

Brian Prascher ruled on 2026-11-24 and approved GATE-108 on 2026-11-25, in genuine user messages relayed by the coordinator. Rulings are in decision beads chess-a0r.3.52, chess-a0r.3.56 and chess-a0r.3.58 (baseline B6). The code is committed on branch `feat/step2-core-services`.

### Built
- **`chess-engine`:** UCI wrapper, driver, arbiter, pool and a fake engine for tests. Stockfish 19 is fetched by `third_party/stockfish/fetch.sh`, and CI fetches it before the gate.
- **`chess-store`:** SQLite repositories, the per-game journal (CRC frames, flushed before each move is acknowledged), rebase, leases, the process registry, the open path (first launch, interrupted creation, `create_fresh`), finalize, rating and statistics, and the backlog for applying journal records (parts A, B, D1, D2, D5, D3).
- **Verification:** `CHESS_CI_OFFLINE=1 ci/check.sh` printed "All gates passed" (114 test binaries, 0 failed), run by the program manager. Reviewer and engineer test, mutation and kill-round figures are in `docs/engineering/` and are theirs, not re-run.

### Decisions
- **GATE-108 (store part B, G3; open path G2): approved with conditions by Brian Prascher (2026-11-25).** Conditions: the approval covers the format as of the reviewer's snapshot (the `ended_at` and matchup rules are approved under GATE-111); F2-07 accepted as closed; the engineer states the status of B-R04; the gate record is brought up to date (G0). State of the conditions: (1) stands; (2) accepted; (3) **pending**, the D4 engineer states the B-R04 status (not found in the evidence); (4) done by the 2026-11-25 edit of the four gate records.
- **D3 rulings, all accepted as recommended:** the journal refuses `ended_at` or `wall_ms` of 0 or below; a game parks on the first permanent error, with an inspect and clear API and a bound on the queue; `Start.matchup` text `hh|hc|cc`; the new public surface; imported games excluded from statistics; NULL `started_at` last in `list_games`; the `$TMPDIR` dependency of the hot-journal rule accepted. B-R03 and B-R05 are assigned to D4.
- **Decision Log text is entered in `docs/requirements.md`:** **CR-32** (G3: `ended_at` rule, uncurable-batch policy, `matchup` text), **CR-33** (G2: new public surface, `$TMPDIR` dependency), **CR-34** (smaller items; B-R03 and B-R05 assigned to D4; gate order) and **CR-35** (the GATE-108 approval with its four conditions). No requirement statement, pass criterion or ID changed.
- **Earlier 2026-11-22 and 2026-11-23 rulings** are recorded as CR-26 to CR-31 (see the entry below).

### Not done
- **Only GATE-108 is approved, with conditions; condition 3 (B-R04 status) is pending.** **GATE-109 (D2, G3), GATE-110 (D5, G2) and GATE-111 (D3, G3) are not approved.** They are Brian's and are presented to him one at a time; the four gate records are up to date and say OPEN, NOT APPROVED for 109 to 111.
- Open: B-R03, B-R05 (D4); minor findings in chess-a0r.3.57; D4, store part C and `chess-app` are not started.
- Not verified: the relay carries no verbatim quotation; the class of some D3 items differs between the relay and the architect (see CR-34). The documents are uncommitted edits of the systems engineer.
- Not run: power loss, a hosted CI run, Intel, the online `npm audit` path, sanitizers and cargo-mutants.

## Brian Prascher's 2026-11-22 and 2026-11-23 store rework rulings recorded (CR-26 to CR-31): 2026-11-23

Documentation only. Brian Prascher ruled on 2026-11-22 and 2026-11-23 in genuine user messages relayed by the coordinator (tracker chess-a0r.3.50; no verbatim quotation). Baseline B6. Six Decision Log entries, split by gate class: **CR-26** (G2, 2026-11-22), **CR-27** (G3, 2026-11-22), **CR-28** (smaller items, 2026-11-22), **CR-29** (G2, 2026-11-23), **CR-30** (G3, 2026-11-23), **CR-31** (G1, 2026-11-23). The systems engineer approved nothing and committed nothing. **The code changes are being reviewed; no gate is approved. GATE-108, GATE-109 and GATE-110 are Brian's and have not been given. Delegation of G2 and G3 decisions to the program manager remains declined.**

### Decisions recorded
- **CR-26 (G2):** NF-4: an empty or schemaless `chess.db` beside journals, backups or backup files is refused with `Missing` and `create_fresh` is offered (supersedes the CR-25 reading that it opens silently); `create_fresh` confirmed; FIND-007 as is; 43 s first-launch `Busy` retry accepted; FIND-D5-02 B (variation by `(game, from_ply, pgn)`, idempotent save, `VariationRef` dropped).
- **CR-27 (G3):** part B (journal) approved as built (CH-1, 2, 3, 6, 7, 8, 10, 12, 13, 14, FIND-B-01); FIND-B-06 option A narrowed (rollback exception only for a database with no players and no games); CH-4 (encode and decode), CH-5 B, CH-11 B, FIND-B-11 B (tolerant decode). **FIND-B-R03 and FIND-B-R05 are not dispositioned: open, owner D4.**
- **CR-28:** FIND-D5-01 A, D2-04 `aborted`, D2-02 ordering, `VoidSpec` field `game`, failpoints `abort.`, `void.`, `reset.before_commit`, FIND-E5 and OQ-EN-004.
- **CR-29 (G2):** FIND-RW1-01 two-class trace rule: SQLite `-wal` and `-journal` sidecars are not data traces on their own; real data traces still refuse; a zero-length `chess.db` with a non-empty `-wal` stays refused; the 1 s settle wait is removed.
- **CR-30 (G3):** `analysis_used` is a latch (finalize ORs the stored flag); rebase idempotence kept; CH-5 reading as built; payloads must be JSON objects; clock text follows the domain (`0+0` refused).
- **CR-31 (G1):** terminal data validated for shape only; stats and list order `(started_at, id)` with `limit` = oldest N; no `variation(game_id)` index now; failpoint registry and the related package items accepted.
- Decision numbers are the architect's (Addendum M, D-125 to D-136) and are cited as "(architect)"; none is assigned by the systems engineer.

### Documents changed
| Document | Change | Status |
|---|---|---|
| `docs/requirements.md` | Decision Log CR-26 to CR-31; change-history rows (extensions 16 to 21); header sentence; one dated DAT-5 note (NF-4 and the trace rule; supersedes the 2026-11-11 note) | Amendment 8, extensions 16 to 21 |
| `RELEASE_NOTES.md` | This entry | n/a |

No requirement statement, pass criterion or ID changed. Nothing was renumbered.

### Not done, not verified
- **No gate approved.** GATE-108, GATE-109 and GATE-110 are Brian's and not given; the code changes are under review.
- **Open, owner D4:** FIND-B-R03 (`close_final` not crash-idempotent) and FIND-B-R05 (`settle_rebase_files` can install an incomplete `.rebase`); the program manager recommends D4 fixes them; no ruling.
- **Not edited here (other owners):** `docs/architecture.md` and the store, app and engine SDDs (the architect; Addendum M not read for this entry). The store verification cases NF2-1 to 11, NF4-1 to 19, VAR-1 to 12 and the journal tests need CT-ST numbers from the engineer; not allocated, no case added to `docs/requirements.md`. The front-end wording of the `StoreMissing` prompt (empty database file) is for the front-end SDD owners.
- Relay gaps: the gate class of several items was not stated (entered as the architect classes them); whether Brian saw the architect's amended `create_fresh` reading (leaves an empty `chess.db`); the source section of "payloads must be JSON objects" and "clock text follows the domain" was not located; the architect's residual risks R-NF4-1 to R-NF4-3 are not separately dispositioned.
- The CR-25 note on NF-4 sits under DAT-5 in `docs/requirements.md` although CR-25 calls it a DAT-2 note; left as is.
- No code or test was run; nothing was independently reviewed. Tracker beads were not created, closed or commented by this task.

## Brian Prascher's 2026-11-11 decisions recorded (CR-23, CR-24, CR-25): 2026-11-11

Documentation only. Brian Prascher decided on 2026-11-11 in genuine user messages relayed by the coordinator (tracker chess-a0r.3.48; no verbatim quotation). Baseline B6. Three Decision Log entries, one per gate class: **CR-23** (G2), **CR-24** (G3), **CR-25** (smaller items accepted as proposed; gate class not stated). The systems engineer approved nothing and committed nothing. Process note: delegation of G2 and G3 decisions to the program manager was **not** granted (change request chess-a0r.19 amended); G2 and G3 stay with Brian.

### Decisions recorded
- **CR-23 (G2):** EF-03 CI change approved (`ci/check.sh` fails when the real Stockfish binary is absent, opt-out `CHESS_ALLOW_STOCKFISH_SKIP=1`; `ci.yml` fetches via `third_party/stockfish/fetch.sh`; store test-support stage; skip warning repeated at the end; Brian commits `fetch.sh` and its `.gitignore` himself). F-A05 (`HasUnfinishedGames{ids}`), F-A07 (`Store::create_fresh`) and E4 (`AppEngine` enum dispatch, synchronous factory) accepted per the architect's recommendations (option A each). Decision numbers are the architect's (D-116 onward), cited as "(architect)".
- **CR-24 (G3):** F-A04 (`k = 0` on rows with NULL `game_id`) and F-A06 (preferences passed in, base-time initial clock checkpoint, `self_play` and `custom_start` derived in the store) accepted per the architect's recommendations (option A).
- **CR-25:** F-A08 (`store_uuid` from `RandomState` bytes, no new edge); **OQ-31** (Ctrl-Z is a no-op key in the TUI); the D-109 reading (scratch-file create and remove errors stay `Unavailable`); the CR-22 reading of CR-5 (the "is kept" bullet limits DAT-5 pruning only); TBC-11 non-blocking, **stays OPEN for release** (no licence ruling); store rework behaviours: empty `chess.db` is a first-launch state, `first_launch` true for exactly the opener that created the schema with a `Busy` retry on first launch, `Corrupt` replaces `Internal` for unreadable stored values, a missing `store.id` is not recreated (FIND-007), and an empty `chess.db` with traces opens as a first launch (NF-4). **FIND-007 and NF-4 are the two items Brian was asked to confirm explicitly; they are entered as accepted and flagged.**

### Documents changed
| Document | Change | Status |
|---|---|---|
| `docs/requirements.md` | Decision Log CR-23, CR-24, CR-25; change-history rows (extensions 13 to 15); header sentence; one dated DAT-2 note (NF-4 and FIND-007 reading); TBC-11 register note | Amendment 8, extensions 13 to 15 |
| `docs/design/SDD-chess-cli.md` | 1.0.2 to **1.0.3** (OQ-31): section 5 "Signals" row, A5, DD-CLI-6, UF-CLI-9, header, change-log row, approval record. Status stays BASELINED; text not independently reviewed | BASELINED, not reviewed |
| `RELEASE_NOTES.md` | This entry | n/a |

### Not done, not verified
- **Not edited here (other owners):** `docs/architecture.md` and the store, app, engine and desktop SDDs (the architect enters D-116 onward and the SDD notes; not read for this entry). The CI files were not read or reviewed by the systems engineer; the CI change is Brian's approval, not a review.
- The relay did not say whether `backups/` is set aside by `create_fresh` (open detail of the F-A07 recommendation).
- NF-4 weakens the DAT-2 and DAT-5 "missing store" alert for a zero-length `chess.db`; the DAT-2 note records it, and no distinguishing rule was decided.
- That crossterm raw mode clears `ISIG` on macOS, and `chess-domain` `rating_series` use of `k`, were not read or run. The Ctrl-Z PTY test has no ID yet.
- Part B journal format: **not decided, not recorded**, by instruction.
- No code or test was run; nothing was independently reviewed. Tracker beads were not created, closed or commented by this task.

## DAT-6 backup replacement ruling recorded (CR-22): 2026-11-10

Documentation only (G2 record keeping). Brian Prascher ruled on 2026-11-10, relayed by the coordinator (tracker chess-a0r.3.42; no verbatim quotation). Baseline B5. The systems engineer approved nothing and committed nothing.

### Decision recorded (CR-22)
- Brian keeps his F-A02 ruling: for v1 the pre-upgrade backup `chess.db.bak-v<N>` is **replaced**, against the DAT-6 note (CR-5) that the copy "is kept". This closes the conflict flagged with CR-21.
- DAT-6 gains one dated note (replacement is intended for v1 and is to be revisited for later versions: store SDD OQ-ST-006, tracker chess-a0r.3.35, architecture D-108) and one verification case (retry after a failed migration succeeds; a failed new backup leaves the previous good copy unchanged; a restored pre-upgrade copy upgraded again replaces the old backup), written to agree with store SDD CT-ST-019 and CT-ST-090. The DAT-6 statement and existing pass criteria are unchanged.

### Documents changed
| Document | Change | Status |
|---|---|---|
| `docs/requirements.md` | Decision Log CR-22; change-history row (extension 12); header sentence; DAT-6 note and verification case | Amendment 8, extension 12 |
| `RELEASE_NOTES.md` | This entry | n/a |

### Not done, not verified
- Architecture and store SDD text are the architect's and were not edited. The policy after v1 (OQ-ST-006) is open.
- My reading of the CR-5 "is kept" bullet as a limit on DAT-5 pruning is an interpretation, to confirm.
- No code or test was run; nothing was independently reviewed.

## SIGHUP rule confirmed and PLAT-4 amended; TBC-11, Stockfish tag commit and architect decisions recorded (CR-20, CR-21): 2026-11-09

Documentation only. Brian Prascher decided on 2026-11-09 in genuine user messages relayed by the coordinator (tracker chess-a0r.3.34; no verbatim quotation was supplied). Two Decision Log entries: **CR-20** (G3: PLAT-4) and **CR-21** (G0 record of other decisions). Baseline B5. Nothing was approved by the systems engineer, and nothing was committed.

### Decisions recorded
- **CR-20 (G3):** SIGHUP exits 4 in headless runs and 0 in `chess serve` is confirmed. PLAT-4 gains an amendment bullet: SIGHUP stops `chess serve` like SIGINT and SIGTERM (no confirmation, games suspended, exit 0). One PLAT-4 verification case and one CLI-5 verification case (headless SIGINT and SIGHUP exit 4) are added. The PLAT-4 statement and every existing pass criterion are unchanged; the old Stopping bullet is kept as history. Revert path is written in the amendment bullet.
- **CR-21 (G0):** TBC-11 is **still open**, open for release, owner Brian Prascher; his "Ok" accepted the non-blocking handling and is not a licence ruling (tracker chess-a0r.3.30 stays open). The Stockfish 19 tag commit `edb0d9db6731067ec50ce619ff372b463bc4dd5d` is confirmed (supersedes the "not confirmed" of CR-18). The chess-a0r.3.31 items (`PINNED_UCI_ELO_RANGE` 1320..=3190, D-71 and D-83 wording, workspace `unsafe_code` forbid, F7 fallback C, CLI SIGTSTP handling, `serde` for `desktop-tauri`) and the F-A02 REPLACE ruling for the v1 backup file are recorded as pointers only; the architect enters them (D-108 onward) and no D number is assigned here.
- **Open questions of SDD-chess-cli 1.0.1:** OQ-CLI-008, -009, -010 and -011 are all still open; the confirmation did not answer them.

### Documents changed
| Document | Change | Status |
|---|---|---|
| `docs/requirements.md` | Decision Log CR-20 and CR-21; change-history rows (extensions 10, 11); header sentence; PLAT-4 amendment bullet and verification case; CLI-5 note and verification case; register notes TBD-26, TBD-36, TBC-11; one dated note under IF-4 | Amendment 8, extensions 10 and 11 |
| `docs/design/SDD-chess-cli.md` | 1.0.1 to **1.0.2** (G3 wording): DD-CLI-8 and DD-CLI-9 sentences only, header, change-log row, review record. Status stays BASELINED; text not independently reviewed | BASELINED, not reviewed |
| `docs/use_cases/UC-4_start_local_web_server.md`, `UC-27_run_scripted_headless_game.md` | 1.0 to 1.0.1: SIGHUP named in extension *b (UC-4) and 3b (UC-27) | Amendment, not reviewed |
| `RELEASE_NOTES.md` | This entry | n/a |

### Not done, not verified
- **Not edited here (other owners):** `docs/architecture.md` (6.1, D-36 row, D-108 onward) and the store, app and engine SDDs; the README exit table; `docs/functional_decomp.md` F-8.12 (still says SIGINT or SIGTERM); the SIGTSTP text of SDD-chess-cli section 3 and DD-CLI-6 stays as written until the architect's entry.
- **Reading to confirm:** "the PLAT-4 extension" is read as adding SIGHUP only; no other signal was named in the relayed text.
- **Conflict flagged, not resolved:** F-A02 REPLACE against the DAT-6 note (CR-5) that the pre-upgrade copy "is kept". No DAT-6 verification case covers retry after a failed migration.
- No code was run; no test was executed; the SDD and use-case text was not independently reviewed.

## Step-2 dependency decisions, TBD-36 exit status, Stockfish 19 facts recorded (CR-18, CR-19): 2026-11-09

Documentation only (G0 record keeping) plus one G3 amendment of `SDD-chess-cli`. Brian Prascher (G2/G3 approver) decided on 2026-11-09, typed in session and relayed by the coordinator (no verbatim quotation was supplied). Two Decision Log entries: **CR-18** (G2: dependencies, CI product, Stockfish 19 facts) and **CR-19** (G3: TBD-36, public CLI surface; separate because it has its own gate, amends CLI-4 and CLI-5 notes and has its own revert path). `docs/requirements.md` stays 1.0, Amendment 8, now extensions 8 and 9. **No requirement statement, pass criterion or ID changed. Nothing was renumbered.** Trackers: chess-a0r.3.2, chess-dfi, chess-85m, chess-a0r.3.3, chess-a0r.3.5 (CR-18); chess-a0r.3.16 (closed by the PM), chess-a0r.3.17 (CR-19).

### Decisions recorded (CR-18, G2)
- **Step-2 dependency lookup** (`docs/engineering/dependency-lookup-step2.md` v0.2, `step2-deps-findings-packages.md`): DL2-1 to DL2-13 and DL2-15 accepted as recommended; DL2-14 confirmed (no `libc`, no `rustix` in `chess-store`); F1 (TypeScript 7.0.2 side-by-side route), F2 (`npm audit --omit=dev` gates; full tree non-gating) and the VULN-001 triage (`not_affected`, dev-only) accepted; F3 option B (one `deny.toml` `ignore` entry for RUSTSEC-2026-0441 plus a VULN-004 revisit); F4 option A (one `deny.toml` change); F5 option A with `serde` (derive) a direct dependency of `chess-cli`; F7 option B (60-minute Vitest browser-mode spike with a fallback agreed in advance). The architecture rows are D-101..D-105 (architect).
- **chess-85m:** option C: GitHub Actions with SHA-pinned actions; `ci/check.sh` is the gate of record.
- **Stockfish 19:** archive SHA-256 `a1f0e3bc...adaa77` confirmed against the release page; the tag commit `edb0d9db...` is **not** confirmed.
- **TBC-7, TBC-8, TBC-9 closed as to fact** (chess-a0r.3.5; evidence `docs/engineering/stockfish19-fetch-results.md`): `lipo` lists `x86_64 arm64`; `UCI_Elo` 1320 to 3190 (default 1320); the shipped `Copying.txt` is GPL Version 3. **Compatibility with GPL-3.0-or-later (D-10) is for Brian and is not asserted:** new register item **TBC-11** (also the licence of the embedded NNUE net).

### Decisions recorded (CR-19, G3: TBD-36 closed)
- **A1:** a signal stop (SIGINT, SIGTERM, SIGHUP) exits **4** in every run form except `chess serve`, which exits 0. Plain mode handles SIGINT like SIGTERM; plain-mode end of input with an unfinished game is `quit`, exit 0.
- **B1:** one fixed exit map for every run form (0 success; 1 usage, setup, refusal or cancellation; 2 engine unavailable; 3 store error; 4 signal) with six sub-rules: declined or cancelled exits 1; PGN import exits 0 if all games were imported or skipped, 1 if any failed; `install-cli` failures exit 1; `calibrate` is outside the contract; fatal start-up or engine failure exits with its class; `--help`, `--version` and successful listings exit 0, `stats <unknown>` exits 1.
- **C1:** no new setup flag; `--version` added (exit 0).
- Effect on users and scripts: the numbers become a scripting contract once released (D-36). A script that waits for 143 after SIGTERM sees 4.

### Documents changed
| Document | Change | Status |
|---|---|---|
| `docs/requirements.md` | Decision Log CR-18 and CR-19; change-history rows (extensions 8, 9); header sentence; CLI-4 and CLI-5 amendment bullets, a "Superseded" bullet for the 2026-10-31 note and a verification addition in CLI-5; one dated note under IF-4; register: TBD-36 and TBC-7, -8, -9 closed, TBD-21 note, TBC-11 added | Stays 1.0, Amendment 8 |
| `docs/design/SDD-chess-cli.md` | 1.0 to **1.0.1** (G3 contract text): A3 rewritten (rules ER-1 to ER-8); DD-CLI-1, -2, -6, -7, -8, -9, -10, -11, -12, section 7, UF-CLI-2, -5, -6, -10, OQ-CLI-002 closed, OQ-CLI-008 to -011 opened, RAT-CLI-13 added (RAT-CLI-11 superseded), CLI-5 trace row; test rows UT-CLI-08, CT-CLI-04..12, CT-CLI-13, E2E-CLI-03..07, -10..14, -15..20 amended and UT-CLI-019, UT-CLI-020, CT-CLI-022 to CT-CLI-024, E2E-CLI-24 to E2E-CLI-27 added | Stays BASELINED. Amendment text not independently reviewed, no desk review |
| `docs/engineering/decision-package-tbd36-cli-surface.md` | 0.1 to 0.2: ruling recorded; new section 12 lists the verification additions for the software engineer | Working record |
| `RELEASE_NOTES.md` | This entry | n/a |

### Not done, not verified
- **Not edited here (other owners):** `docs/architecture.md` (D-101..D-105, 3.4, ASM-3, 6.1 exit paragraph and the D-36 row; the architect); the README exit table; SDD-app 4.4, SDD-ui CT-UI-12; `Cargo.toml`, `deny.toml`, `package.json`, `ci/`, `.github/workflows/ci.yml` and `third_party/stockfish/fetch.sh` (software engineer). Their working-tree changes seen in `git status` are not part of this entry and were not reviewed.
- **Inferences in CR-19, to confirm (OQ-CLI-008 to OQ-CLI-011):** cancel at the ECO prompt and end of input at a prompt of a subcommand read as exit 1; stdout write failure proposed as exit 1; whether `-V` exists; what a signal mid-PGN-import leaves stored (the core's rule). SIGHUP for headless runs and `serve` extends signals named in CR-5 and PLAT-4; PLAT-4 text is not amended.
- **Carried from CR-18:** the F7 fallback was not named in the ruling as relayed; the specific action pin values, a named macOS image, branch protection and the first hosted CI run were not stated; the Stockfish tag commit is unconfirmed and `fetch.sh` does not check it; `UCI_Elo` out-of-range behaviour is not determined; no Intel hardware run.
- **Not run:** nothing was built or executed for this entry; no Mermaid block changed. Test rows are planned designs, not results. No Reviewer pass was made of this entry or of the SDD amendment; the Decision Log wording relays the coordinator's summary and not Brian's words.

## Follow-up decisions recorded (CR-17): per-payload Latin-1, pre-release `v1`, mode-policy changes: 2026-11-09

Documentation for the decisions (G0 record keeping) plus G1 text amendments of two SDDs and the architecture addendum. Brian Prascher (G2/G3 approver) decided on 2026-11-09, typed in session and relayed by the coordinator (no verbatim quotation was supplied); logged as **CR-17** (`docs/requirements.md`, Decision Log and change history, Amendment 8, extension 7). **No requirement statement, pass criterion, verification-case content or ID changed. Nothing was renumbered.** The six decision beads of CR-16 (chess-b9j, chess-9mm, chess-7m5, chess-4yc, chess-ebi, chess-0yz) are cited as one group by his decision. Trackers: chess-9o7 (closed), chess-n3h, chess-3ey (closed), chess-9iy.

### Decisions recorded (CR-17; architecture D-96 to D-100, Addendum I)
- **Latin-1 per payload, option B (D-96; G3; closes OQ-29 and OQ-RUL-006):** each PGN tag value and comment is decoded on its own (valid UTF-8 kept, otherwise that payload alone is read as Latin-1). `ImportWarning::Latin1Fallback` is now once per fallback payload (was once per game). All-UTF-8 and all-Latin-1 files give the same output as before; only a file that mixes encodings reads differently, and its `canonical_form` bytes and `content_hash` change if it is imported again.
- **A byte change to `canonical_form` before the first release still counts as `v1` (D-97; G3):** each such change still needs Brian Prascher's decision.
- **R-1 (D-98; G1):** `SelectClock` is removed from the in-game actions and answers `state_not_allowed`; `check_setup` owns the clock rules.
- **R-2 (D-99; G1):** Training `WhatIf` on a live game only in `AwaitingMove` with a human to move; finished games unconditional.
- **PD-2 (D-100; G1):** `RespondDraw` by a wrong answerer keeps the generic `state_not_allowed`.
- No ADR files for D-90 and D-91.

### SDD changes
| Document | Change | Status |
|---|---|---|
| `docs/design/SDD-chess-rules.md` | 1.0 to **1.0.1** (amendment: 3.11.8 per payload, warnings, D-97 version rule, UT-RUL-036, OQ-RUL-006 closed) | Stays BASELINED. Amendment text not independently reviewed |
| `docs/design/SDD-chess-domain.md` | 1.0.1 to **1.0.2** (amendment: policy table and notes for R-1, R-2, PD-2, UT-DOM-130, OQ-DOM-018 added) | Stays BASELINED. Amendment text not independently reviewed |
| `docs/architecture.md` | **Addendum I** (11.4.17): D-96 to D-100, GATE-014, dated notes under 4.4 and 4.5 (no table row or enum text rewritten), OQ-29 closed | Architect text; no approval claimed |
| `docs/design/AMENDMENT-step1-reconciliation.md` | Section 8 (index, drafts, FOR BRIAN) | Working record |

### Code changed (working tree, uncommitted; stated carefully)
- `crates/chess-rules` reader (tracker chess-n3h): Latin-1 decided per payload; new `tests/latin1_per_payload.rs`; `pgn.rs` and `warnings.rs` expectations changed as the new rule requires (Reviewer: no test removed, skipped or loosened `[OBS git diff, review-latin1-policy-recheck.md]`).
- `crates/chess-domain` policy (tracker chess-3ey): R-1 and R-2 in `policy.rs`; `policy_independent_table.txt`, `policy.rs` and `policy_independent.rs` tests updated.

### Checks run (cited from the records, not re-run for this entry)
- Author's differential, rules `[RAN, step1-rules-conditions-evidence.md]`: 300 000 generated files (600 436 games); **0 differences in 200 227 pure (all-UTF-8 or all-Latin-1) files** on tags, moves, result, `canonical_form` bytes, `write_pgn`, errors and all warnings except `Latin1Fallback`; mixed files equal the old reader on the same file transcoded per payload, 0 differences in 270 782 files (the generator is sensitive: old and new differ on 93 869 of 99 773 mixed files).
- Reviewer's separate differential `[RAN, review-latin1-policy-recheck.md]`: 4 seeds x 100 000 iterations x 5 file classes, 0 failures; the only difference found is FIND-001 below. Mutation on the changed reader functions: 34 mutants, 22 caught, 10 unviable, 2 missed (FIND-007, pre-existing, not in the diff). Reviewer's policy sweep: `SelectClock` allowed in 0 of 108 000 rows; `TrainingUntimed` produced 0 times (was 1 296).
- `cargo test -p chess-domain` `[RAN, step1-domain-conditions-evidence.md]`: 232 passed, 0 failed.
- Workspace `[RAN by the program manager, relayed by the coordinator]`: 476 tests passed, 0 failed, 4 ignored; `ci/check.sh` exit 0 (`All gates passed.`; `npm audit` skipped offline); deep perft (`--release -- --ignored`) 4 passed (also `[RAN]` by the Reviewer).
- Coverage `[RAN, evidence files]`: chess-rules lines 97.68 % after the Latin-1 change; chess-domain lines 98.90 % (policy.rs 0 missed lines).
- Reviewer re-check `docs/engineering/review-latin1-policy-recheck.md`: **PASS WITH CONDITIONS**, no critical or major finding. Conformance to SEI CERT or any other standard is not claimed.

### Review findings still open (all minor or informational)
| ID | Finding | Disposition needed |
|---|---|---|
| FIND-001 (minor) | An all-Latin-1 game whose `FEN` tag is longer than 128 characters reports a different `BadFen(TooLong { len })` length than before (error value only; no stored output) | Accept and document, or fix (owner of chess-rules / desk review) |
| FIND-002, FIND-003 (minor) | Stale comment in `policy_independent_table.txt` line 53; test name `ut_rul_020_..._per_game_...` still says "per_game" (renaming would change a test ID the SDD references) | Wording follow-ups (test owner) |
| FIND-004 (info) | `Action::SelectClock`, `ActionKind::SelectClock` and `DeniedReason::TrainingUntimed` are permanently unreachable from `Policy::check` | Decision on retiring them: see "Still open for Brian" |
FIND-005 to FIND-007 are informational and need no action by this entry.

### Still open for Brian Prascher (not decided by this entry)
1. **Retire `DeniedReason::TrainingUntimed`?** A protocol enum change (G2). The architect recommends retiring it before `chess-app` first generates the TypeScript types (Medium confidence; a dead variant is harmless, so urgency is low).
2. **Confirm the reading of architecture 4.4 and 4.5:** D-98 and D-99 are G1 inside `chess-domain` with dated notes only, not a G2 rewrite of a baselined table. Say so if the table text should be edited instead.
3. **Reviewer text review of `SDD-chess-rules`:** not requested; open note only (the rules SDD text, including 1.0.1, has had no independent Reviewer text review).

### Not done, not verified
- Systems Engineer confirmation of the applied domain wording (domain SDD OQ-DOM-018) is pending; chess-g1h (policy readings F-D6, PD-1 to PD-4) was still open when read.
- System-architect desk review of the new rules reader and domain policy code is pending; no approval of the code or of the amended SDD text is claimed.
- Test, coverage, mutation and differential figures are cited from the records, not re-run here. Intel Macs: not tested. `npm audit`: skipped (offline).
- Whether `SDD-ui` or `test-strategy.md` rely on what-if in `DrawOffered` was not searched (architect's note, `[UNV]`).
- Consumers of the changed behaviour (`chess-app`, `chess-server`, CLI, UI) do not exist yet; impact unassessed.

### Documents changed by this entry
- `docs/requirements.md` (stays 1.0, Amendment 8, now extension 7; header date 2026-11-09): CR-17 Decision Log row, change-history row, header sentence, and one cross-reference in CR-16's "Not decided" sentence.
- `RELEASE_NOTES.md`: this entry.
- `CLAUDE.md`, `README.md`: unchanged (CLAUDE.md already states nine SDDs baselined v1.0; the 1.0.1 and 1.0.2 amendments keep that true).

## Step-1 decisions recorded (CR-16), SDD-chess-rules baselined v1.0: 2026-11-09

Documentation-only for the records (G0 record keeping) plus the SDD baseline label, which is Brian Prascher's decision B4. Brian Prascher (G2/G3 approver) decided on 2026-11-09 at gate G-3 (**passed with conditions**, tracker chess-y7e); his words, typed in session and relayed by the coordinator: "I accept the PM's recommendations above. Do the work to implement these decisions, but do not start Phase 3 until I say." Logged as **CR-16** in `docs/requirements.md` (Amendment 8, extension 6). **No requirement statement, pass criterion, verification-case content, decision text or ID changed. Nothing was renumbered. Phase 3 is not started and is not authorised by this entry.**

### Decisions recorded (CR-16; architecture D-90 to D-95, Addendum H)
- **B1, `canonical_form` v1 frozen (chess-b9j; D-90):** golden bytes (two standard-start games and one custom-start game), `CANONICAL_FORM_VERSION = 1`, a deterministic marker for a mainline move that is illegal in the replay, control-character collapse in tag values accepted.
- **B2, `ROSTER_NAMESPACE` accepted (chess-9mm; D-91):** `aa98d4a0-fa10-585f-a6a6-268551d362c9`.
- **B3, ply base (chess-7m5; D-92):** the journal stores the domain ply value; the store applier writes `MOVE.ply` = journal ply + 1.
- **B4, in-crate PGN tokenizer (chess-4yc; D-93):** accepted in place of `pgn-reader` (not a dependency). `SDD-chess-rules` is baselined at v1.0 (see below).
- **B5, final clocks (chess-ebi; D-94):** the final clocks of a finished game are not journaled; no `Clock` fact before `Ended`.
- **B6, reader warnings list (chess-0yz; D-95).**
- The six decision beads are cited as one group; the B-to-D numbering is the architect's.

### SDD changes
| SDD | Change | Status |
|---|---|---|
| `docs/design/SDD-chess-rules.md` | 0.3.5 DRAFT to 0.4 DRAFT (reconciliation to the code, with a re-check addendum row), then **1.0 BASELINED** (label change only, 2026-11-09) | **Baselined by Brian Prascher (G2, decision B4).** The code had a G1 desk review and a Reviewer re-check (both PASS WITH CONDITIONS). **The SDD text itself had no independent Reviewer text review.** Open conditions are listed in its Approver cell |
| `docs/design/SDD-chess-domain.md` | 1.0 to 1.0.1 (amendment; status stays BASELINED) | Amendment text is G1; not independently reviewed |
| `docs/design/SDD-chess-store.md`, `SDD-chess-app.md` | 1.0.1 notes on the ply base only | No DDL, record or protocol change; no approval claimed |
| `docs/architecture.md` | Addendum H (11.4.16): D-90 to D-95, GATE-013, OQ-29 | CR-16 placeholder filled by the systems engineer; nothing else edited here |
| `docs/design/AMENDMENT-step1-reconciliation.md` | Index, FOR BRIAN list, drafts of these entries | CR-16 reference filled |

Nine SDDs are now baselined v1.0 (rules added to the eight of 2026-11-05).

### Code now present (stated carefully)
Step-1 code is in the working tree: `crates/chess-rules`, `crates/chess-domain`, `ci/` (`check.sh`, crate-edge and ECO checks) and `third_party/eco` (ECO data). The other crates (`chess-store`, `chess-engine`, `chess-app`, `chess-server`, `chess-cli`) are empty scaffolds; `ui/` holds only package and TypeScript configuration files and `desktop/src-tauri` a manifest and `main.rs`; I did not inspect `main.rs` beyond its presence `[OBS file list 2026-11-09]`. The step-1 files were not committed at the time of this entry (`git status`, session start).
What the evidence files record (cited, not re-run for this entry):
- `cargo test -p chess-rules` `[RAN, step1-rules-conditions-evidence.md]` all targets ok (e.g. pgn 65, rules 37, notation 29, fen 15, rework 15, warnings 13, canonical_v1 8; lib 8 plus 4 ignored deep perft, which passed with `--release -- --ignored`). Further `recheck.rs` tests were added in the re-check fixes.
- `cargo test -p chess-domain` `[RAN, step1-domain-conditions-evidence.md]` 227 passed, 0 failed (before one more test added in the re-check fixes).
- `ci/check.sh` `[RAN, rules evidence "Recheck fixes"]` ended "All gates passed." (fmt, build, clippy -D warnings, workspace tests, crate edges, ECO checksums, cargo-deny; `npm audit` skipped, offline).
- Coverage `[RAN, evidence files]`: chess-rules lines 97.70 %, chess-domain lines 98.90 %.
- Reviewer re-check `[RAN by the Reviewer, review-step1-recheck.md]`: 320 000 random legal games gave zero byte differences in `canonical_form` between the committed code and the working tree; 400 000 reader fuzz inputs and a 40 MB nesting bomb gave no panic; mutation runs (58 domain, 77 rules mutants) left only three equivalent survivors.
- Conformance to SEI CERT or any other standard is not claimed.

### Open conditions (changes from the 2026-11-06 table; read from the tracker 2026-11-09)
| Tracker | Condition | Status |
|---|---|---|
| chess-ddu, chess-bix, chess-ckq, chess-y5j | as listed 2026-11-06 | unchanged, still open |
| chess-2bb | XC-DOM-A8-5 result recorded | Recorded as resolved in the domain and rules SDD text and the shared drift-guard table (en passant row is `parse_error`); **the bead is still open** (program manager to close) |
| chess-fwm (C-R2), chess-r5z (C-D1) | rules and domain SDD amendment text | Text entered (rules 0.4 then 1.0, domain 1.0.1); **beads still open** (program manager to close) |
| chess-f6t, chess-maf, chess-pdc, chess-94x, chess-gx6, chess-oa9, chess-1vm | G-3 code conditions C-R3 to C-R6, C-D2 to C-D4 | **Closed** (tracker); chess-921 (re-check SDD text) closed |
| chess-9ao | C-D6: carry D9 into the chess-app code review | Open (before chess-app code) |
| chess-g1h | Systems Engineer confirmation of policy readings F-D6 (a)-(e), PD-1..PD-4 | Open |
| chess-9o7 | Per-payload Latin-1 decision | Open (decision needed) |
| TBD-36 | Deferred | unchanged |

### FOR BRIAN: still undecided (not decided by this entry)
1. Per-payload or whole-game Latin-1 decoding (OQ-29, OQ-RUL-006, chess-9o7; G3; changes `canonical_form` and `content_hash` for mixed-encoding imports; cheapest before the first stored hash).
2. After the B1 freeze, is a byte change of `v1` before the first release a conscious decision, or does it stay `v1` (D-68 (d), ASM-6)? The SDD text says only that a change to the pinned bytes needs his decision (G3, text).
3. Systems Engineer items: R-1 (`SelectClock` in an in-progress Strict game, OQ-DOM-014), R-2 (Training `WhatIf` while a draw offer to the computer is pending, OQ-DOM-015), PD-2 (reason code for a wrong draw answerer, OQ-DOM-011; touches the protocol, G2).
4. Whether ADR files are wanted for D-90 and D-91 (GATE-013 follows the repository's practice of D rows plus the door table).
5. Whether the six decision beads may be cited as one group (this entry does so; the architect did not assert which bead belongs to which decision).
6. The 0.4 rules SDD text said a Reviewer re-check of the SDD text was required before baselining; none is recorded and B4 as relayed names only the reconciliation amendment. Confirm that the baseline stands as is, or ask for the text review.

### Documents changed
- `docs/requirements.md` (stays 1.0, Amendment 8, now extension 6; header date 2026-11-09): CR-16 Decision Log row, change-history row, header.
- `docs/design/SDD-chess-rules.md`: Version, Date, Approver, Status, change-log row 1.0, section 12 rows, CR-16 reference.
- `docs/design/SDD-chess-domain.md`, `SDD-chess-store.md`, `SDD-chess-app.md`, `docs/architecture.md`, `docs/design/AMENDMENT-step1-reconciliation.md`: the CR-16 placeholder only.
- `CLAUDE.md`: stale factual lines only (baselined SDD count, code status). `README.md` is not edited here.
- `RELEASE_NOTES.md`: this entry.

### Not done, not verified
- No test, build or lint was re-run for this entry; all figures above are cited from the evidence files and are `[RAN]` by their authors, not by the author of this entry.
- No independent Reviewer text review of `SDD-chess-rules` or of the domain 1.0.1 text. The PGN Standard and FIDE Laws were not re-read `[UNV]`.
- Intel Macs: not run. Phase 3 and later: not started. Beads were not changed by this entry.
- Mermaid blocks were not edited; no diagram validation was needed or run.

## TBR-4 closed, OQ-17 part 1 accepted, rules SDD intent: 2026-11-06

Documentation-only (G0 record keeping). No code exists. Brian Prascher (G2 approver) ruled on 2026-11-06 (his words: "Close TBR-4 as is and I accept your recommendations for the other two decisions above"); logged as **CR-15**. **No requirement statement, pass criterion, verification-case content, decision text or ID changed. Nothing was renumbered.**

### Decisions recorded (CR-15)
- **TBR-4 closed (tracker chess-e64).** The NFR-2 full-sync refusal verification case is accepted as written (mapping to CT-ST-085, CT-ST-001, CT-APP-33). His 2026-11-05 ruling (TBR-4 kept open as a condition of the SDD baseline v1.0) supersedes CR-12 item 5 and FIND-R23-005, which said "accepted before the store SDD is baselined". CR-12 is not amended.
- **OQ-17 part 1 accepted (G2; tracker chess-out).** `docs/engineering/dependency-lookup-step1.md` v0.2 is accepted; no content change, version stays 0.2. The first Cargo.toml entry may now be made, still only via plan task chess-a0r.2.2, which is not started and is not authorised by this entry. Part 2 (steps 2 and 3 crates, chess-a0r.3.2) is unaffected.
- **`SDD-chess-rules` (0.3.5 DRAFT): decided intent** is to baseline it at v1.0 together with the first step-1 code; trigger: the first `chess-rules` code lands and its review passes (tasks chess-a0r.2.3 to chess-a0r.2.5 and chess-a0r.2.9). It is **not baselined now**.

### Phase 1 closed
- **Phase 1 (design closure, `chess-a0r.1`) is closed:** all 55 children are closed, the last being OQ-17 part 1 (`chess-a0r.1.49`). The plan baseline stays B4. No Phase 2 task is started or authorised by this entry; the next task is `chess-a0r.2.2` (Cargo workspace, CI and quality-gate scaffolding), which needs Brian Prascher's go-ahead. The tracker holds 153 issues: 75 closed, 78 open, none in progress.

### Open conditions (changes from the 2026-11-05 table)
| Tracker | Condition | Status |
|---|---|---|
| chess-e64 | TBR-4 | **Closed 2026-11-06 (CR-15)** |
| chess-out | OQ-17 part 1 acceptance | **Closed 2026-11-06 (CR-15)** |
| chess-ddu, chess-bix, chess-2bb, chess-ckq, TBD-36 | as listed 2026-11-05 | unchanged, still open |

### Documents changed
- `docs/requirements.md` (stays 1.0, Amendment 8, now extension 5; header date 2026-11-06): CR-15 Decision Log row and change-history row; dated notes in the NFR-2 Verification cell and the TBR-4 register row (case text unchanged); header.
- `docs/engineering/dependency-lookup-step1.md`: status line only.
- `RELEASE_NOTES.md`: this entry; superseded-by notes in the 2026-11-05 entry.

### Not done, not verified
- Baselined SDDs `SDD-chess-store` (section 2.x matrix row at line ~970 says the mapping "is the text to accept before this SDD is baselined"; change-log 1.0 row lists chess-e64 and chess-out as open) and `SDD-chess-app` (change-log 1.0 row) carry the 2026-11-05 wording. They are history as of their date; not edited, because they are baselined documents. Suggest the software-engineer refresh them with the next SDD revision.
- No test, build or run exists.

## SDD baseline v1.0: 2026-11-05

Documentation-only (G0 record keeping). No code exists. Brian Prascher (G2/G3 approver) ruled on 2026-11-05 (tracker chess-a0r.1.53) accepting the program manager's recommendations; work order CR-4 task T-D (chess-a0r.1.54.4). **No requirement statement, pass criterion, decision text or ID changed. Nothing was renumbered.** The Decision Log entry is **CR-14** in `docs/requirements.md`. This entry supersedes the line "The SDD baseline v1.0 decision (`chess-a0r.1.11`, G2) is NOT made" in the entry below, which is history as of its date.

### Baselined at v1.0 (label change only; no design content changed)
| SDD | Version before | Version now |
|---|---|---|
| `docs/design/SDD-chess-domain.md` | 0.4.6 DRAFT | **1.0 BASELINED** |
| `docs/design/SDD-chess-store.md` | 0.4.5 DRAFT | **1.0 BASELINED** |
| `docs/design/SDD-chess-engine.md` | 0.3.4 DRAFT | **1.0 BASELINED** |
| `docs/design/SDD-chess-app.md` | 0.4.8 DRAFT | **1.0 BASELINED** |
| `docs/design/SDD-chess-cli.md` | 0.4.5 DRAFT | **1.0 BASELINED** |
| `docs/design/SDD-chess-server.md` | 0.4.2 DRAFT | **1.0 BASELINED** |
| `docs/design/SDD-ui.md` | 0.4.5 DRAFT | **1.0 BASELINED** |
| `docs/design/SDD-desktop-tauri.md` | 0.4.3 DRAFT | **1.0 BASELINED** |

Each SDD has a change-log row 1.0, an Approver and Gate-record statement ("baselined at v1.0 by Brian Prascher, G2, 2026-11-05; G1 desk reviews as recorded; open conditions listed") and a baseline row in its review record. The change logs of the CLI, server, UI and Tauri SDDs were re-sorted into version order (FIND-R23-007, mechanical; no row text changed). No other approval is claimed.

**Not baselined: `SDD-chess-rules` (0.3.5 DRAFT).** It was readiness-checked separately and the ruling did not name it. Open question for Brian: baseline it, and when. *(Superseded 2026-11-06, CR-15: intent is to baseline it with the first step-1 code.)*

### Rulings recorded (CR-14)
- OQ-APP-015: option B (D-89); desk review `SDD-G1-rereview-2026-11-05.md` APPROVE WITH CONDITIONS; fix pass applied.
- TBR-5: N >= 10 000 generated cases per NFR-3 property per run accepted as **PROVISIONAL** (runtime measured at step 1). TBR-4 stays open and is carried as a condition *(superseded 2026-11-06: TBR-4 closed, CR-15)*. CR-12 item 5 and FIND-R23-005 said TBR-4 should be accepted before the store SDD baseline; Brian is asked to confirm the reading. CR-12 is not amended.
- Draw-offer interval is not counted (D-78 default stands; the DAT-3 case accepts the shortfall). TBD-36 is deferred to chess-a0r.3.16 and stays open in the register. ASM-9 closes at the baseline (architecture.md is edited by the architect, not in this entry). OQ-17 part 1 reissue waits for Brian's final G2 acceptance *(superseded 2026-11-06: accepted, CR-15)*.

### Open conditions (owner, date)
| Tracker | Condition | Owner | Due |
|---|---|---|---|
| chess-ddu | OQ-APP-016(b), FND-RR2-04 and FND-RR2-06 | software-engineer, architect desk review | before CLI and UI reducers are coded |
| chess-bix | architecture 11.4.15 fact 8 and D-89 untimed-game alignment | architect | with the next architecture amendment, before app code |
| chess-2bb | XC-DOM-A8-5 | software-engineer | step-1 domain code |
| chess-e64 | TBR-4 (NFR-2 full-sync refusal case) | systems-engineer proposes, Brian reviews | before store code, chess-a0r.3.6. **Closed 2026-11-06 (CR-15).** |
| chess-out | OQ-17 part 1: final G2 acceptance of `dependency-lookup-step1.md` v0.2 | Brian Prascher | before the first Cargo.toml entry, chess-a0r.2.2. **Closed 2026-11-06 (CR-15).** |
| chess-ckq | OQ-14 spike scope and GATE-101+ records | software-engineer | first store code; each block's first code task |
| (register) TBD-36 | CLI signal and subcommand exit status (G3) | Brian Prascher | chess-a0r.3.16, before CLI code |

### Accepted residual risks
- FIND-R23-015: lightly reviewed text (accepted by Brian).
- The fix-pass text applied after the G1 limited re-review was not independently re-reviewed.
- OQ-APP-016(b) is open, Minor.

### Other documents changed
- `docs/requirements.md` (stays 1.0, Amendment 8, extension 4): CR-14; TBR-5, TBR-4 and TBD-36 register notes (TBD-36 close-by now names chess-a0r.3.16, FIND-R23-011); header and change-history row.
- `docs/engineering/SWE-001-engagement-profile.md`: "Upstream artifacts" row now says eight SDDs are baselined v1.0 and the rules SDD is DRAFT. Its other upstream citations (requirements through CR-12, architecture through D-88) were not refreshed here.
- `README.md` status lead and the Project management paragraph; `CLAUDE.md` document-map line 5 and the Architecture-in-brief SDD sentence.
- `docs/architecture.md`: not edited by this entry (the architect closes ASM-9 and aligns wording in parallel).

### Not done, not verified
- Stale "upstream baselines read" statements in `SDD-chess-domain` (header row, "not re-read for 0.4.5"), `SDD-chess-engine` (header row) and `SDD-chess-store` (section 2.1) were not refreshed: a refresh would claim a re-read that was not done. They need an owner (suggest software-engineer, with chess-bix).
- No test, build or run exists; every claim about code is design text.

## Status wording and record keeping after G-2: 2026-11-05

Documentation-only (G0). No code exists. **This entry records status wording and register edits. It records no new decision, no new gate result and no change to any requirement statement, pass criterion, decision text or ID. Nothing was renumbered.** It closes two items listed as open in the 2026-11-04 entry below: the Decision Log entry for the G-2 closure is now written (CR-13), and most of the stale "OQ-16 is open" wording now carries a dated pointer. That entry stays as history.

### Readiness verdict (not a baseline decision)
- `docs/engineering/readiness-step2-3.md` (new, a fresh reviewer-stance invocation, 2026-11-05) gives **READY-WITH-CONDITIONS for all eight blocks** (`chess-domain`, `chess-store`, `chess-engine`, `chess-app`, `chess-cli`, `chess-server`, `ui`, `desktop-tauri`): 0 Blocker, 5 Major, 10 Minor, conditions dated to the step that needs them. It is findings and questions only and approves nothing.
- **The SDD baseline v1.0 decision (`chess-a0r.1.11`, G2) is NOT made.** It is Brian Prascher's. The SDDs stay DRAFT.

### Changed, per document
- `docs/requirements.md` (stays 1.0, Amendment 8; header date 2026-11-05): Decision Log entry **CR-13** (G-2 passed, OQ-16 closed 2026-11-04; supersedes "OQ-16 stays open" in CR-10, CR-11 and CR-12, whose rows are unchanged; recommended case count N for TBR-5 as a proposal, not binding; ASM-DOM-008 reading confirmed as an interpretation); change-history row and header status extended for CR-13; register: **TBR-5 added** (NFR-3 has no case count N, finding RR-S-3; Brian decides, G2), TBD-36 close-by wording corrected ("before step 5" matched no step of architecture section 13), TBR-4 close-by wording corrected (it stays open; not accepted). No requirement statement changed.
- `docs/architecture.md`: change-log row 2026-11-05 (status-wording pass, no amendment number, no addendum, no decision added). Pointers after the sentences that said OQ-16 is open or the Board pass is required; OQ-22 closed (its condition was met); ASM-9 annotated and left open pending a ruling; section 3.4 Rust and Node notes refreshed (`[RAN 2026-11-05]` on the development Mac: Rust 1.99.1, Node v26.13.0; other machines not checked).
- SDDs (all still DRAFT, G0/G1 wording, not reviewed): `SDD-chess-rules` 0.3.4, `SDD-chess-domain` 0.4.4, `SDD-chess-store` 0.4.4, `SDD-chess-app` 0.4.5, `SDD-chess-engine` 0.3.4, `SDD-chess-cli` 0.4.2, `SDD-chess-server` 0.4.2, `SDD-ui` 0.4.2, `SDD-desktop-tauri` 0.4.2.
- `CLAUDE.md`: the status line on the SDDs and OQ-16 now says OQ-16 closed on 2026-11-04 (Brian Prascher, G-2, chess-a0r.1.47), SDDs are 0.3.x/0.4.x DRAFT, and Brian has not decided the SDD baseline.
- `docs/engineering/SWE-001-engagement-profile.md`: 1.1.1 (2026-11-05), wording update.
- `docs/engineering/readiness-step2-3.md`: new (see above).
- `README.md`: the document table said "Amendment 3" for requirements and "amendment 3" for the architecture. It now says Amendment 8 (and addenda A to F for the architecture).

### Open at this release
- **SDD baseline v1.0 (`chess-a0r.1.11`, G2): Brian's decision, not made.**
- **TBR-5** (NFR-3 case count N), **TBR-4** (NFR-2 full-sync refusal case, until the store SDD baseline) and **TBD-36** (CLI signal exit status, G3) are open for Brian.
- **No `chess-store` code starts until** the `flock`/`F_FULLFSYNC` spike (`chess-a0r.3.1`, OQ-14), the part 2 crate lookups (`chess-a0r.3.2`, OQ-17) and `chess-domain` part B (`chess-a0r.2.7`) close. OQ-16 no longer blocks it.
- The draw-offer time before a stop (`chess-a0r.1.45`, G3), ASM-9, and the post-G-2 minors (`chess-a0r.1.38`).
- Nothing is built. Every test, crash and timing claim is design text, not run.

## Gate G-2 passed and OQ-16 closed: 2026-11-04

Documentation-only. No code exists. Nothing here changes a requirement statement, a decision text or a number. The entries below this one that say OQ-16 is open are dated history; this entry supersedes them.

### Recorded: Brian Prascher's decisions of 2026-11-04 (beads chess-a0r.1.47)
- **D-83 added cases confirmed (G2):** synthesize `Start` from the stored row when the intact journal run lacks it; do not rebase a final or voided game; use no-replace renames; sync both directories.
- **Gate G-2 (`chess-cdb`) passed and OQ-16 closed.** Basis: the stored-format batch is applied (Amendment 8 and addenda B to F); the architect and systems-engineer desk reviews and the limited re-review were each PASS WITH CONDITIONS; the conditions were addressed in text; the closing pass was checked mechanically (ID scan, Mermaid validation, version headers); Brian's word. No reviewer has seen the closing-pass text, and the Board was a single same-family reviewer that ran no ATAM, security or performance lens (see GATE-008).
- **Not decided:** the SDD baseline v1.0 (`chess-a0r.1.11`, G2). The SDDs stay DRAFT (store 0.4.3, app 0.4.4, domain 0.4.3, rules 0.3.3, engine 0.3.3, cli, ui, desktop-tauri and server 0.4.1). The draw-offer time before a stop (`chess-a0r.1.45`, G3) stays as designed, with no stamp on draw facts.

### Changed
- `docs/architecture.md`: status-only edits (G0). The OQ-16 row reads "Closed ... by Brian Prascher, 2026-11-04", with the old text kept as history, and status notes on GATE-006, GATE-007, GATE-008 and D-77 part 2. No decision text or numbering changed.
- Beads: the decision record `chess-a0r.1.47`; `chess-a0r.1.46`, gate `chess-cdb` and CR-1 (`chess-a0r.16`) closed. The plan baseline is B3.

### Open at this release
- **No `chess-store` code starts until its own prerequisites close:** the `flock`/`F_FULLFSYNC` spike (`chess-a0r.3.1`, OQ-14), the part 2 crate lookups (`chess-a0r.3.2`, OQ-17) and `chess-domain` part B (`chess-a0r.2.7`). OQ-16 no longer blocks it.
- **TBR-4** (NFR-2 full-sync refusal case) stays open until the store SDD is baselined.
- **The Decision Log entry** for this closure in `docs/requirements.md` is not yet written.
- **Stale wording:** several documents still say OQ-16 is open as dated history (architecture history rows, earlier release-note entries, `SDD-chess-domain.md`, and the store and app SDD headers).
- **Post-G-2 minors** (`chess-a0r.1.38`, `chess-a0r.1.44`) and the SDD baseline decision (`chess-a0r.1.11`).
- Nothing is built. All test, crash and timing claims are design text, not run.

## CR-3 closing pass: Brian's decisions of 2026-11-04 recorded (CR-12, architecture Addendum F): 2026-11-04

Documentation-only. No code exists. Requirements Decision Log entry: CR-12. Nothing here is reviewed beyond its author, and OQ-16 stays open. No requirement statement, number or TBD status changed.

### Recorded: Brian Prascher's decisions of 2026-11-04
- **D-78 is ratified, option A (OQ-28, G2).** A game that is stopped and resumed may lose up to one turn of time at each stop; it is not required to. The DAT-3 statement is not changed. **D-79 and D-80** were ratified earlier the same day (CR-11).
- **OQ-26, option A (G2):** `NewGame` gains `started_at`, supplied by the app. **OQ-27, option A (G3):** `canonical_form` omits `SetUp` and `FEN` when the `FEN` equals the standard start. **D-83** is rated G2 and approved; D-82 stays G1. The D-71 refusal of a directory that cannot do full sync is an NFR-2 verification case, tracked as TBR-4.

### Changed
- `docs/architecture.md`: Addendum F (D-78 ratified, `NewGame.started_at`, the `canonical_form` omission, re-review findings RR-A-1 to RR-A-5 fixed as text, section 11.4.14 on the draw-offer time).
- `docs/requirements.md` (Amendment 8, extension 2): Decision Log entry CR-12; a DAT-3 time-clause verification case worded as bounds (L <= T <= U) that accepts a shortfall and requires none, including draw-offer time before the last stop, which the design's seed does not count (a design that counts it needs a stamp on draw facts, a Brian decision if wanted); an NFR-2 full-sync refusal case with TBR-4 (mapped to CT-ST-085, CT-ST-001, CT-APP-33); the RULE-8 row 4 now names UT-RUL-031, UT-DOM-115 and UT-APP-29 (also CT-RUL-004, UT-APP-39); an appended correction to CR-11 listing the final SDD versions.
- `docs/design/PROPOSED-D-78-DAT-3-for-Brian.md` 0.2 (decided, option A).
- SDDs, final versions: store 0.4.3, app 0.4.4, domain 0.4.3, rules 0.3.3, engine 0.3.3, cli 0.4.1, ui 0.4.1, desktop-tauri 0.4.1, server 0.4.1 (all DRAFT, G1 text, not reviewed).
- The older Amendment 8 section below now points to the ratification of D-78 to D-80 (RR-S-9).

### Open at this release
- **OQ-16 stays open.** No `chess-store` code starts before it closes (D-77).
- TBR-4 (NFR-2 full-sync refusal case) stays open until the store SDD baseline.

## Brian's rulings of 2026-11-04 and architecture Addendum E recorded: 2026-11-04

Documentation-only. No code exists. Requirements Decision Log entry: CR-11. Nothing here is reviewed beyond its author, and OQ-16 stays open.

### Recorded: Brian Prascher's rulings of 2026-11-04 (beads chess-a0r.1.30)
- **D-79 and D-80 are ratified** by Brian. **D-78 is not ratified.** It awaits his choice between A (accept the loss of the unfinished turn at each stop, amend DAT-3, add a verification case), B (totals in `Suspend`) and C (totals in every `Clock` record). The architect's proposal is docs/design/PROPOSED-D-78-DAT-3-for-Brian.md (recommendation A, confidence Medium). Nothing was applied: DAT-3, its verification and every time-accounting wording are unchanged. Open as OQ-28.
- **A data directory that cannot do full sync is refused** (`DurabilityUnsupported`, D-71), and the command-line program exits with class 3 (store error). Brian accepted this as a G3 decision. No new exit code number.
- Open for Brian, not applied: OQ-26 (how the game row gets the one start time, G2) and OQ-27 (the canonical form of an imported game with a standard `FEN` tag, G3).

### Added or decided: architecture Addendum E (architect, text only)
- Two OQ-16 desk reviews were held on 2026-11-04 (system-architect part and systems-engineer part); both returned PASS WITH CONDITIONS and their conditions are not met. The architect answered the architect-owned findings as D-82 to D-88: what the journal writer does after a failed append, how a damaged journal is rebased, one start time for the game row and the journal (the field is OQ-26), the end time of a game ended by the recovery re-check, how a held session behaves, a `GameEnd` followed by `Voided`, and a start that was never acknowledged. The wording of two journal fitness functions (FF-3, FF-4) is corrected, and ASM-10 is closed on design evidence (the runtime fact is not yet run).
- The store, app and domain SDDs are at 0.4.2 DRAFT. The front-end SDDs are aligned separately (chess-a0r.1.32).

### Changed: requirements (CR-11), test strategy, functional decomposition
- `docs/requirements.md`: Decision Log entry CR-11 and a change-history row; two verification additions (a RULE-8 four-start line; a pass criterion in the NFR-3 verification). **No requirement statement, number or TBD/TBR/TBC status changed.** The entry logs four readings: NFR-2's precedence sentence against D-66 (consistent), the stale D-20 pointer in DAT-3 (a) (accepted by note), the RULE-8 six-field reading, and the accepted loss of coverage-guided fuzzing under D-76.
- `docs/test-strategy.md`: header and Amendment 8 revision line, and the crash-recovery and stored-format tests named in the Integration row.
- `docs/functional_decomp.md`: F-3.9 says "run on a schedule" (D-76); an Amendment 8 note is added to the change log.
- The heading of the Amendment 8 section below no longer reads every later addendum as Brian's approval.

### Open at this release
- **OQ-16 stays open.** The conditions of both desk reviews are not met and the independent re-review has not been held. No `chess-store` code starts before OQ-16 closes (D-77). No gate is recorded as passed by this entry.
- **D-78 and DAT-3 (OQ-28)** wait for Brian. Until then the reading of DAT-3 in CR-10 is the systems engineer's interpretation, neither ratified nor reversed. A DAT-3 verification line for the time clause and the treatment of a pending draw offer in the time totals (XC-DOM-A8-4) wait with it.
- Whether the full-sync refusal is a verification case of NFR-2 or a constraint on `--data-dir` is open (CR-11 item 9); no calendar date is set.
- Nothing is implemented.

## Architecture Amendment 8 and addenda A to D recorded; verification wording follows D-76: 2026-11-04

Documentation-only. No code exists. Requirements Decision Log entry: CR-10. Brian Prascher approved architecture Amendment 8 at gate G-2 on 2026-11-04 and applied his G-1 dispositions of the independent Board pass on the store and journal (docs/design/Board-pass-store-journal.md). Addenda A to D were added the same day.

### Added or decided: architecture (Amendment 8 approved by Brian; later addenda as stated per bullet)
- The finalize time totals are carried in the `GameEnd` journal record; `custom_start` is defined once (all six FEN fields compared) and stored; a terminal position is ended, not resumed, after a crash; a failed multi-record step adopts the durable prefix; a database ahead of a damaged journal tail keeps its moves.
- OQ-20 is decided as option A (the hash of a voided game is advisory). The hash scope, the `Date` rule (UTC date of `started_at`) and a version marker in `content_hash` (`sha256:v1:<hex>`) are fixed. `Voided` gains `ended_at`; `Suspend` carries a `cause`; journal reason codes are snake_case; the `Start` record has no `started_at`. One stored-format batch of 22 items (SF-01 to SF-22) with rollback notes. A data directory without `F_FULLFSYNC` is refused.
- New decisions D-63 to D-73, GATE-008, OQ-24, OQ-25, ASM-9 to ASM-11 and Q-A20 (answered).
- Addendum A: the ECO table and `eco::lookup` stay in `chess-rules` and the "deepest named position" rule stays in `chess-domain` (D-75, readiness C-1, decided by the architect under Brian's delegation). The gateway game-state source is D-74 (`GameContextProvider`), proposed by the architect and confirmed by Brian as a G2 decision.
- Addendum B (D-76, approved by Brian): no nightly Rust toolchain is ever used; `cargo-llvm-cov` 0.9.1 is the coverage tool; `cargo-fuzz`, `libfuzzer-sys` and `arbitrary` are not used; illegal-state verification (NFR-3) uses stable-only property tests.
- Addendum C (D-77, ruled by Brian): no `calibration` Cargo feature in v1 (OQ-24 closed); no `chess-store` code of any kind before OQ-16 closes (OQ-25 closed).
- Addendum D (ruled by the architect under Brian's delegation; Brian may reverse D-78 to D-80): the time totals of a game that is suspended and resumed are seeded from the journal's existing `Move.think_ms` values, with no new journal field and with the unfinished turn at each stop not counted (D-78); `Game::replay` takes a record's `san` and `fen_after` beside each `Move` so the SAN check stays in the domain and the `Fact` does not change (D-79); a session whose journal append failed part-way accepts only queries, detach and shutdown, which write nothing, and the player resigns or aborts after resuming (D-80). D-81: `cargo-nextest` is not adopted for now; tests run with plain `cargo test`. **Superseded 2026-11-04:** D-79 and D-80 were ratified by Brian on 2026-11-04 and D-78 by option A (see CR-11 and CR-12 in requirements.md and the closing-pass section above).

### Changed: requirements (Amendment 8, CR-10) and test strategy
- **Verification wording only, per D-76 and D-81:** NFR-3, the CLI-3 verification line and the ENG verification line "E (slow, nightly)" in `docs/requirements.md`; the rows "Property" and "Calibration / strength", the quality gates and the NFR-3 check in `docs/test-strategy.md`. Stable-only random-input property tests replace "fuzz"; "nightly" now says it is a run schedule, never the nightly Rust toolchain; the 90 % line-coverage gate names `cargo-llvm-cov` 0.9.1.
- No requirement statement, number, or TBD/TBR/TBC status changed. DAT-3 is unchanged; CR-10 records the systems engineer's reading that DAT-3 gives no accuracy bound and does not forbid the loss stated in D-78 (an interpretation, which Brian may reverse).

### Open at this release
- **OQ-16 stays open.** It closes only after the stored-format batch is carried into the SDDs (chess-a0r.1.8) and a desk review by the system-architect and the systems engineer, in separate invocations from the author, has passed. No `chess-store` code starts before then (D-77).
- **No review of Amendment 8 has been held.** Brian's approval is the text of the amendment, not a review. Nothing is implemented.
- NFR-2 / TBD-23: whether the refusal of a data directory that cannot do a full sync is a verification case of NFR-2 or a new constraint on `--data-dir` is not decided.


## Project management moves to beads; delivery plan approved: 2026-11-04

Process-only release. No requirement, architecture, SDD or code text changed. No code exists yet.

### Added: project management in beads
- **Delivery plan v1 approved by Brian Prascher on 2026-11-04.** It takes the project from the SDDs at 0.3.1 DRAFT to a verified v1 release and is tracked in beads under program epic `chess-a0r`: five phase epics (P1 design closure, P2 foundation, P3 core services, P4 GUI, desktop and packaging, P5 verification and release), 69 tasks, spikes and decisions, and 10 risk issues. There are 103 dependency edges and no cycles. The plan is a draft of 87 deferred issues in beads until the program manager baselines it; that step is recorded separately.
- **Human gates G-1 to G-6** are all Brian Prascher's: G-1 Review Board findings, G-2 Amendment 8 and OQ-16, G-3 to G-5 exit of architecture steps 1 to 3, G-6 verification, residual risks and release.
- **Decisions recorded with the approval:** Review Board composition as recommended by the program manager (a software engineer in Reviewer stance, in a fresh invocation, separate from the SDD authors); the SDDs are to be baselined; autonomy levels as proposed (P1 and P2 supervised, P3 and P4 review-each, P5 run-to-gate); the later decisions (TBD-36 CLI exit statuses, the D-4 chessground spike outcome, TBD-18 wording, a clean macOS 26 install walkthrough) stay deferred to their tasks.
- **Estimates are not measured.** About 274 hours of effort plus a 20% contingency, with a longest chain of about 137 hours. There is no velocity data behind them.
- `.beads/issues.jsonl` (the passive export of the tracker) is now tracked. `AGENTS.md` and the beads block in `CLAUDE.md` were refreshed by the beads tooling.

### Open at this release
- No SDD is approved. The independent Review Board pass on D-41 to D-43 and Addendum A (OQ-16) has not been held and still blocks all `chess-store` code.
- The development Mac's Rust toolchain (1.89.0) is older than the baseline (1.99.1) and must be updated before architecture step 1. Node is at the baseline 26.13.0. The open items listed in the previous release are unchanged.

## Amendment 7, addendum C: PGN import stays two steps: 2026-11-01

Documentation-only. Brian Prascher ruled on OQ-23 and on the findings of `docs/design/SDD-v0.4-consistency-pass.md`.

### Changed: architecture
- **D-62, §5.8, OQ-23 closed:** duplicates and the ECO mismatch question stay two steps. A PGN `ImportConflicts` reply holds one kind of entry: duplicates come first with no `import_id`, then the ECO question with an `import_id`. `ResolveImport{import_id, eco}` has no `on_duplicate`; the held state keeps the policy of the creating `ImportPgn`. The archive preview is one stateless list that holds conflicts and `eco_mismatch` entries together. No protocol shape changes; the wording that allowed both kinds in one PGN reply is withdrawn.

### Changed: SDDs (all nine, G0)
- New review documents: `docs/design/SDD-v0.2-joint-review.md`, `SDD-v0.3-joint-review.md`, `SDD-v0.4-consistency-pass.md` (findings and dispositions) and `SDD-SE-desk-answers.md`.
- Version label unified to 0.3.1 DRAFT; Status rows of the CLI, server, UI and Tauri SDDs updated; D-60, D-61 and D-62 cited. App IFP-APP-03 `eco_mismatch` entry corrected to `moves_san` (no `tag_name?`); stale "architecture is being updated" wording removed; OQ-CLI-006 and OQ-UI-005 closed. Nothing is approved.

## Triage decisions and desk answers resolved, Amendment 7: 2026-10-31

Documentation-only release. No application code exists yet. The user (Brian Prascher) resolved the system-architect's 13 triage decisions and the systems engineer's 26 desk questions. Requirements Decision Log entry: CR-9 (CR-9.1 to CR-9.13; CR-9.8 to CR-9.13 added later the same day, see below).

### Changed: requirements (Amendment 7, CR-9)
- **ANA-1, ANA-3:** evaluations are shown and stored from White's point of view; centipawn loss stays from the mover's point of view (CR-9.3).
- **ANA-2:** a what-if branch started from the final position can't be saved; the save is refused with a message. This limits "optionally saves the branch" (CR-9.4).
- **DAT-2, IF-5:** the browser and desktop front-ends have an archive import size limit, stated as an estimate (TBD-35, about 24 MiB, not measured), with a message that names the limit, the file size and the CLI alternative. The CLI imports by path with no limit. PGN import stays 10 MB (TBD-25) (CR-9.5).
- **RULE-4, CLI-5:** notes pointing to the new register entries.
- **Register:** TBD-34 (custom clock limits, EST), TBD-35 (archive import size limit, EST) and TBD-36 (exit status of TUI/plain-mode signals, non-headless subcommands and extra setup flags; open, deferred) added. TBD-18 and TBD-25 noted.
- **Interpretations confirmed** with no text change: Q-SE-1, 2, 3, 4, 5, 12, 13, 18, 19, 22, 25. Q-SE-6, 7, 10, 11, 14, 15, 16, 21, 23, 24, 26 recorded as already answered by existing requirements (CR-9.2).

### Added to Amendment 7: rulings on the SDD v0.2 joint review (CR-9.8 to CR-9.13)
- **DAT-3 (CR-9.8):** an imported PGN that is a custom start (`SetUp`/`FEN`) and carries an `ECO` tag keeps the file's code, with no name from the table. A custom start without a tag stays unclassified. A sub-bullet and one verification case were added; no statement was deleted. Q-SE-24 in docs/design/SDD-SE-desk-answers.md is marked superseded (text kept).
- **ID policy (CR-9.9):** the one-time ID normalisation in the rules, domain and engine SDDs (zero-padding, `R-EN-n` to `DR-EN-nnn`, `EI-EN-02` to `EI-EN-002`) is an accepted exception to "do not renumber". Each SDD keeps its own finding prefix (`FIND-` or `UF-`). CLAUDE.md itself was not edited.
- **Recorded by reference (CR-9.10):** `content_hash` in the `GameEnd`, `Abort` and `Voided` journal payloads; the domain `Fact` carries the `DrawDropped` and state-change payloads; the store returns the highest stored `roster_index` and the app calls `first_k_after`; `chess-app` owns the calibration run; the architect settles the `ParseMove` error shape and the global event envelope. The rulings are applied by the other agents; this release records them only.
- **docs/design/SDD-v0.2-joint-review.md:** disposition section added marking the 7 items for Brian as DECIDED. Findings unchanged.
- **DAT-3 (CR-9.11):** a custom start that later reaches a named position is classified by it (code and name from the table), and a FEN equal to the standard start counts as a standard start. Two verification cases added. This removes the "standard start only" restriction in domain 3.11.9 (`EcoTable::observe`), rules FIND-RUL-7 / `eco_for_import` and app CT-APP-18; those owners must follow.
- **DAT-3, IF-2 (CR-9.12):** when an imported PGN's `ECO` tag does not match the table's classification of the position (any import, not only custom starts), the app flags it and asks the player to keep the PGN's ECO or the position classification. This supersedes "the file's code is kept" only for a mismatch; agreement, "table finds nothing" and "no tag" are unchanged. Verification cases added.
- **DAT-3, IF-2, CLI-5 (CR-9.13):** the three open ECO questions are closed. Interactive imports ask per game with "apply to all remaining"; non-interactive imports (CLI plain mode, headless) need `keep-pgn` or `keep-table`, else exit 1 with the mismatches listed and nothing written; keeping the PGN's ECO stores an empty name; the choice is not remembered in v1. Architecture D-59 (two-step import flow) accepted as proposed, which also confirms that in an archive only games without stored ECO in `games.json` are asked. DAT-3 verification gets the expected results and a non-interactive case.
- Downstream, not edited: use cases and test cases for import; exact option spelling (CLI design, G3).

### Added to Amendment 7 on 2026-11-01: corrections to the ECO import rulings (CR-9.14)
- **DAT-3, IF-2, CLI-5 (CR-9.14):** plain mode **asks** the ECO mismatch question when stdin is a terminal. Only runs with stdin not a terminal (piped or scripted) and headless runs need an explicit option, else they exit 1, list the mismatches and write nothing. This corrects the CR-9.13 and CLI-5 wording that called "CLI plain mode" non-interactive.
- CLI option values are hyphenated: `--eco keep-pgn` or `--eco keep-table` (protocol values `keep_pgn` and `keep_table`; the CLI maps).
- A kept PGN ECO is stored normalised (trimmed, upper-cased) if well-formed (A00 to E99); a malformed tag is treated as no tag; the stored name is empty.
- The start position of a custom start (ply 0) is looked up in the ECO table too. The `eco_mismatch` entry carries an additive SAN `moves` text. Archive imports are stateless and `CancelImport` is for PGN imports only. The pending-import idle time-out is a 10 minute estimate (design value, not a requirement).
- Verification cases added for plain mode at a terminal, plain mode with stdin not a terminal, ply 0, malformed tag and normalisation. Decision Log entry CR-9.14. docs/design/SDD-SE-desk-answers.md notes that OQ-DOM-009 is answered; docs/design/SDD-v0.3-joint-review.md gains a short Disposition section (findings unchanged).
- Downstream, not edited: architecture D-59 and the domain, rules, app, CLI and UI SDDs, use cases and test cases must follow.

### Changed: architecture and design
- **Architecture amendments AMD-1 to AMD-14 applied** to docs/architecture.md (the approved decisions: `chess-app -> chess-rules` edge and front-ends on `chess-app` only, concrete `Store`, UUID identities, the stored-format batch, `Query::ParseMove`, domain-computed statistics, pinned `UCI_Elo` range, feature-gated `ts-rs` and `GameCommand`, file transfer, protocol additions, dependencies in principle, White's-point-of-view scores, variation tree). The architect owns that text; see architecture.md for its change log.
- **SDDs updated to v0.2** to follow the approved decisions and the desk answers.
- **docs/design/SDD-architect-triage.md:** approver recorded as APPROVED by Brian Prascher, 2026-10-31, decisions 1 to 13, with modifications to 9 (archive size limit as an estimate), 11 (single-instance mechanism dropped; not a requirement) and 13 (no `player_id`; saving a what-if branch from the final position is refused). The recommendation text is kept.
- **docs/design/SDD-SE-desk-answers.md:** approver recorded as resolved.
- **docs/functional_decomp.md:** amendment note (change log) for F-8.1, F-8.2 and F-3.7. No function ID, name, allocation or trace changed; the document stays v1.0 (CR-9.7).

### Open at this release
- **TBD-36:** exit status for the TUI and plain mode on SIGTERM and SIGHUP, for the non-headless subcommands, and any extra setup flags. The user deferred it (public CLI surface, G3). It must be decided before the CLI front-end (step 5).
- **TBD-35** is an estimate that is not measured. **TBD-34** is an estimate of limits. **TBD-18** sample wording still awaits the user's review.
- Dependency versions are not looked up. Each crate needs a lookup before it enters architecture 3.4.
- No SDD has had a reviewer pass or desk review.
- Intel Mac verification remains not run (CR-7.6).

## Detailed design drafts (SDDs) and Amendments 5 and 6: 2026-10-30

Documentation-only release. No application code exists yet.

### Added
- **docs/design/**: nine IEEE 1016 Software Design Descriptions, DRAFT v0.1, approver pending, one per software block: `chess-rules`, `chess-domain`, `chess-store`, `chess-engine`, `chess-app`, `chess-server`, `chess-cli`, `ui`, `desktop-tauri`. Each traces its design entities to requirements, functions and decisions, and lists upstream findings.
- **docs/design/SDD-consistency-review.md**: cross-SDD review. 30 mismatches (15 Major, 15 Minor), consolidated edge, dependency and ownership tables, and a de-duplicated register of 52 upstream findings. It made 14 mechanical edits to seven SDDs.
- **docs/design/SDD-architect-triage.md**: system-architect triage of every mismatch and finding, 12 cross-cutting rulings, 10 draft ADRs (D-38 to D-47), 14 proposed architecture amendments, and 13 decisions recommended for the user. These are recommendations only. None is approved, and architecture.md is not yet amended.

### Changed: requirements and architecture (Amendments 5 and 6, CR-7 and CR-8)
- User decisions on the readiness findings: whole-integer Elo ratings (ELO-1), PGN rules checked against the standard, latest stable versions of all components (architecture §3.4), CERT informs best practice for Rust and TypeScript, best-effort verification on unavailable platforms, and no security requirement beyond best practice and avoiding known CVEs.
- ECO opening table is the Lichess `chess-openings` snapshot; games store the ECO code and opening name (DAT-3).
- Engagement profile, readiness check and test strategy updated to match.

### Open at this release
- The 13 decisions in the triage await the user, and 26 questions await the systems engineer. Several affect stored formats (journal kinds, nullable fields, `content_hash`) and must be settled before any store code.
- Dependency versions listed in the SDDs are not looked up, and library behaviour marked unverified has not been checked.
- No SDD has had a reviewer pass or desk review.

## Design baseline v1.0, Amendment 4: 2026-10-28

Documentation-only release. No application code exists yet.

### Added
- **docs/engineering/SWE-001-engagement-profile.md**: criticality, coding standard, design approvers, installed toolchain and assumptions.
- **docs/SRR-SFR-readiness.md**: the readiness check for detailed design. Run 1: NOT-READY (one blocker, no criticality or coding standard). Run 2, after the user's answers: **READY-WITH-CONDITIONS** for step 1 (`chess-rules`, `chess-domain`), with 12 findings open (7 Major, 5 Minor) and owners and closing steps for each. The use cases and functional decomposition baselined as v1.0 earlier the same day are the SFR inputs (entry below).

### Changed: user decisions (requirements Amendment 4, CR-6)
- The software has **ordinary criticality** (not safety-related, not regulated). **SEI CERT** is the coding standard, with the standard Rust and TypeScript checks and every warning treated as an error. No requirement text changed.
- Design changes inside one component are approved by the system-architect agent (desk review); anything wider by the user.
- The systems engineer's earlier interpretations are confirmed (PLY-4, RULE-2, CLI-4, IF-2, PLY-7, RULE-1, UI-7), and architecture Q-A18 is answered.
- No Intel Mac is available for testing. PLAT-2 is unchanged and its Intel verification can't be run (open, FIND-015).

### Open at this release
- As before, plus the open readiness findings (FIND-004 to FIND-008, FIND-010 to FIND-016), in particular how CERT applies to Rust and TypeScript (FIND-014) and the unverifiable Intel requirement (FIND-015).

## Design baseline v1.0: use cases and functional decomposition, 2026-10-28

Documentation-only release. No application code exists yet.

### Changed
- **docs/use_cases/** (README and UC-1 to UC-29) and **docs/functional_decomp.md** are baselined as **v1.0**, approved by the user. Content is unchanged from v0.3; only status, approver, version references and change logs changed. Further changes go through change control.

## Design baseline v1.0, Amendments 2 and 3: 2026-10-28

Documentation-only release. No application code exists yet. Under the user's delegation (no questions), the systems engineer and the architect closed every gap in the use-case set and the functional decomposition, then ran a consistency pass over all documents. The decisions are the systems engineer's and the architect's judgement and are open to the user's correction (requirements Decision Log, CR-4 and CR-5).

### Added
- **docs/use_cases/** (README and UC-1 to UC-29, v0.3): Cockburn use cases with a use-case diagram, five activity diagrams, requirement and function traces, and a coverage table (82 of 82 requirement and risk IDs). UC-29 covers the build and release enabling system.
- **docs/functional_decomp.md** (v0.3): 124 functions, 104 leaves, allocated to the architecture's named blocks (§2.2), with a requirement-to-function matrix.
- **docs/handoff_se_to_architect.md**: the systems engineer's change list for the architect (closed; the disposition is in architecture §10.4).

### Changed: requirements (Amendment 2, CR-4; Amendment 3, CR-5)
- **New requirements:** PLAT-6 (install, update, uninstall; `chess install-cli`), DAT-7 (failed writes, unreadable journals), UI-12 (confirmation of destructive actions), NFR-10 (local diagnostic log).
- **Rules settled:** names are unique case-sensitively and counted in grapheme clusters; takeback stops at the human's first turn; draw offers stop all clocks; "move now" is `movenow`, F2 and a GUI button; the resume list covers either side of a hot-seat game; computer Players cannot be renamed or archived; scripted runs are computer-vs-computer, stored and rated, with `--data-dir`; `chess serve` fails fast on a bad config and stops cleanly on Ctrl-C; the full-data archive gains `games.json` with the analysis results; duplicate PGN games raise a skip or keep-both prompt.
- **Data damage:** a failed pre-upgrade backup stops the upgrade; every store-changing action is all-or-nothing; an unreadable journal resumes from its longest intact run, or the game is voided as "voided: unreadable"; a restore replays every retained journal. **Amendment 3** adds the automatic backup (at start-up when the newest is older than 24 h, newest 3 kept; TBD-33) and states the limit of a restore (a game of a Player created after the backup keeps its journal but is not recovered).
- **Register:** TBD-31 to TBD-33 and TBC-10 added; TBD-21 closed (exit codes 0 to 4).

### Changed: architecture (amendment 2 and 3)
- Decisions D-31 to D-37, risks R-19 and R-20, a build-and-release context view (§2.1), named allocation blocks (§2.2), and the handoff disposition (§10.4). Amendment 3 is text-only: it records the systems engineer's acceptance of the architect's pushback.

### Open at this release
- As for Amendment 1, plus: macOS facts behind `install-cli` and ad-hoc signing (TBC-10, ASM-5), checked at packaging time.

## Design baseline v1.0, Amendment 1: 2026-10-27

Documentation-only release. No application code exists yet.

### Changed: user decisions
- **Reset with an unfinished game is allowed (PLY-7, D-30).** The unfinished game is *voided*: it has no result and no effect on either side's Elo, rated-game count or W/L/D, and it frees the Player's unfinished-game slot. It stays in the opponent's history marked "voided by reset", can be analysed, and is hidden from the reset Player's own views. A game live in another front-end stops at its next lease heartbeat (about 2 s, an estimate). The reset confirmation names the games it will void. Exported PGN uses `Result "*"`, `Termination "abandoned"` and the custom tag `EndStatus`. D-26 is revised, G-20 and OQ-8 are closed, and the data model, state machine, protocol, error table and journal gain a `Voided` state. The interpretation of how a voided game is shown is recorded for the user to correct (Q-A18).
- **Stockfish 19 is the pinned engine (D-9, IF-4, TBD-26):** tag `sf_19`, released 2026-09-05. The build prefers the official `stockfish-macos-universal` asset, accepted only if `lipo -info` shows both arm64 and x86_64, with a from-source fallback. The `UCI_Elo` floor is no longer hard-coded: the range is read from the engine at run time. Any later Stockfish release needs a decision-log entry and a calibration re-run.

### Changed: source checks closed against the primary texts
- **FIDE Laws of Chess (TBC-2):** the 2023 edition (in force from 2023-01-01) is current. Threefold repetition (Art. 9.2) and the fifty-move rule (Art. 9.3) are claims; fivefold repetition and the 75-move rule (Art. 9.6) are automatic. The app's automatic draw at threefold and fifty-move is stated as a deliberate deviation. Dead positions other than insufficient material are not detected (limitation against Art. 5.2.2). A re-check for a new edition is now a release-checklist item.
- **PGN standard (TBC-3):** revised 1994.03.12; section 4.1 specifies ISO 8859/1, so the UTF-8 export is a stated deviation. Export and import formats are named as the standard names them. The Seven Tag Roster text and the `Termination` value `abandoned` are still to be checked (new TBC-6).
- **WCAG 2.2 (TBC-4):** W3C Recommendation of 2024-12-12. SC 1.4.3 and 1.4.11 values (4.5:1 and 3:1) and the ratio formula are confirmed. UI-7 keeps 4.5:1 for all text, which is stricter than the standard.
- **Nielsen (TBC-5):** the 0.1 s limit is from "Response Times: The 3 Important Limits" (Chapter 5 of *Usability Engineering*, 1993), which cites Miller (1968) and Card et al. (1991). NFR-8's citation is corrected.

### Open at this release
- Could not be checked, because downloading and running the binary was blocked: the macOS Stockfish asset's architectures and the `UCI_Elo` range (TBC-7, TBC-8, ASM-3), and the GPL version (TBC-9). All close at the first engine build-script run.
- Mermaid diagrams are hand-checked only (no Node.js on the build machine).

## Design baseline v1.0: 2026-10-26

Documentation-only release. No application code exists yet. **Requirements and architecture are baselined.** Every requirement is AGREED at priority Must; every architecture decision is AGREED except D-21 (deferred).

### Changed: requirements (docs/requirements.md)
- **Reviewed to ISO/IEC/IEEE 29148 and INCOSE rules.** Fixes to agreed requirements were made as amendments with the old wording kept. No IDs were renumbered or deleted.
- **Added:** PLAT-4 (`chess serve`), PLAT-5 (one version for CLI and desktop), PLY-6 (names), PLY-7 (reset), ENG-4 (engine failure), ENG-5 (cancel), DAT-4 to DAT-6 (one front-end per live game, store integrity, backup before upgrade), GAME-4 (unfinished games), UI-6 to UI-11 (screen-reader announcements, contrast, focus, offline help, themes, English only), ANA-4, CLI-5, NFR-7 to NFR-9, RULE-6 to RULE-8 (PGN export, PGN import, FEN start positions, split from RULE-5), and IF-1 to IF-5 (PGN, FEN, bundled Stockfish, export archive).
- **User decisions (Q41 to Q79) applied:**
  - **Ratings:** every Player, human or computer, has a Strict and a Training Elo, starting at the category baseline. Ratings change by the Elo formula, with K = 40 for the first 30 rated games, counted per scale. A computer's category label follows its Strict rating. No recalibration after release.
  - **Ending games:** a crash or closed tab suspends a game with no effect. Humans can only resign, which is a loss. Abort exists only for a computer-vs-computer watcher and has no effect on stats.
  - **Draws:** humans can offer draws in human-human and human-computer games. The computer never offers one.
  - **Unfinished games:** one per mode per human Player. Computers are limited only in computer-vs-computer games and are never blocked in human-vs-computer games.
  - **Players:** UUID identity; unique, case-sensitive names of up to 128 characters; a reset keeps Elo and hides history from the reset Player only.
  - **Platform:** macOS Tahoe and later; Intel and Apple silicon; Safari, Chrome, Firefox and Edge from the last 3 years; Terminal and iTerm2. v1 is fully offline, with network play a possible future enhancement.
  - **Interface:** no sound and no confirm-move setting in v1; themes follow the system; WCAG 2.2 AA contrast; English only; the TUI minimum is 80x24 with a resize request.
  - **Data:** no completed move is ever lost, and clocks restore to the last recorded value. Imports merge, asking on collisions. The full-data export is one archive of PGN and JSON.
  - **Server:** the port is set by CLI option or config file.
- **Register:** a TBD/TBR/TBC register with owners and close-by steps, and a Decision Log.

### Changed: architecture (docs/architecture.md)
- **New sections:** concurrency model (D-13); error catalogue of 16 codes; protocol reliability (reconnect, idempotency, version check); internal interface contracts; data ownership; crash-safe move journal (D-23); one version everywhere (D-16); deployment and packaging (D-18); accessibility details; per-requirement traceability with orphan checks.
- **Decisions:** D-12 to D-29 recorded. D-12 (SQLite) and D-16 are one-way for data, and the user accepted the consequences. ASM-1 (one person per Mac account, so no access token on the local server) is confirmed.
- **Fixes to the design:** the engine now replies only after an accepted move; post-game analysis goes to the analysis service; every engine move is checked for legality; timeouts and tolerances are set from the M4 / 16 GB baseline.
- **Added risks:** R-9 to R-18, including Tahoe being the last macOS release to support Intel.

### Changed: other documents
- **docs/test-strategy.md** rewritten to match: two Elo scales, resign and interruption rules, per-Player unfinished-game limit, merge import, export archive, themes, no sound, no-lost-moves fault injection, the macOS release checklist, and isolated data stores for every test run.
- **README.md** rewritten to describe the baselined design.

## Design baseline v0.4: 2026-10-25

Documentation-only release. No application code exists yet. **All architecture decisions are now agreed.**

### Added
- **docs/trade-study-gui-board.md** (first pass, kept for the record). Four GUI board options scored against a requirements gate and ten weighted criteria, using research from the published source of chessground 10.5.0 and react-chessboard 5.12.1:
  - A: own React + SVG board with dnd-kit (91.0);
  - B: chessground as is (56.4, fails the gate);
  - C: chessground + our keyboard/accessibility layer (68.2);
  - D: react-chessboard + that layer (72.4).

  After it, the user ruled out building our own board for v1.
- **docs/trade-study-gui-board-refined.md**: refined study of C vs. D, with twelve criteria focused on how well each library hosts our keyboard/accessibility layer.
  - New design ideas: a transparent ARIA-grid overlay aligned over the visual board, instead of a hidden copy; and controlled selection for chessground.
  - D split into D1 (patched) and D2 (run-time workaround).
  - Scores: C 88.8, D1 87.4, D2 78.2, with sensitivity analysis showing C and D1 effectively tied.
  - Recommendation: C, decided by tie-breakers (mature pointer interaction; risk that sits in our own code; no library modification), gated by a 2-day spike.

### Changed
**docs/architecture.md**
- **D-4 AGREED:** `@lichess-org/chessground` for visuals and mouse/touch, plus our shared layer: a `BoardModel` reducer owning the one selection state, a transparent `AccessibleOverlay` ARIA grid (keyboard focus, screen-reader labels, visible focus on the real squares), a live region, a promotion picker, and a Reconciler that keeps chessground's selection in step. Fallback: react-chessboard + the same layer, patched (D1).
- §11.1 rewritten as the decided board design, with the spike's exit criteria; §6.2 GUI section and diagram updated; repository layout updated for `ui/src/board/`.
- New risk R-8 (selection drift between chessground and our reducer) with mitigations.
- §13 next steps reordered: core crates, then the CLI, then the GUI starting with the board spike.
- Header status: all decisions D-1–D-11 AGREED. Decision-log entries added.

**docs/test-strategy.md**
- New focus area **GUI board**: selection-sync sequences across mouse, drag, touch, keyboard, and typed input; overlay alignment; axe on the `aria-hidden` board; rejected pointer moves revert. Header updated.

**docs/requirements.md**
- Header notes that all architecture decisions are agreed, including the board that delivers GUI-2 and UI-4. No requirement changed.

**README.md**
- Status, GUI board technology row, and documentation index (both trade studies) updated.

## Design baseline v0.3: 2026-10-25

Documentation-only release. No application code exists yet.

### Changed: architecture decisions recorded
**docs/architecture.md**
- Section 11 renamed "Decisions". D-1–D-3 and D-5–D-11 are AGREED:
  - D-1: the desktop app links the core in-process and talks to it over Tauri IPC.
  - D-2: each entry point embeds the core; they coordinate through the SQLite file.
  - D-3: chess rules wrap `shakmaty` + `pgn-reader`.
  - D-5: React + TypeScript + Vite for the GUI.
  - D-6: full-screen ratatui TUI (agreed in v0.2).
  - D-7: Rust → TypeScript types with `ts-rs`.
  - D-8: the web server is started by the user with `chess serve`.
  - D-9: Stockfish pinned, downloaded and checksummed at build time, bundled with the app.
  - D-10: project license GPL-3.0-or-later.
  - D-11: legal-move lookups for what-if branches go through the core.
- **D-4 (GUI board) remains open.** New §11.1 compares three options in detail: our own React + SVG board (recommended), chessground used directly, and chessground with our own keyboard/accessibility layer.
- New §11.2 decision log.
- New §8.1 **Offline operation**: every run-time dependency and how it is met locally, enforcement through Content-Security-Policy and a CI bundle scan, offline E2E tests, and the build-vs-run distinction.
- §6.1 records that the TUI is keyboard only: moves typed, no board cursor, mouse capture never enabled.
- Header rewritten with current status and a change summary.

### Changed: offline operation is an explicit v1 requirement
**docs/requirements.md**
- **PLAT-3** strengthened: the desktop app, web page, and CLI are fully usable with no Internet connection, including first launch. Nothing is fetched at run time (no CDN scripts, web fonts, update checks, license checks, or telemetry). Building from source may download dependencies; running never does. New verification: offline E2E for each entry point with non-loopback networking blocked, a network-capture check, a CI scan of the GUI bundle for remote resources, a Content-Security-Policy in both the local server and the desktop app, and a check that the bundled Stockfish runs with no network.
- **CLI-1/3/4**: TUI details (Q38), typed-only moves (Q39), and no mouse (Q40) marked AGREED.
- Header "Current state" updated to 2026-10-25 with a change summary. Decision Log entries added.

**docs/test-strategy.md**
- Title no longer says "technology-neutral"; it points to architecture.md §9 for tools.
- Header status updated to 2026-10-25 with a change summary.
- Non-functional checks add offline E2E for desktop, web, and CLI, plus the GUI bundle scan (PLAT-3).

**README.md**
- Status, offline feature description, technology decisions table, and documentation index updated.

## Design baseline v0.2: 2026-10-24

Documentation-only release. No application code exists yet.

### Added
- **README.md**: project overview, planned features, technology decisions, and a documentation index.
- **docs/architecture.md** (new, 773 lines, DRAFT): architectural principles, system context and deployment, code organisation, the shared `chess-app` core, the front-end/core protocol, the three front-ends, persistence, cross-cutting concerns, a testing architecture mapped onto the test strategy, component-level requirements traceability, open decisions, risks, and next steps.
  - Settled inputs: Rust backend, TypeScript GUI, Tauri desktop shell, one shared core for CLI/web/desktop.
  - Key principles: the Rust core owns every rule and mode-policy decision; pure logic is separated from I/O (fake engine, fake clock, in-memory store for tests); Stockfish is never exposed to a front-end and all engine requests pass one policy gateway; every state change is durable in SQLite (WAL) before it is acknowledged.
- **RELEASE_NOTES.md**: this file.

### Changed: CLI is now a full-screen terminal UI
The CLI was previously specified as a scrolling ASCII board. It is now a full-screen, ratatui-style TUI (Decision Log, 2026-10-24; Q38–Q40 resolved).

**docs/requirements.md**
- **CLI-1** rewritten as "Full-screen terminal UI". The board, players/status, clocks, SAN move list, and input line are shown in panels that update in place. New agreed details:
  - Screens: registration, new-game setup, play, computer–computer watch, post-game analysis and what-if, statistics, Computer Players, and settings, all keyboard-navigated.
  - Minimum terminal size 80×24, with an "enlarge the terminal" message below that and immediate reflow on resize.
  - Terminal always restored (cursor, echo, main screen) on quit, Ctrl-C, panic, or crash; Ctrl-Z suspends and `fg` redraws.
  - No mouse support in v1.
  - Plain mode (`--plain`): line-oriented transcript, chosen automatically when stdin/stdout is not a terminal; serves screen readers and piping. Scripted runs never start the TUI.
- **CLI-2**: coordinate labels apply to the board panel and plain mode.
- **CLI-3**: moves are typed only (no keyboard board cursor, Q39), so arrow keys stay free for rewind; invalid input shows an error in the status area and leaves the text editable.
- **CLI-4**: added key bindings that can never begin a move (←/→ back/forward, End live, PgUp/PgDn scroll moves, F1 help, Tab switch panel, Esc cancel). Letters, digits, `-`, and `=` always go to the input line. Commands disallowed by the play mode are shown as unavailable with an explanation. Added watch-screen keys for computer–computer games: Space pause/resume, `s` step, `+`/`-` delay, `a` abort (with confirmation).
- **UI-2**: statistics are a TUI screen with tables and an Elo-over-time chart; plain mode prints a text table and ASCII sparkline.
- **UI-4**: screen-reader support in the CLI is provided through plain mode, since full-screen TUIs are not reliably readable by screen readers.
- Header status, Open Questions, and Resolved (now Q1–Q40) updated. The architecture inputs are recorded as resolved. Two Decision Log entries were added.

**docs/test-strategy.md**
- Unit level adds board renderer and TUI screen snapshots at fixed terminal sizes.
- End-to-end level adds PTY-driven TUI sessions (screen parsed by a terminal emulator) and plain-mode transcripts.
- Notation and input: TUI key bindings must never swallow move characters.
- New focus area, **Terminal UI**: layout at minimum size and on resize; terminal restored after quit, Ctrl-C, and panic; plain mode selected when not a TTY; screen-reader use via plain mode.

### Status at this release
- All requirements (sections 1–11) and the out-of-scope list are AGREED; no requirements questions are open.
- The architecture is a DRAFT for iteration. Nothing is implemented.

## Initial commit: 2026-10-24

- Repository created and published to GitHub.
- Added `.gitignore`, `docs/requirements.md`, and `docs/test-strategy.md`.
