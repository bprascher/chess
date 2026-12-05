# B20 plan change: DRAFT for Brian, 2026-12-05

Not approved, not baselined. Covers only the `.3.14` split and the work for `.3.172` to `.3.175`. Estimates come from `.pm/CORE-public-api-proposal-2026-12-04.md` (low confidence).

## 1. What you have already decided (bead comments, 2026-12-05)

| Item | Your decision | Note |
|---|---|---|
| .3.172 | G2: record the missing startup definitions, including front-end kind; allow one standard async stream library, after security and licence vetting, only if needed | Recorded after you corrected the bead id; the sentence text was copied from the .174 approval |
| .3.173 | G2: build the basic command interface first (split `.3.14`) | Needs this plan change before build |
| .3.174 | G2: after a recovery that cannot finish starting, close and ask you to reopen | Design text and build still to do |
| .3.175 | G2: create the computer players only if none exist, in one atomic Store step | Recorded from "A" and the bead id; the sentence text was copied from .174. Approving this draft as worded below confirms that reading |

Passing these gates does not approve this plan.

## 2. Split of .3.14

| Part | Content | Order |
|---|---|---|
| .3.14a (new, `.3.182`) | `protocol` Command, Reply, Query, Event and ProtocolError for part A items only; `FrontEndSession` execute, query, subscribe; dispatcher; `EventStream` | Before `.3.13` |
| .3.14b (keeps id `.3.14`) | ts-rs generation, FF-1, wire frames, part B protocol items | After `.3.13`, as now |

`.3.14` keeps its current criteria for what remains, and keeps blocking `.3.15`, `.3.17`, `.3.20`, `.4.5` and `.4.10`. The CR53-R35 and R36 formats (TBR "until .3.14") are settled in `.3.14a` where they concern part A items, otherwise in `.3.14b`.

## 3. Tasks (created deferred, `baseline=none_draft`)

| Beads | Work | Agent | Estimate | Depends on |
|---|---|---|---|---|
| .3.181 | Amend SDD-chess-app (CR and release note) for .3.172 to .3.175, including the `EngineFactory` code-to-design fix (proposal 1b, G1: needs an architect desk review) and library vetting if needed | architect | none given | B20 approval |
| .3.12.6 (exists) + .3.182 | Core types and life cycle (proposal A, 3-4 h) plus `.3.14a` | software | 14-22 h together | .3.181 |
| .3.183 | Close and ask to reopen (.3.174), with one test | software | 2-3 h | .3.181, .3.12.6 |
| .3.184 | `insert_roster_if_none` and Core use (.3.175), two-handle test | software | 3-4 h | .3.181 |

On approval: `.3.13` depends on `.3.182`; `.3.12.11` closes only if the normal build and focused tests pass; `.3.183` and `.3.184` block `.3.15`; findings `.3.172` to `.3.175` close only on verified evidence.

Total with a figure: 19-29 h. Not estimated: `.3.181`, `.3.14b`, the 1b fix and independent review of the new code. `.3.12.6` already carries a 360 minute estimate that overlaps the 14-22 h; do not add them.

Risk: `.3.14a` may not give a clean build; some items used only by part B may stay unused. If so, report them and wait for `.3.13` and `.3.14b`. No new `allow` and no wider `pub`.

## 4. Relation to B19 (.3.165)

- B19 is approved for items 1 to 6 but B18 is still the formal baseline. B20 is a change on top of B19: record B19 first, then B20.
- B20 changes no B19 item or estimate (about 6300 added minutes).
- B19 work waiting on `.3.12.11` (the App parts of `.3.137.2` and `.3.165.4`) benefits if `.3.14a` gives a clean build.
- `.3.184` changes `chess-store`; schedule it after the current store work (`.3.143`, `.3.132`) is reviewed, to avoid overlapping edits (PM proposal).

## 5. Tracker state

`.3.12.6`: stale claim released with `bd reclaim --id` on 2026-12-05; now open. `.3.181` to `.3.184` are deferred. No dependencies or existing criteria were changed. No commit or push.

## 6. To approve

"I approve plan change B20 as drafted in .pm/B20-plan-change-draft-2026-12-05.md, including recording B19 first, and confirm my .3.175 answer as stated."
