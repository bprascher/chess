# Phase 3 B22 carry-forward impact draft

**Status:** DRAFT — decision support only, 2026-12-06  
**Stance:** Planner  
**Request:** Decide how to make remaining Phase 3 work dispatchable after B21 without dispatching tasks against stale baseline metadata. This document does not alter Beads or the baseline.

## Recommendation

Use option **B** as the immediate control: keep B21 current, dispatch only the three tasks expressly released by B21, and prepare specific change requests for any other work that must resume. B21's record authorizes only `chess-a0r.3.188.2`, `.188.4`, and `.188.3`; it does not authorize a phase-wide restamp. The tracker currently shows 50 non-closed direct Phase 3 children whose baseline metadata is absent or differs from B21. Dispatching any of those 50 as B21 work would exceed the recorded release.

If Brian wants the remaining legacy scope carried forward together, option **A** is viable only as a new human-approved baseline: first reconcile the stale records, then approve a B22 artifact and baseline it. “No scope changes” still means re-baselining 50 records, and does not mean the tasks are all ready or safely dispatchable. Option **C** is also a human scope decision; it must identify what to defer or descope rather than silently removing work.

## Evidence and scope

- **Inherited B21 record:** `.pm/B21-baseline-record-2026-12-06.md` says Brian authorized a local checkpoint and release of exactly three deferred documentation tasks (`.188.2`, `.188.4`, `.188.3`). It retains run-to-gate autonomy and G-4 at `.3.25`; CR-60 remains open; `.188.5` stays open; `.189` remains the separate CR-58 allocation finding. The recorded B21 checkpoint reported 134/189 direct children closed.
- **Current Beads read:** `chess-a0r.3` has `metadata.baseline_current=B21`; phase label still says `baseline:B16`, and its own `metadata.baseline` is B16. The Phase 3 epic remains `autonomy:run-to-gate`. These inherited phase labels/metadata are not evidence that each child is B21-baselined.
- **Current mismatch set:** `bd list --all --json -n 0 --parent chess-a0r.3`, filtered to non-closed records with missing or non-B21 `metadata.baseline`, returns 50: 48 `open`, one `in_progress`, and one `blocked`; no `deferred` records were returned by this filter. Therefore the reported 189-child B21 denominator and the present 50-item mismatch set are different measures; this draft does not infer that all 50 were in scope of the 189 checkpoint count.
- **Important ambiguity:** `--parent chess-a0r.3` yields Phase 3 direct children in this tracker output, including task, bug/finding, decision, and gate records. It is not a clean count of executable implementation tasks. A B22 would have to preserve types and review each record's authority and applicability, not treat all 50 as dispatchable tasks.

## Current mismatch inventory

Counts below are current tracker values, not B21 snapshot values.

| Status | Count | Baseline metadata |
|---|---:|---|
| Open | 48 | Mixed: missing, B10, B16, B18, B19, B20 |
| In progress | 1 | B20 (`chess-a0r.3.182`) |
| Blocked | 1 | B10 (`chess-a0r.3.12`) |
| Deferred | 0 returned | — |

The 48 open mismatches, grouped by metadata value, are:

- **B20 (8 open):** `.3.173`, `.3.172`, `.3.183`, `.3.175`, `.3.174`, `.3.15`, `.3.13`, `.3.14`. The ninth B20 record, `.3.182`, is in progress.
- **B19 (13):** `.3.168`, `.3.159`, `.3.158`, `.3.157`, `.3.156`, `.3.155`, `.3.154`, `.3.137`, `.3.118`, `.3.108`, `.3.165`, `.3.161`, `.3.116`.
- **B18 (1):** `.3.25` (G-4 human gate).
- **B16 (2):** `.3.114` (CR-54), `.3.117` (finding).
- **B10 (13):** `.3.77`, `.3.71`, `.3.35`, `.3.30`, `.3.24`, `.3.23`, `.3.22`, `.3.21`, `.3.19`, `.3.20`, `.3.18`, `.3.17`, `.3.12` (blocked).
- **Missing baseline (12):** `.3.146`, `.3.141`, `.3.139`, `.3.136`, `.3.189`, `.3.186`, `.3.169`, `.3.152`, `.3.185`, `.3.180`, `.3.170`, `.3.160`.

## Assignment, lease, estimates, dependencies, and gates

