# B19 plan change (CR-57, chess-a0r.3.165): DRAFT v2 for Brian, 2026-12-04

**Status on 2026-12-04.** Brian answered “2. Approved” for B19 items 1–6, as recorded on `chess-a0r.3.165`. B18 is still the formal baseline. The B19 tracker edits are in the local Dolt working set with auto-commit disabled. The new work stays deferred pending the formal baseline.

The proposal was prepared against baseline B18. Estimates are untested. “PM guess” means no measured basis.
Approving this passes no gate, accepts no risk and allows no merge. IDs without a prefix are under chess-a0r.

## 1. Record decisions you have already made

| Item | Change to the plan record |
|---|---|
| .3.13 | Pass criteria add CT-APP-37 (export/import round trip of mate = 0) |
| .3.95.2, .3.95.3, .3.12.6 | Criteria as amended by gate chess-4wb C1-C8 and the forced-mate loss answer |
| .3.108.12 | Two test-only seams admitted |
| .3.132, .3.161 | G2 passed for moving the log aside on "start fresh" and for the meaning of mate = 0 |
| .3.137 (CR-56) | G2 passed for items 1, 3-6; item 2 to be redone using your database answers |
| .3.163 | G2 passed for engine start design items 1-7; the slow cases are accepted for building only |
| .3.108, .3.14 | Reply rules passed (formats later); timeout answers 1-5: no new save attempt once closing; takeback, game end and last screen closing stop retries; screen sends stop at 25 s; NFR-8 unchanged; measure, design D and E, decide C later, not F |
| .3.154 | Database directions and review answers 1-5 recorded as direction; requirement text not yet approved |

## 2. Re-estimate and split the CR-56 build

.3.137.2 from 180 to about 610 minutes (architect's opinion: store about 415, App about 195). Split proposed: store steps start once the current store work (.3.143, .3.132) is reviewed; App steps wait for chess-app to compile (.3.12.11). App call sites that the store change affects must change in the same merge. Item 2 is not built.

## 3. New tasks (deferred until you approve)

| Bead | Task | Owner | Minutes | Waits on | Basis |
|---|---|---|---|---|---|
| .3.165.1 | Redo CR-56 item 2 (save the good part of a bad history before play) | architect | 120 | - | PM guess |
| .3.165.3 | Database requirements: check draft v0.3, put stage 1 and 5 questions to you | systems engineer | 60 | - | PM guess |
| .3.165.2 | Database stage 1 design: a move never waits for the database | architect | 180 | .3.165.3 | PM guess |
| .3.165.7 | Database later stages: startup check, full disk, untracked play (analysis) | architect | 240 | - | PM guess |
| .3.165.6 | Stalled game: read-only reset check, show and log a stuck game | architect | 120 | - | PM guess |
| .3.165.4 | Engine start for analysis: build | software engineer | 4000 | .3.12.11 | design note: 7-11 days |
| .3.165.5 | Engine start: independent review and measurements | software engineer | 480 | .3.165.4, .3.169 | PM guess |

Option for .3.165.4: start the chess-engine part (2-3 days) now and keep only the chess-app part waiting on .3.12.11. The one-try start change must not merge before the analysis worker has its retry rule.

## 4. Estimates for findings filed since B18

| Beads | Work | Minutes | Basis |
|---|---|---|---|
| .3.143, .3.132 | Restore keeps the log; start fresh moves it (build running) | 105 | architect |
| .3.108.13-.15, .3.118 | Timeout corrections and check (partly done) | 150 | PM guess |
| .3.137.7, .3.145, .3.155-.159 | Confirm by failing test | 240 | PM guess |
| .3.147, .3.116, .3.140 | Lint, header history, journal collection sentence | 65 | PM guess |
| .3.166-.168 | Store and reset-check findings | 135 | PM guess |

Added effort: about 430 (section 2) + 5200 (section 3) + 695 (section 4), about 6300 minutes. Critical path not analyzed.

## 5. Dependency and criteria changes

Already applied in the tracker on 2026-12-03/04 from recorded rulings and reviews (see issue comments).

Proposed: (a) .3.141 no longer blocks the controlled timeout edits .3.108.7/.8; it stays open and keeps blocking gate G-4. (b) Pass criteria of .3.108.7/.8 change from "equals the G2-approved contract/design" to "passed behaviour as passed; reviewed but unpassed items marked to be decided".

## Approvals asked

1. Record sections 1 and 4 as part of baseline B19. Recommended: yes.
2. New tasks in section 3 other than the engine build. Recommended: yes.
3. Engine build tasks (.3.165.4, .5), with the early engine-part start. Recommended: yes.
4. CR-56 re-estimate and split. Recommended: yes.
5. Remove the .3.141 block on .3.108.7/.8. Recommended: yes.
6. New pass criteria for .3.108.7/.8. Recommended: yes.

## Tracker preparation on 2026-12-04

- CR-56 Store and App steps are `.3.137.2.1` and `.3.137.2.2`. The 610 minutes on `.3.137.2` include their 415 and 195 minutes. The Store task waits for `.3.143` and `.3.132`; the App task waits for `.3.12.11`. The original combined verification remains on `.3.137.2`.
- `.3.165.4.1` is the early chess-engine task. The 4,000 minutes on `.3.165.4` include it. The App work still waits for `.3.12.11` and the combined review still waits for `.3.169`.
- `.3.108.7` and `.3.108.8` have the revised acceptance criteria. `.3.141` still blocks G-4.
- Beads rejected rollup dependencies on direct descendants because those children would inherit the block. The three split tasks are siblings of their rollups in the tracker and retain the IDs assigned when they were created.
- Estimates for groups in section 4 are recorded at group level. The available draft gives no per-task breakdown or critical-path estimate.
- After v2 was drafted, Brian approved the database stage 1 requirement wording and direction, as recorded on `.3.154`. The independent review found registration corrections that remain open under `.3.154.1`.
