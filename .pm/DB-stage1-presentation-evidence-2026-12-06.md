# Database Stage 1 presentation evidence

**Version** 1.0 · **Date** 2026-12-06 · **Owner** Systems engineer · **Stance** Independent reviewer  
**Tracker** `chess-a0r.3.165.3`, with decision evidence on `chess-a0r.3.154` and later-draft finding `chess-a0r.3.154.2`

## Acceptance check

The evidence meets the presentation task `.3.165.3` criteria. The independent check granted no approval. Brian separately confirmed the record and passed G2/G3 for the Stage 1 requirements wording and direction. The design and verification remain pending. No Stage 1 approval or UQ-1 through UQ-5 response needs to be requested again.

| Acceptance criterion | Evidence | Disposition |
|---|---|---|
| Independently check v0.3 | The system architect's review inspected DBR2-01 to -06, DBR-04/-09/-12, Stage 1 §0.1 and approval order, the held CR-56 item 2, and the UQ wording. The reviewer recorded SHA-256 prefix `13f2a289`, which matches the retained v0.3 copy. `.154` comment `c8b7ba0…`, Dec 4 at 9:43 a.m. CST, records the verdict and conditions. | Met. The review permits presentation under §8.3. [Source draft §0.1](DB-behaviour-requirements-draft-2026-12-04-v0.3.md#01-stage-1-what-you-would-be-asked-to-approve-not-yet-asked), [independent review §8](REVIEW-2026-12-04-DB-requirements.md#8-short-re-check-of-v03-2026-12-04). |
| Put the Stage 1 list to Brian | `.154` comment `8488e02a…`, Dec 4 at 9:51 a.m. CST, attributes the presentation to review §8 and draft §0.1, including C3-01 and the review conditions. Brian's recorded words are “Item 0 is correct. I pass G2 and G3 for database stage 1, items 1 to 6.” | Met. The controlled CR-58 record mirrors the presentation, including the unfinished-slot and exit-rule changes and the blocked-later-endings disclosure. Brian selected item 4's continuing-retry option. The original prompt wording is evidenced by the presentation record and recorder's attribution. [Review §8.4](REVIEW-2026-12-04-DB-requirements.md#84-plain-language-list), [CR-58 Decision Log](../docs/requirements-changelog.md#decision-log). |
| Put UQ-1 through UQ-5 to Brian | The five responses below match both the choices in v0.3 §8 and the trace in v0.4 §8. | Met. The first-launch full-disk subcase was communicated as a default. The response record contains no separate affirmative choice for that subcase. [v0.3 §8](DB-behaviour-requirements-draft-2026-12-04-v0.3.md#8-remaining-questions-for-you), [v0.4 §8](DB-behaviour-requirements-draft-2026-12-04-v0.4.md#8-follow-up-questions-answered). |
| Presentation marks nothing approved | The independent check says “Approves nothing.” Its presentation list states that wording and direction are the scope of the proposed decision and that the design returns after independent review. | Met. The later approval is Brian's recorded decision. The separate CR-58 registration and correction records do not pass the design gate. [Review §8](REVIEW-2026-12-04-DB-requirements.md#8-short-re-check-of-v03-2026-12-04), [CR-58 Decision Log](../docs/requirements-changelog.md#decision-log). |

### Follow-up decisions

The comment identifiers refer to `bd --readonly comments chess-a0r.3.154 --json`. Times are on December 4, 2026, CST.

| Question | Recorded answer and scope | Comment | Draft v0.4 trace |
|---|---|---|---|
| UQ-1, what catches up on recovery | **A.** Previously tracked games catch up if the disk or database recovers while the app is open. Games started untracked stay unsaved. | 9:44 a.m., `690d8d2b…` | DAT-41, DAT-58 |
| UQ-2, reopening saved games during failure | **B.** A saved unfinished game cannot be reopened untracked. A game already open can continue under the applicable failure rules. New untracked games can be offered. This removes the UQ-1 message caveat about a saved game reopened at startup. | 9:45 a.m., `7f547887…` | DAT-21, DAT-57, §7.2(2) |
| UQ-3, startup failures beyond full or read-only disk | **B.** Brian: “B, and inform the user that there is an error with the database and games will not be saved, ratings will not be updated, etc.” The option covers a busy, unresponsive, damaged or missing database or lack of write permission. Preserve waiting history. | 9:47 a.m., `2dc7b6e8…` | DAT-20, DAT-33, DAT-59, CF-25 |
| UQ-3, first launch with a full disk | The recorder states retry or quit was communicated as the default unless Brian says otherwise. No extension to other first-launch failures is recorded. | 9:47 a.m., `2dc7b6e8…` | DBQ-19, DAT-44, DP-2 |
| UQ-4, timing and user choice | **A.** Offer only once the failure is confirmed and start only on choice. For busy, offer after the full retry cycle. For unresponsive, offer after the first failed reconnect and keep reconnecting. For full or read-only disk and damaged or missing database, offer immediately upon confirmation. The duration estimate and confirmation rule for permission failures remain design inputs. | 9:48 a.m., `a7ea75b3…` | DAT-46, DAT-59, DAT-60 |
| UQ-5, both sources yield no readable game | **A.** Report the game lost, remove it with no rating change, and preserve its history file in the damaged folder. The prior game-specific loss direction requires a working database. A busy or unavailable database drops nothing. The approved CR-56 behavior still requires a follow-up change to adopt this direction. | 9:49 a.m., `98d1184b…`, read with `7eb39ce1…` at 9:28 a.m. | DAT-36, DAT-37, §7.2(6), §7.4, CF-20 |

## Remaining requirements and design work

| Scope | Open point |
|---|---|
| Stage 1 design, DP-6 | Identify the game whose stopped, unsaved ending blocks later results. Use one estimated stop-and-save budget (TBR-6) and resolve measurement and margin under TBR-7. These are design and verification tasks under the approved requirement scope. |
| Stage 3, DP-5 and DP-7 | Define a readable game in the database when the history fails at its first record. Define what happens when restore has parked a readable journal because a Player is missing, including any effect on the startup gate. Take redone CR-56 item 2 and its follow-up on passed items through the planned design review and human gate. |
| Stage 6, DP-1 to DP-4 | Settle whether temporary Players are offered when the Player list is unavailable, the choices at other first-launch failures, and how full, read-only and permission failures are confirmed. Reconcile any proposed untracked path after a pre-upgrade backup or upgrade failure with the existing DAT-6 and PLAT-5 rules. The approved retry-or-exit rule for a failed backup remains operative. Define the exact “first launch” predicate and cover the read-only case, which is outside the communicated full-disk default. |
| Other source directions | V0.5 leaves TBC-DB-1 open for source rows other than the Stage 1 sources confirmed under item 0. Confirm only the relevant later-stage wording with its review package as needed. |

See [v0.4 review disposition](DB-behaviour-requirements-draft-2026-12-04-v0.4.md#9-review-disposition), [current draft §8.2](DB-behaviour-requirements-draft-2026-12-04.md#82-open-points-left-by-the-answers-design-owner-system-architect-before-the-stage-shown), and [controlled DAT-6](../docs/requirements.md#dat-6-agreed-2026-10-26-q75-backup-before-schema-upgrade).

### Draft-only recommendation for `.3.154.2`

V0.5 addresses DB04-R01 to -R03 and adopts the independent architect's FC-05 option to exclude unknown Players after restore from PV-DB-24a while DP-7 remains open. This independent recheck confirms that the exclusion is in the fixture and that DP-7 records the preservation default. A residual wording gap remains because DAT-36 and held item 2(4) still allow a game-specific failure to be classified as loss without pointing to DP-7. The test now avoids the case but the clauses can still be read to include it.

Proposed draft annotation beside DAT-36 and in item 2(4):

> A restore that retained a journal in `journal/unrestored/` because a referenced Player was missing establishes only that restore could not apply the journal to that copy. Keep that journal and do not classify its game as lost on that basis alone. The treatment of that journal during startup reconciliation remains open under DP-7.

Retain PV-DB-24a's exclusion. For DP-7 review, use a restore fixture with a healthy database, readable retained journal and missing Player UUID. Verify that recovery preserves the journal and that the missing Player alone does not cause a lost-game disposition. Leave startup access, reporting and later recovery open for the Stage 3 design decision. This wording is a proposal with no new disposition. [Independent findings and FC-05](../docs/engineering/review-cr58-registered-requirements.md#follow-up-check-2026-12-04-system-architect-independent-reviewer), [Store SDD §3.11.10](../docs/design/SDD-chess-store.md#31110-restore-dd-st-021).

## Evidence limits

Read the tracker comments, controlled Decision Log, retained drafts and review record. Verified the v0.3 checksum against the review reference. The records establish what was presented and answered. The original session transcript and product tests were outside this check. No tracker changes or gate actions were taken.