- `chess-a0r.3.182` is the sole in-progress **direct-child** mismatch. Current Beads reports status `in_progress`, assignee `software-engineer`, baseline B20, and a dependency on closed `.3.181`; it blocks `.3.15` and `.3.13` under the current dependency graph. Its `lease_expires_at` and `heartbeat_at` fields are null. Null fields mean no lease timestamps are recorded in this issue output; they do not establish that a lease expired. The current session reports no live SWE worker, so treat ownership/lease health as unresolved and do not assume the work can safely resume.
- **Nested descendant omitted by the direct-child filter:** `chess-a0r.3.12.6` is also `in_progress`, B20, assigned to `software-engineer`, with a 360-minute estimate, but it is a child of `.3.12`, not a direct child of `.3`. Its `lease_expires_at` and `heartbeat_at` fields are null; again, null is missing lease timestamp data, not evidence of an expired lease. No live SWE worker is present. Its recorded dependencies include the closed B20 SDD task `.3.181`, closed `.3.12.7`, `.3.114.6`, `.3.81.3`, `.3.81.4`, and `.3.95.3`, plus parent `.3.12` (currently blocked). Its acceptance/design notes specifically call out `.3.95.3` and `.3.81.3`; inspect current edge semantics before dispatch. This nested in-progress item is not included in the 50 direct-child mismatch count, so 50 is not the full descendant mismatch set.
- `chess-a0r.3.12` is the sole stored `blocked` mismatch. It is B10, has a 600-minute estimate, and has multiple blockers including closed and human-gate dependencies. Its recorded dependency set includes `chess-ufy`; the blocked status and old baseline mean it is not dispatchable from this assessment.
- The other 48 mismatches are stored `open`; Beads output shows no assignee for those records. Dependency edges remain as recorded, and may point to closed, open, gate, or cross-phase work. Examples with direct downstream effect: `.3.139` blocks `.3.12.6`; `.3.136` is discovered from `.3.137`; `.3.152` blocks `.3.12.6`; `.3.183` blocks `.3.181` and `.3.12.6`; `.3.25` is the human G-4 gate and blocks numerous Phase 3 and cross-phase items.
- Of the 50 mismatch records, **33 lack `estimated_minutes`** in the current filtered Beads output; 17 have estimates. Missing estimates prevent a defensible aggregate remaining-effort or critical-path estimate for B22. The three B21 CR-60 documentation tasks also have unrecorded estimates per the B21 record.
- G-4 remains a human gate at `.3.25`; no B22 restamp resolves or passes it. Phase 3 run-to-gate autonomy does not override human-only gate decisions or authorize changed scope.

## Options

### A — Create B22 carrying forward unresolved scope, with no acceptance/dependency/scope changes

**Effect:** Human approves a new baseline covering the 50 current non-closed mismatches (subject to item-by-item reconciliation), while preserving current acceptance and dependency relationships. The three B21 tasks remain part of history; B22 becomes current for its approved carry-forward set. Must resolve the in-progress `.3.182` ownership/lease question and estimate gaps or explicitly accept them as data gaps before a useful schedule/critical-path claim.

**Benefits:** One coherent baseline for the carried-forward Phase 3 work; avoids each item remaining tied to B10–B20 or no baseline.

**Costs/risks:** Requires a broad CR and review across heterogeneous records, including a G-4 gate, findings, decisions, old compliance work, and implementation tasks. Metadata restamping alone would not resolve blockers, old approval limits, unresolved gate decisions, or applicability. A change-control review could discover required scope/dependency/acceptance changes, contradicting the option's “no changes” constraint; those must be raised separately rather than smuggled into B22.

**Human approval required:** Approve the B22 CR/artifact and exact included issue set; approve any scope, acceptance, dependency, estimate, or autonomy changes if identified; separately decide G-4 when its package is ready. No B22 baseline operation is authorized by this assessment.

### B — Keep B21 and finish only B21 tasks, then request specific CRs as needed (recommended)

**Effect:** Continue only `.3.188.2`, `.3.188.4`, `.3.188.3` under B21 and their recorded ordering. Keep the other 50 mismatches out of dispatch. For each legacy work item needed next, prepare a narrowly scoped CR identifying the target records, dependencies, acceptance, estimates, and gate effect; baseline only after explicit human approval.

**Benefits:** Matches the exact scope in the B21 record, limits unnecessary re-baselining, and allows immediate progress on the expressly released documentation work.

**Costs/risks:** More than one CR may be needed; dependencies can require bundling. The unresolved work remains visibly stale until its CR is approved. In particular, `.3.182` is already in progress under B20; do not claim its work as authorized by B21. Human direction is needed on whether to suspend/hold that work pending a B22/CR, or to accept a specific CR for it.

**Human approval required:** No new approval is needed for the three B21 tasks if their existing release is still active; human decision is needed for any CR, scope ordering/descope, and G-4 pass. Confirm disposition of already in-progress `.3.182` before treating it as resumable B21 work.

### C — Defer or descope unresolved legacy tasks

**Effect:** Reduce the carry-forward set, either temporarily defer selected items or remove selected work from Phase 3 scope through approved change control.

**Benefits:** Can shrink the B22 review and focus the near-term critical path.

**Costs/risks:** Deferral and descope are not interchangeable; descope changes approved scope and may affect G-4 exit, traceability, or downstream dependencies. No evidence in this read establishes which items are safe to remove.

**Human approval required:** Select exact IDs and whether each is deferred or descoped; approve impact to acceptance, dependencies, and G-4. PM cannot infer these choices from inactivity or old metadata.

## Decision requested

Recommend **B** now, with two explicit human choices at the next review: (1) whether `.3.182` is to be held pending a targeted CR or included in a B22 carry-forward proposal, and (2) whether to authorize drafting a B22 CR for the broader unresolved set after normalization of the 50-record inventory. Option A is a reasonable alternative only if Brian wants a phase-wide baseline reset; option C needs specific IDs and dispositions.

## Verification limits

Read-only Beads queries and the B21 baseline record were used. No tracker state, baseline pointer, or remote was changed. This draft is not a baseline proposal or approval request. The 50-item count is the current direct-child filtered set; it excludes nested descendants such as `.3.12.6`. The exact count of all non-closed descendants with missing or non-B21 baseline metadata was not computed here. A formal B22 proposal should inspect each record's full dependency context and acceptance criteria before fixing its included set.
