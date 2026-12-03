# CR-42: Correct stale untimed-clock wording in Architecture §11.4.15

**Status:** BASELINED B8 — independent review passed; local B8 Beads baseline recorded  
**Date:** 2026-11-30  
**Baseline:** B7  
**Owner:** System Architect  
**CR issue:** `chess-a0r.3.74`  
**Blocked condition:** `chess-bix`  
**Downstream task:** `chess-a0r.3.12` (chess-app part A)

## Decision requested

Approve CR-42 and authorize recording the resulting B8 Beads baseline locally after the approved correction and independent review are complete. No Git commit, push, or remote sync is included.

## Problem and goal

Architecture §11.4.15 fact 8 and `SDD-chess-app.md` DD-APP-03 agree that an untimed `GameSnapshot.clocks` field remains present with the `ClockSync` type, while the values returned when `Clock::sync` has no clock spec are left to the domain owner. The next paragraph in the architecture still calls the untimed shape unresolved. That internal contradiction leaves `chess-bix` open and blocks app Part A.

CR-42 removes that contradiction with one text-only sentence correction. It introduces no behavior, API, requirement, or verification change.

## Proposed delta

In `docs/architecture.md` §11.4.15, replace the sentence:

> So the only open points are the view-to-snapshot step and the untimed shape in fact 8 (reopen 1: `running_side` itself is now `[OBS]` in the domain type).

with:

> The only open point is the view-to-snapshot builder; fact 8 and DD-APP-03 settle the untimed snapshot shape as the same non-null `ClockSync` type, while the values returned for `spec = None` remain for the domain owner.

The following sentences remain unchanged. The proposed wording reflects the existing Architecture fact 8, D-89 item 3, and app SDD text; it does not decide the domain’s `Clock::sync(None)` values.

## Scope and impact

| Area | Impact |
|---|---|
| Baseline artifact | One sentence in `docs/architecture.md` §11.4.15; controlled under CR-42 |
| Requirements / interfaces / behavior | None |
| Tests / code | None |
| Existing work invalidated | None |
| Open dependency | `chess-bix`; `chess-a0r.3.12` remains blocked until that condition closes |
| Estimate | 30 minutes total: 15-minute architect text correction and 15-minute independent architect review; estimate basis is one sentence and one focused cross-reference check |
| Contingency | 20% (6 minutes) for review edits; estimate, not a commitment |
| Baseline effect | B8 recorded locally after approval and independent review; B7 retained as history |

## Options

| Option | Path | Consequence |
|---|---|---|
| **A — Approve CR-42 (recommended)** | Make the one-sentence correction, have a fresh System Architect independently review it, verify that only the approved wording changed, close `chess-bix`, and record B8 locally. | Resolves the contradictory text and unblocks app Part A with no behavior change. Estimated 30 minutes plus 20% contingency. |
| **B — Defer** | Leave B7 unchanged and keep `chess-bix` / app Part A blocked until a later architecture amendment. | No baseline edit; the app critical path remains blocked. |
| **C — Reject** | Keep the current architecture text and close the CR as rejected. | The contradictory wording remains and the `chess-bix` prerequisite still blocks app Part A; a different resolution would be needed. |

## Recommendation

Approve Option A. The target architecture fact and SDD already agree; only the stale sentence needs correction. Confidence: high, based on the System Architect’s direct comparison of §11.4.15 fact 8 and DD-APP-03.

## Draft work breakdown (not authorized to start until approval)

1. `chess-a0r.3.74.1` — System Architect corrects only the specified sentence (15-minute estimate).
2. `chess-a0r.3.74.2` — a fresh System Architect invocation independently checks the corrected paragraph against D-89 and DD-APP-03 (15-minute estimate).
3. PM verifies the exact diff, closes `chess-bix`, and records the approved B8 tracker baseline after both tasks pass.

The draft tasks are deferred. Human gate `chess-80n` blocks app task `chess-a0r.3.12` until Brian decides CR-42 and the `chess-bix` condition is closed. After approval, the draft tasks will be opened and their author-to-review dependency retained.

## References

- `docs/architecture.md` §11.4.15 fact 8, the paragraph immediately following fact 8, and D-89 item 3.
- `docs/design/SDD-chess-app.md` DD-APP-03 (current B7 SDD text).
- `chess-bix` (minor condition; owner System Architect; before app code).
- `chess-a0r.3.12` (app Part A; blocked by `chess-bix`).

## Approval record

Brian approved Option A on 2026-11-30: “I approve CR-42 and authorize local B8 beads baseline recording after implementation and independent review.” Decision recorded as `chess-xww`. The approved one-sentence architecture edit is complete. Independent System Architect review `chess-a0r.3.74.2` passed with no findings. B8 was recorded locally as `baseline-b8`, with snapshot `.pm/baseline-b8.jsonl`; `bd diff baseline-b8 HEAD` was clean at verification. B7 remains available as history. No Git commit, push, or remote sync was performed.
