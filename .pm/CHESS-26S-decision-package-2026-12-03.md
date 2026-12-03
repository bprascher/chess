# Decision package: gate chess-26s (corrective acceptance for chess-a0r.3.96)

**Date:** 2026-12-03. **From:** program manager. **Status:** for your decision. Nothing here is accepted, committed or merged.

## 1. What went wrong
The computer-vs-computer draw change was coded before your G2 approval (`chess-a0r.3.96`, Critical). Approval now does not change that record and is not backdated.

## 2. What you would be accepting
The corrected, reduced-scope work (CR-54), uncommitted on `wip/phase3-checkpoint-2026-12-02`:

| Item | Evidence |
|---|---|
| Draw fix: in computer-vs-computer games no draw reply is allowed, and replay rejects a stored offer | `chess-domain` 234 passed, 0 failed |
| "Start fresh" after a lost store: new rename order so an interruption is not mistaken for a new install | Store checks V54-01, -02, -06 (store part) pass; V54-04 passes with one exception (`.3.132`) |
| Independent code review (`.114.6`) | APPROVE, four Minor findings |
| Document edits (`.114.3`) | Pass with conditions; the fixes made afterwards were not re-reviewed |
| Trace (`docs/engineering/CR-54-DAT-verification-trace.md` v0.3) | Not independently reviewed |

Limits: tested on this Mac only; store suite 776 passed, 9 failed (known test problems: `.3.84`, `.3.129`, `.3.130`). That the test-oracle author and the fix author were different agents is the orchestrator's statement; the tracker cannot show it. The set-aside task (`.114.5`) has no author report; its evidence is the independent review.

Tracker: `.114.4`, `.114.6` and `.114.7` are still shown in progress under other agents' expired claims. Their evidence is recorded; the program manager's forced close was blocked by the permission system. `chess-26s` therefore still shows as waiting on `.114.7`.

## 3. What stays open
- **Build is red:** `chess-app` does not compile (`.3.12.11`); the 9 test failures; one lint error (`.3.131`).
- **V54-03** (app shows the lost-store recovery correctly) and the app message part of V54-06: Not Run. App startup does not exist.
- **V54-05** (DAT-7 ruling A): Not Run, not built. Plan in CR-56.
- **Findings:** `.3.132` "start fresh" can never finish for an empty database file with a non-empty log file (needs outside damage); `.3.133` files are moved before the disk check (nothing lost in the test); `.3.134` test gaps; `.3.135` wording, section 4.
- **Risks:** two "start fresh" runs at once damaged the new store in a reviewer's test (`chess-a0r.22.15`, open, **not accepted**; the old order did the same). Power loss and other disk types are untested (`.22.11`, `.22.12`; mitigation `.114.9` not done).
- Findings `.3.12.32`, `.3.81.6`, `.3.81.7`, `.3.81.8`: evidence recorded, still open.

## 4. Wording you approved that is too broad (`.3.135`)
At G2 item 7 you accepted: "If 'start fresh' is interrupted, restore is refused until 'start fresh' is run again." In tests, restore **succeeds** if the interruption comes before the identity file `store.id` is moved (nothing is split then). After that it is refused. Recommendation: acknowledge, then the architect narrows the text by a dated amendment. The code does not change.

## 5. Must V54-03 and V54-05 pass before closing .3.96?
**Recommendation: no; carry them as open work that must be settled by gate G-4.**
- Neither checks the draw change that `.3.96` is about.
- Requiring V54-03 first appears to deadlock: it needs `.3.12.6`, which waits on `.3.95.3`, `.3.95.2` and gate `chess-4wb`, which waits on `.3.96`.
- The other view: the systems engineer recorded the closure criteria as not met, citing the unfinished corrective path, V54-05 and this gate. `.3.96` asks for the chosen correction to be verified, and CR-54 also includes DAT-7 and DAT-8. If you read it that way, answer "require"; a further change request would then be needed to break the deadlock.

If carried: V54-05 is tracked by `.3.136` / CR-56 (G-4 link added if CR-56 is approved). V54-03 has no task of its own; it stays on the trace, to be run with `.3.12.6`. Carrying does not pass or waive either check.

## 6. CR-53 questions still unanswered
- **25 s screen limit for live analysis.** A (recommended): the limit runs until the first engine result; later results arrive as progress. B: wait for the final result, limit about 30 s. As approved, the 25 s limit is 2 s short for live analysis (27 s). Confidence in A is low to medium; nothing is measured.
- **New store method.** The redesign needs `set_analysis_used_within` in `chess-store`. It crosses two crates, so it is G2. Your CR-53 pass was conditional on confirming the shorter wait; please say whether it covers this method. Task `.108.12` is needed if so. The redesign is not yet independently reviewed (`.108.6`).

## 7. Commit
Recommendation: yes, commit the changes since `b01458c` to the same branch after the current status-text edits finish. It is a checkpoint on a red build, not acceptance. No push.

## 8. Reply lines

```text
chess-26s: I accept the GATE-115 corrective evidence (CR-54): yes / no
V54-03 and V54-05 for closing chess-a0r.3.96: carry as open work / require first
Close chess-a0r.3.96: yes / no
I acknowledge restore succeeds if "start fresh" is interrupted before store.id moves; narrow the wording by dated amendment: yes / no
CR-53 live analysis: wait for first result, 25 s (recommended) / wait for final result, about 30 s
My CR-53 G2 covers the new chess-store method set_analysis_used_within: yes / no
Commit changes since b01458c to wip/phase3-checkpoint-2026-12-02, no push: yes / no
Approve CR-56 and B18: yes / no
Fold .3.129 into .3.84: yes / no
```

Closing `.3.96` would unblock gate `chess-4wb` for a later review; it does not pass it. Risks, findings and gates not named above are unchanged.
