# Human decision — B23 Core task ownership and mapping

**Decision issue:** `chess-a0r.3.204.18`  
**Plan:** CR-AppCore-G2 v0.2, local B23  
**Status:** Decision recorded — option 1 accepted on 2026-12-06 (America/Chicago)  
**Scope:** Legacy ownership and exact mapping only; no task estimates or B23 scope are changed by this decision.

## Decision recorded

Brian chose **option 1**: the B20 SWE assignments are inactive, and the exact mapping below is approved. Beads decision `.3.204.18` records the response. The PM then superseded `.3.12.6`, `.3.182`, and `.3.183` with the mapped B23 work; cleared only the now-confirmed inactive assignments; preserved the existing worktree changes; and closed process finding `.3.200`. This resolves ownership and mapping only, not final G2 acceptance.

## Evidence

- `.3.12.6` is `in_progress`, assigned `software-engineer`, started 2026-12-05 19:19:40Z, with B23 metadata after the approved baseline change.
- `.3.182` is `in_progress`, assigned `software-engineer`, started 2026-12-05 19:19:39Z, also originally B20.
- `.3.183` is `open`, unassigned, originally B20.
- Neither in-progress item has a recorded lease/heartbeat. The live specialist inventory has no active SWE worker, but neither fact proves the recorded owner abandoned the work.
- The working tree has pre-existing modifications in `crates/chess-app/src/core.rs`, `crates/chess-app/src/core/tests.rs`, and `crates/chess-app/src/session.rs`. The diagnostic spike confirms those files overlap the new tasks, but cannot determine their author or owner. Preserve these changes.
- The accepted read-only spike is `.pm/CR-AppCore-G2-work/estimate-spike.md`; its complete identical build output is `.pm/CR-AppCore-G2-work/evidence/cargo-check-output.txt`. Both normal and test-support cargo checks currently fail with 110 `dead_code` diagnostics. The spike made no source edits.

## Proposed legacy-to-B23 mapping

| Legacy issue | Proposed B23 implementation/evidence | Status handling after your decision |
|---|---|---|
| `.3.12.6` lifecycle | `.204.2`–`.204.7`, plus `.204.13` acceptance evidence | Keep untouched until you confirm ownership; if inactive, record supersession only after preserving/reviewing the existing diff. |
| `.3.182` Core/Part A protocol | `.204.3`, `.204.8`–`.204.12`, plus `.204.13` | Same ownership check; preserve/review overlapping edits before any replacement work. |
| `.3.183` recovery success then start failure | `.204.6` (with `.204.4`/`.204.5` prerequisites) | Map to `.204.6`; do not close until its acceptance evidence passes. |
| `.3.12.11` normal build finding | `.204.13` evidence; actual fixes assigned only to mapped implementation tasks | Keep open until its own criteria pass. |
| `.3.172` public Core/EngineFactory design | `.204.2` and `.204.3`, verified by `.204.13` | Keep open until criteria pass. |
| `.3.173` Part A before Part B | `.204.8`–`.204.12`, verified by `.204.13` | Keep open until criteria pass. |
| `.3.174` recovery then start failure | `.204.6` | Keep open until criteria pass. |
| `.3.175` atomic first roster | `.204.5` uses closed `.3.184`; `.204.13` verifies integration | Keep open until criteria pass; do not reimplement Store work. |

The exact approved task sequence, scope exclusions, and review gates remain in [CR-AppCore-G2 v0.2 / B23](/Users/brianprascher/Projects/chess/.pm/CR-AppCore-G2-draft-2026-12-06.md). `.204.18` blocks `.204.2`–`.204.13` until this decision. `.204.17` remains the later final human G2 pass/return gate.

## Estimate note

The spike proposes **37–61 hours** for implementation tasks `.204.2`–`.204.13`, excluding the completed spike and review/PM; the baselined review/PM range is 4–7 hours. With the existing 20% contingency, that is approximately **49–82 hours remaining**, compared with the approved v0.2 whole-plan range of **43–68 hours**, which included the spike. The spike’s actual elapsed effort was not recorded. These are low-confidence proposed ranges; no B23 estimate fields or scope have been changed. Adopting a revised baseline estimate beyond the approved contingency would require a separate CR.

## Choices

1. **Accepted:** Confirmed the `.3.12.6` and `.3.182` SWE assignments are inactive and approved the exact mapping above. Reconciliation is recorded in Beads.
2. **Confirm active:** Confirm an existing SWE handoff remains active. Keep legacy statuses/assignments, hold the overlapping B23 implementation tasks, and record a handoff plan before any duplicate work.
3. Not selected: if ownership cannot be confirmed, keep the hold in place; or return the mapping with specific edits.

**Implementation status:** `.204.2` is the next approved B23 task. The exact task map and estimates remain unchanged.
