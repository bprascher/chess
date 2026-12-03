# Decision package, 2026-12-02: CR-54, CR-53 and related items

**For:** Brian Prascher. **From:** program manager. **Status:** DRAFT for your decision. Reviewer corrections P01 to P14 applied (`.pm/CR-54-independent-review.md`, pass 2).

## How to answer

One reply is enough. These lines need your own words and are **not** covered by "accept all". "Accept all" passes no gate.

```text
Accept all recommendations except: ____
Item 1 (premise) is true: yes / no
I pass G2 at chess-ama for items 5, 6 and 7 as recommended: yes / no
I pass G2 for the CR-53 contract, items 12 to 15, as recommended: yes / no
I pass G2 for the CR-48 architecture wording, item 9: yes / no
I replace my earlier choice that an interrupted "start fresh" stays unopenable until resumed: yes / no
```

If no to the last line, CR-54 and the new DAT-8 need rework.

## Where things stand

- Phase 3 cannot close today.
- The build is red for three reasons: `chess-app` does not compile, two `chess-domain` tests fail, four `chess-store` recovery tests fail.
- Critical finding `chess-a0r.3.96` (code written before your approval) stays open until you accept the corrective evidence.
- **My process position:** while that finding is open, my formal verdict on any gate is "not ready". Items 5 to 7 are part of the only path that closes it. The recommendations below are about content; passing a gate anyway is your call.
- If you answer by about 14:00, the corrective evidence could reach you about 21:00 at the earliest (estimate: 7 hours of work, slow tests).

## Group 1. CR-54: unblocks the code that closes the Critical finding

Detail: `.pm/CR-54-scope-simplification-2026-12-02.md`. It goes beyond what you chose as "option A" (its section 2): the draw code must change, more files are moved, restore is refused after an interruption, DAT-8 is stronger, and some earlier draft obligations are dropped.

| # | Decision | Options and consequence | Recommendation |
|---|---|---|---|
| **1** | Is this true: no build that can write user data has been given out, and no existing game store or journal must stay readable? Include other Macs, copied build folders, custom data folders, and your own use of a build for real games. | **Yes:** the smaller scope stands. It expires at the first distributed build that can write data. **No:** do not approve CR-54; any existing store would get no special recovery. Checked on this Mac only. | Answer from your own knowledge. I cannot recommend a fact. |
| **2** | Approve CR-54 and a local baseline B16. Includes the new DAT-8 wording, which replaces your earlier choice that an interrupted "start fresh" must stay unopenable until resumed; small function-map and use-case additions; closing the replaced tasks and gates. It also replaces CR-46 Option A (reading older journals), your older-version launch rule and forward-only limit for the marker, your GATE-115 Option B answers, and the remaining scope of CR-49 to CR-52 (full list: CR-54 section 4). | **Approve:** document edits start. **Return:** say what to change; code stays blocked. **Reject:** the earlier marker and legacy-journal path stays in force; its designs are unapproved or returned for rework (estimate 22 to 25 hours before further rework). | Approve. |
| **3** | A saved game has an intact record that replay rejects. What happens on resume? | **A:** resume the moves before it and keep the original file. About 2 to 4 hours of later app work. Later acknowledged moves are not resumed. You also accept that DAT-7 governs this case although RULE-5 and NFR-2 promise acknowledged moves; if nothing before the record is readable, the game is offered for voiding. **B:** refuse to resume or void, keep the file. The game stays stuck and holds its slot. RULE-5 and NFR-2 are not met for that game; say whether that is a stated exception. **Defer:** nothing is built, and **no requirement keeps that file** meanwhile; must be ruled before app part A is accepted. | A (architect: low confidence). |
| **4** | Replace the earlier corrective path for the Critical finding ("continue CR-46") with: CR-54, your G2, corrected code, independent review, evidence, your acceptance. | **Yes:** the finding can close on the smaller work. **No:** the old path stays and CR-54 cannot close it. | Yes. |
| **5** | (G2) What does the app answer if someone replies to a draw offer in a computer-vs-computer game, where offers cannot exist? | **A:** keep the current code's idea but check game state first; two different reasons for one impossible action. **B:** always "not allowed in this state"; fits your earlier ruling D-100; one small code and test change. **C:** keep the code, change the tests; contradicts D-100. **D:** revert and redo behind this gate; about 2 hours more, cleaner history. Under every option except D the replay change already in the code is kept: a saved computer-vs-computer draw offer is rejected on replay with the existing `WrongState` error, with no handling for older journals. That game cannot be resumed until item 3 is built. Your G2 line approves this too. Under D it is re-applied. | **B.** |
| **6** | (G2) New order for "start fresh" after a lost store: move the identity file first, more folder syncs, and move every database-named file, including copies left by an earlier restore and any hand-made file whose name starts `chess.db`. Should those restore copies also count as a sign of a lost store? | **Yes:** an empty database beside only such copies is reported as lost, not opened as new. Permanent once released. **No:** copies are still moved, but that case opens as new. **Reject the design:** as read in the code (not run), 'start fresh' cannot finish for a store that was restored and later loses its database file, and the new DAT-8 identity clause is not met. | Approve the order; **yes** to the copies. Not tested yet. |
| **7** | (G2) If "start fresh" is interrupted, restore is refused until "start fresh" is run again. | **Accept:** after the retry, you can import from a backup or export in any `missing-<date>` folder (recovery screens are not built yet). Moves recorded only in the moved journals are replayed by no command; their files are kept. **Reject:** more recovery code and a new design round. | Accept. |

