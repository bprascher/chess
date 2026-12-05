# CR-58 registered requirements and Store recovery record review

**Version** 1.0 · **Date** 2026-12-04 · **Owner** Systems engineer · **Stance** Independent reviewer

## Recommendation

Correct the registration and verification findings before using the CR-58 text as the stage 1 design input. Brian’s recorded G2/G3 decision stands. Resolve the draft findings before taking the later requirements or the held CR-56 item 2 back for review. The “start fresh” Decision Log and history rows carry Brian’s ruling, with the scope clarifications below.

## Authority and scope

The approval in `chess-a0r.3.154` reads “Item 0 is correct. I pass G2 and G3 for database stage 1, items 1 to 6.” The recorder identifies the presentation as [review §8](../../.pm/REVIEW-2026-12-04-DB-requirements.md#8-short-re-check-of-v03-2026-12-04). Brian’s later “1. Keep” retains the registered edits and explicitly leaves an independent check to do. The source for the registered requirements is v0.3 and that presentation. The v0.4 draft incorporates the separately recorded UQ-1 to UQ-5 direction for later stages.

Reviewed the working-tree diffs of [requirements](../requirements.md) and [release notes](../../RELEASE_NOTES.md), the v0.3-to-v0.4 draft delta, and `bd show chess-a0r.3.154 chess-a0r.3.132`. The recorder’s comments establish the material presented. The original conversation was outside this review. This review ran no product verification and grants no approval.

## CR-58 coverage

| Item in the recorded presentation | Registered text | Review result |
|---|---|---|
| 0. Ordinary move, ending display, staged work, automatic saving | Decision Log entry | All four confirmed directions recorded. |
| 1. Ordinary moves | DAT-9, DAT-10 | Behavior and CR-53 exception carried. Pass conditions need clarification. |
| 2. Short lock wait and retries | DAT-24, DAT-55, TBR-7 | Scope and exclusions carried. Both timing values remain estimates. |
| 3. Waiting state, restrictions, slot and end order | DAT-17, DAT-25 to DAT-27, DAT-50, DAT-51, GAME-4, PLY-7 | Intended behavior carried. The stopped state and end-order coverage need clarification. |
| 4. Automatic saving through a long busy spell | DAT-14, DAT-32 | Retry cap and queue limits covered. The permanent-error exception needs to be made explicit in DAT-14. |
| 5. Saving delayed or stopped | DAT-52 | Both notices carried, with the game named. |
| 6. Leave, quit and scripted exit | DAT-53, DAT-54, CLI-5, PLAT-4, TBR-6 | Exit 3 scoped to unsaved scripted runs. Existing signal classes carried. C3-02 message corrected. C3-03 uses one provisional time budget. |

All 15 new requirement IDs and the four existing requirements named in the Decision Log are present. All 15 have a proposed case. The independent review found the following gaps in what those cases would establish.

| ID | Severity and characteristic | Evidence and impact | Recommended action |
|---|---|---|---|
| CR58-R01 | Major · consistency | `docs/requirements.md:789,822–825,848–862,884–889`. DAT-14 requires retries whenever logged data is unsaved. The disclosed C3-01 limit and DAT-52 explicitly allow saving to stop on an error outside busy or unavailable. DAT-25 requires the “waiting to save” state whenever unsaved, while the term defines it as currently retrying. A stopped ending can satisfy neither reading consistently and still blocks every later ending. | Carry the recorded exception into DAT-14 and distinguish an unsaved ending’s state, the retry activity and the stopped notice. Keep DAT-50’s ordering. Link C3-01’s requirement for the design to show the blocking game from the controlled register or its design handoff. |
| CR58-R02 | Major · verification coverage | `docs/requirements.md:797,802,820,825,836` vs v0.3 §10 PV-DB-01 to -03, -10, -11, -20 and -29. The registration replaces “within NFR-8 plus margin” with “within the margin of TBR-7”, leaving the baseline unclear. PV-DB-03 replaces full backlog with non-busy apply error. PV-DB-07 verifies eventual save beyond the caps, but lacks the session-liveness observation of PV-DB-03. PV-DB-11 loses explicit no client timeout and the 100 ms feedback criterion. Reusing PV-DB-10/-11 for stage 4 in the draft adds different criteria under the same IDs. PV-DB-29’s anti-mutation steps do not exercise ending order. | Reconcile the case variants and document each criterion deliberately adapted to stage 1. Specify the move-acknowledgement reference and scope under TBR-7. Retain the full-backlog session-liveness check. Identify which case tests ending order and add coverage for a blocked earlier ending and the applicable D-72 tie rule, with the other-process exception tested separately. |
| CR58-R03 | Major · verification consistency | `docs/requirements.md:867,876,882,1213–1214`. The new rule gives exit 3 for a non-terminal scripted plain run with logged data unsaved. The old CLI-5 verification still expects exit 0 at end of input with an unfinished game, without a saved-data precondition. PV-DB-31 does not state whether it checks the scripted PGN suppression, and “the ending … is saved at a later run” is unconditional despite other table cases having no ending or no process exit. | Qualify the earlier exit-0 case with no unsaved logged data. Exercise scripted `quit`, EOF, PGN suppression and the pre-existing signal classes independently. Apply later-save assertions only to eligible logged records, with available database and the necessary recovery trigger stated. |
| CR58-R04 | Minor · attributes and trace | `docs/requirements.md:791,1484–1485`; draft v0.3 §4 and v0.4 §4. The draft proposed Must as TBR. Registration makes Must an assigned classification with the missing separate approval disclosed. The wording blurs an assigned register attribute and its approval status. Architecture allocation has a named owner but no close-by milestone. Source trace uses general labels even where the draft has exact `SRC-DB-` and review finding IDs. | Preserve the priority as proposed pending confirmation, or record the authority for treating Must as an administrative classification. Give allocation a close-by stage and retain explicit source links for the derived clauses, including the exact approval item. |
| CR58-R05 | Minor · status wording | `RELEASE_NOTES.md:16–18,25`, `docs/requirements.md:128,1718`. The release summary describes a game being reset, while PLY-7 concerns reset of its Player. The historical review status will need a dated pointer to these findings when maintained. | Describe refusal of resetting the affected Player. Add a dated review reference with no change to verification status. |

## Database draft v0.4

The trace table in draft §8 covers UQ-1 through UQ-5. DAT-41 and -58 carry catch-up for previously tracked games and the permanent exclusion of games started untracked. DAT-57 carries the no-reopen rule. DAT-59 adds the startup option and database-error message. DAT-60 carries the recorded confirmation points, with the following defects and decisions still open.

| ID | Severity and characteristic | Evidence and impact | Recommended action |
|---|---|---|---|
| DB04-R01 | Major · preservation and consistency | Draft `:138–142,255–259,400`. Read literally, DAT-36's “or neither” branch permits declaring a game lost when an unavailable database is unreadable. DAT-37 forbids that, and proposed CR-56 item 2 point 6 requires a working database. PV-DB-24 also says “first and last” are lost even though the last case, where the database holds moves, is then expected to remain unchanged. Removal would create a data-loss risk. | Make proven database availability and an applicable game-specific failure prerequisites for either loss branch. Use separately named tests for unrecoverable history, readable database moves, confirmed unavailable database and unknown player. Resolve the readable-moves criterion with DP-5 before this stage’s decision. |
| DB04-R02 | Major · confirmation and precedence | Draft `:173–178,255,304,311,323–325,408`. DAT-59 references confirmation for lack of write permission, which DAT-60 leaves undefined. DBQ-6/-7 says one retry for full or read-only mode, while DAT-60 says immediately and DAT-44 has no confirmation reference. Held item 2 point 2 omits the confirmation and launch conditions. The proposed general first-launch exception appears in DAT-59 but not DAT-44. | Keep DP-4 and DP-2 as open decisions. Align the draft and tests with confirmed onset for each cause, preserve the recorded full-disk first-launch retry-or-quit case and make any wider exception explicitly proposed. Require explicit user choice at startup as well as while running. |
| DB04-R03 | Minor · verification and status | Draft `:173–175,253–259,403,408`. PV-DB-32 expects waiting history to be byte-identical without specifying the observation point or distinguishing full/read-only verification in PV-DB-27. Draft `:7–18,50,419–420,433` still says no CR number is allocated and presents stage 1 as a future approval action, though it is registered. | Define which files remain unchanged before recovery and the conditions allowing writes afterward. Mark stage 1 and its four confirmed source answers as recorded history. Limit outstanding record confirmation to the remaining source rows. |

## Store recovery record

`chess-a0r.3.132` records Brian’s 2026-12-03 ruling “I pass G2 for 'start fresh' moving the log aside (chess-a0r.3.132).” The requirements history and Decision Log rows at `docs/requirements.md:127,1717` correctly attribute that decision and make no change to NFR-9, DAT-5 or DAT-8. DAT-5 still governs opening, and DAT-8(b) already requires preservation through set-aside. The architect’s rationale remains identified as inference. The distinct restore review for `chess-a0r.3.143` remains a separate G1 matter.

| ID | Severity and characteristic | Evidence and impact | Recommended action |
|---|---|---|---|
| STORE132-R01 | Minor · scope and trace | `docs/requirements.md:1717`, `RELEASE_NOTES.md:29–37`, ruling proposal §4 and independent review §3.4. The approved predicate is a **regular** zero-length `chess.db` beside a non-empty `chess.db-wal`. The Decision Log and release summary omit “regular.” The release note says opening reports Missing without limiting that statement to before successful recovery. The Decision Log’s affected-ID cell is empty. | Carry the regular-file scope into the summary, specify that an ordinary open before recovery still reports Missing, and add NFR-9, DAT-5 and DAT-8 to the affected-ID cell with their review-only relationship. Keep the separate G1 approval status intact. |

## Evidence and limitations

- `[OBS]` Bead decisions, requirement and release-note diffs, the v0.3/v0.4 draft delta, the prior stage 1 review, and the Store ruling proposal.
- `[RAN]` `git diff --check -- docs/requirements.md RELEASE_NOTES.md` exited 0.
- `[UNV]` Product behavior, timing, allocation, later-stage design feasibility, disturbance and power-loss behavior. The cases reviewed remain Not Run.

**Change log** · 2026-12-04 · v1.0 · Initial independent inspection and findings.

## Follow-up check, 2026-12-04 (system architect, independent reviewer)

Short desk check of [CR-58 corrections v0.2](../../.pm/CR-58-registration-corrections-2026-12-04.md) and the database draft v0.5 changes. Compared with the registered CR-58 text, review §8 and the quotes on `chess-a0r.3.154`. Nothing run. Approves nothing.

**Corrections v0.2: Part A is faithful, with four small fixes before it goes to Brian.** The DAT-14 and DAT-26 changes narrow AGREED wording only to the limit he was told. Q1 to Q3 are sound questions with usable recommendations.

| ID | Severity | Finding | Fix |
|---|---|---|---|
| FC-01 | Minor | PV-DB-31 browser row expects a further save attempt "with the fault still present". A stopping error (DAT-14 limit) need not retry | Say the fault is busy or unavailable |
| FC-02 | Minor | The C3-01 design action is placed under "CR-58 limits", a list of limits put to the approver. This action was not in the §8.4 list | Record it as a design handoff outside that list |
| FC-03 | Minor | Part A says cases marked (Q1) wait, but no case is marked (Q1) and no case checks Q1's re-shown notice | Mark where a Q1 case would go, or drop "(Q1)" |
| FC-04 | Minor | CR58-R04: the interim "record priority as proposed" sits only in the Q3 recommendation; the register keeps "Must" until then | Say whether Part A relabels it now |

**Draft v0.5: DB04-R01 to -R03 are addressed**, with one condition on "unknown player after restore".

| ID | Severity | Finding | Fix |
|---|---|---|---|
| FC-05 | Major, before the stage 3 decision (not stage 1) | PV-DB-24a lists an unknown player after restore as lost. This matches the apparent v0.3 case ("first and last") and the store's treatment of it as an error no retry cures `[OBS SDD-chess-store 3.12]`. But restore already keeps a journal whose Players are missing in `journal/unrestored/` `[OBS SDD-chess-store 3.11.10]`, and a missing Player may exist in another backup `[INF]`. SRC-DB-12 does not name this case. DAT-20 has no outcome for an unrestored journal | State that journals restore put in `unrestored/` are not declared lost, or add an open design point and take the case out of 24a until it is settled |

**Change log** · 2026-12-04 · Follow-up check added (FC-01 to FC-05).

## Check of the applied corrections (`chess-a0r.3.154.1`), 2026-12-04

### [Reviewer]

By a software-engineer agent that wrote none of the text. Compared: the applied text in `docs/requirements.md` and `RELEASE_NOTES.md` against Brian's comments on the bead (Q1 to Q3 "A", approval to apply) and `.pm/CR-58-registration-corrections-2026-12-04.md` v0.3.

**Verdict: PASS. Findings CR58-R01 to -R03 are resolved in controlled text; R04, R05 and FC-01 to FC-04 are applied.** `[OBS]`

- Part A and Q1 to Q3 are present as dated additive text (terms, common attributes, DAT-9, -10, -14, -17, -25, -26, -50, -51, -52, -54, design handoff outside the limits list, PLY-7, CLI-5, TBR-7, history and Decision Log). No substantive addition beyond the proposal was found.
- The fifteen headings DAT-9, -10, -14, -17, -24 to -27, -32 and -50 to -55 are present; no duplicate heading; no ID added or renumbered by the corrections.
- Verification stays Not Run; no design approval is claimed.

**Observation (no action required for closure):** the correction release note says "some errors can still stop saving, and then every later result and rating is held back". The register limits the second part to a game that has an unsaved ending (DAT-14 limit).

**Limit:** the CR-58 registration was never committed, so the text before the corrections could not be diffed. "Nothing else changed" rests on reading the tagged amendments and the removed lines against `HEAD`.