**Items 1, 2 and 4 authorize:** recording B16 locally; the document tasks (subject to the G2 limit below); closing the replaced tasks and gates `chess-45r` and `chess-kn0` as superseded (not passed); rewriting the two GATE-115 gate texts; the dependency changes.
**Your G2 line on 5 to 7 also authorizes:** the test and code changes in `chess-domain` and `chess-store`.
**Neither authorizes:** commit, push or merge; closing any other finding; corrective acceptance; accepting any risk. Without the G2 line, only the requirement, trace and Decision Log edits are applied (`.114.1`). The architecture, SDD and GATE-115 edits and all code wait for G2.
The G2 line counts only if item 1 is yes and items 2 and 4 are approved. The superseded tasks are closed and both gate texts rewritten before G2 is recorded.

## Group 2. Schedule

| # | Decision | Options and consequence | Recommendation |
|---|---|---|---|
| **8** | The background-analysis worker gate (`chess-4wb`). You ruled it waits until the Critical finding closes. | **Keep:** the app chain starts after your corrective acceptance. **Override and decide the worker design now** (approve with conditions, per the CR-44 package): the worker can start today, saving about 4 to 5.5 hours of the longest chain (estimate). It touches none of the CR-54 files but competes for the same build tool. The override replaces your earlier ruling. Override requires your own words: 'I pass `chess-4wb` with conditions'. Conditions: `.3.12.6` stays blocked until worker review and the CR-43 Store implementation and review; the code must match the approved SDD. | Keep (my formal position). Override if schedule matters more than the rule. |

Override authorizes the worker build and its review only.

## Group 3. Smaller CR-54 items

| # | Decision | Options and consequence | Recommendation |
|---|---|---|---|
| **9** | (G2) Add the architecture wording change for CR-48 (a missing thinking time is read back as zero) to B16. You approved the direction earlier. | **Include:** architecture and app design agree; adds a stored-zero test sample. The app design edit itself is already approved and not yet done. **Leave out:** the two documents disagree. Reading old files this way becomes permanent at first release. | Include. |
| **10** | Old risk records for the withdrawn marker design. | **Recommended set:** power-loss (`.22.11`) and disk-type (`.22.12`) records are rewritten for the new move order and stay **open, not accepted**; root-lock (`.22.13`) and old-state (`.22.14`) records close as not applicable (only if item 1 is yes); a new open record covers two recovery commands running at once. **Keep all open:** safe, but stale. Your earlier acceptance does not carry over. | Recommended set. |
| **11** | Temporarily silence the unused-code errors so `chess-app` tests can run. | **No:** stays red until the app core is wired (16 hours or more). **Yes:** small separate change with a written reason and an architect desk review; closes no finding and fixes only one of the three causes. | No. |

Separately: may I close process finding `i82.6` on its recorded evidence? yes / no

## Group 4. CR-53: saving the "analysis used" mark can wait forever

Review verdict: ready with conditions for items 12 and 13; not ready for a deadline as first written, for merge, or to close `chess-19w.7`. Its conditions on the owning-task wording (in item 16) and three corrections (CR53R-10 to 12) are not yet met. Items 14 and 15 were reworked by the systems engineer afterwards and **not re-checked**. These can wait without slowing Group 1.

| # | Decision | Options and consequence | Recommendation |
|---|---|---|---|
| **12** | (G2) What error appears when the app cannot tell whether the mark was saved? | **B:** a new code, `AnalysisGrantUnconfirmed`; hard to mistake. Changing it after release is a public contract change. **A:** reuse "store unavailable" with an extra field; screens may treat it as a disk fault. | **B.** |
| **13** | (G2) If the database is busy, should the app silently retry once? | **No:** the user is told and retries by hand; this is a recorded exception to the architecture, and relies on reading the earlier "retry is idempotent" note as allowing, not requiring, a retry. **Yes:** also needs a longer screen timeout or shorter database wait. | **No.** |
| **14** | (G2) Must an analysis request wait for the engine's answer? | **No:** reply once the mark is saved; results follow. May need changes to architecture section 5.1 and the app design; the architect and protocol owner have not confirmed. **Yes:** waiting leaves under about 8 s (3 s with engine start), about 6 s (1 s) if the search runs to its kill point; under 5 s a busy database shows as 'unconfirmed'. | **No.** |
| **15** | (G2) How long to wait for the save? | **7 seconds for now**, labelled an estimate and re-checked at first measurement (needs "no" on 14). Basis is arithmetic (2 s queue plus 5 s database wait), not measurement. If both waits run in full the result is 'unconfirmed'; under 3 s remain for other work and the screen. You may name another value above 5 s and below 10 s. **Measure first** (the architect's preference): needs the mechanism built on a branch first; nothing merges until a second decision. The reviewer noted a full measurement cannot finish before this gate because the screen layer does not exist. The earlier 8 seconds is not offered. | 7 seconds. Systems engineer and I prefer it; the architect's design recommended measuring first. Confidence low to medium. |
| **16** | Add to B16: the follow-up tasks, and one line in app part B acceptance: "a live or what-if request stopped or made stale while the mark is being saved starts no search." | Tasks (my estimates, about 6.5 hours): correct the requirement draft and design (50 min), re-check (30), controlled document edits (105), their review (30), code (120), code review (60). **Yes:** work can proceed after the re-check; needs the B16 baseline of item 2; authorizes no merge. **No:** answers 12 to 15 are recorded but nothing is built. | Yes. |

**You are told, and approving does not accept it:** while a save is stuck, moves and other actions in that game can also be stuck, and closing the app may wait too. The study of which requirements this breaks is **incomplete** (`chess-a0r.3.118`; at least the 2-second stop of a reset game is exposed). If it shows a breach, it comes back to you. An unconfirmed save can leave the game marked as having used analysis although none ran. Approving item 13 also reads DAT-7's all-or-nothing list as not covering analysis. Repeated attempts during a stall could make moves fail with a full queue.
**12 to 16 authorize:** the contract, the tasks in item 16 and the code under the existing CR-47 fix. **They do not:** close `chess-19w.7` (needs tests and independent review), accept the stall, or approve release.

## One-way items

Nothing here is irreversible today, because nothing has been released. These become hard or impossible to change **at the first released build**: item 1 (the premise expires), item 5 (loosening or removing the replay rejection becomes a compatibility decision), item 6 (what counts as a lost store), item 9 (how stored zero is read), item 12 (public error code).

## What has not been independently re-checked

- CR-54 delta v0.2, redline v0.3, CR draft iteration 2 and the task records were re-checked by reading (review pass 2); nothing was run.
- The systems engineer's CR-53 positions, including items 14 and 15 and the corrected requirement text (the same engineer wrote the draft). Three minor review corrections (CR53R-10 to 12) are not yet made.
- The new release notes, decision log rows and README text: checked by me only.
- The edits applying P01 to P14 to this package (the reviewer asked for no further round if applied as worded).

Nothing about the proposed design or code changes has been built or run.

## Not asked today

Licence question (`.3.30`), later backup policy (`.3.35`), the accepted power-loss release risk (`.3.71`), pushing or merging the checkpoint branch (it holds unaccepted code), and gate G-4.

## References

`.pm/CR-54-scope-simplification-2026-12-02.md`, `-requirement-redline.md`, `-design-delta.md`, `-independent-review.md`; `.pm/CR-53-timeout-architecture.md`, `-independent-review.md`, `-se-positions.md`; `.pm/PHASE3-closeout-plan-2026-12-02.md`. Beads: `chess-a0r.3.114`, gates `chess-cn6`, `chess-ama`, `chess-26s`, `chess-4wb`; `chess-a0r.3.108`, `chess-19w.7`.

Map to CR-54 review items: 1=A2, 2=A1, 3=A3, 4=A5, 5=A4a, 6=A4b, 7=A4c, 8=A8, 9=A7, 10=A6, 11=A9.
