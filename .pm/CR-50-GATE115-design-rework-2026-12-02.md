# CR-50 — GATE-115 bounded architecture feasibility and independent review

**Status:** BASELINED B14 — approved by Brian on 2026-12-02  
**Source baseline:** B13  
**Recorded baseline:** B14 (local Beads baseline; no Git commit or remote sync)  
**CR issue:** `chess-a0r.3.103`  
**Approval gate:** `chess-y84`  
**Existing G2 gate:** `chess-ama` (remains open)  
**Related corrective gate/finding:** `chess-26s` / Critical `chess-a0r.3.96`

## Decision requested

Brian approved CR-50 Option A on 2026-12-02. This authorizes the local B14 Beads baseline, one no-code architecture refinement, and a separate independent architecture review. It does not pass GATE-115 G2, close `chess-ama`, resolve `chess-26s`, close or waive `.3.96`, or authorize implementation.

## Why this CR exists

On 2026-12-02, Brian selected Option B for GATE-115: return the design for one bounded review cycle. The existing SA v0.2 proposes a durable recovery-intent manifest because current Store startup reconciliation is insufficiently addressed, but manifest feasibility and crash recovery are not established. The package also lacks an independent architecture review. This delta supplies those two missing pieces before G2 is presented again.

The accepted SE recovery contract remains the input. No requirements, controlled SDDs, code, or tests are changed by this proposal. The open Critical process finding remains visible; this work does not rewrite the historical sequence.

## Proposed work

| Issue | Owner / stance | Deliverable | Estimate | Dependency |
|---|---|---|---:|---|
| `chess-a0r.3.103.1` | System Architect / Engineer | `.pm/GATE-115-compatibility-architecture-v0.3.md`: inspect current Store startup and persistence interfaces; specify a feasible recovery-intent manifest and crash-safe state transition; reconcile the SE contract; document retry, byte preservation, rollback/downgrade, verification evidence, and G3 classification | 180 min | Approval of CR-50 and local B14 baseline recording |
| `chess-a0r.3.103.2` | System Architect / independent Reviewer invocation | `.pm/GATE-115-independent-architecture-review-2026-12-02.md`: independently challenge Store feasibility, ordering, persistence boundaries, crash windows, rollback, and contract coverage; issue findings and a verdict | 90 min | `.103.1` |

**Total estimate:** 270 minutes (4.5 hours), excluding approval and later G2/G3 gate waits. Estimates are planning values, not commitments. No implementation or controlled-document change is included.

## Acceptance and next gates

The refinement is ready for G2 re-presentation only when the v0.3 artifact demonstrates feasibility against actual Store startup and persistence interfaces, describes crash outcomes at every state transition, and reconciles the SE v0.2 contract. The independent review must be a fresh System Architect invocation and must record findings and a clear verdict.

After those deliverables, the PM will run a full process-compliance check and prepare an updated GATE-115 package. Brian must still decide G2 at `chess-ama` and separately disposition the proposed G3 requirement before any implementation can be authorized. The corrective evidence gate `chess-26s` remains later in the sequence.

## Baseline and dependency impact

- This is the approved structural delta from B13, recorded as B14. Approval gate `chess-y84` is resolved; the tasks are open in dependency order.
- The B14 delta does not authorize code implementation or a GATE-115 G2/G3 decision.
- No existing task is removed or reordered. `chess-ama`, `chess-26s`, `.3.96`, and implementation `.21.5` keep their current status and constraints.
- The work adds 270 estimated minutes to the program and can reduce the risk of passing G2 with an unproven Store persistence design.

## Options and recommendation

| Option | Effect | Cost / risk |
|---|---|---|
| **A. Approve CR-50** | Record the delta in local Beads baseline B14; open the two tasks after the approval gate; return to Brian with an updated GATE-115 package | Adds 4.5 estimated hours and preserves independent review before G2 reconsideration |
| **B. Defer** | Keep both tasks deferred and `chess-ama` open | No added work starts; GATE-115 remains unable to advance on the current evidence |
| **C. Reject** | Close the CR as rejected; keep `chess-ama` open and CR-46 implementation blocked | Avoids this analysis cycle but leaves Store feasibility, crash protocol, and independent-review gaps unresolved |

**PM recommendation:** A. This is the bounded work Brian selected, and it addresses the specific evidence gap that prevents a supported G2 recommendation. Confidence: medium; source inspection may show that the manifest design needs a different protocol or a larger CR.

## Current state

- Brian's Option B decision is recorded at `chess-a0r.3.102`.
- CR-50 approval is recorded at `chess-a0r.3.105`; B14 is recorded locally.
- Task `.103.1` is in progress with the System Architect; independent review `.103.2` is open and blocked by `.103.1`; `chess-y84` is resolved.
- GATE-115 G2 `chess-ama` remains open; no design gate has passed and no implementation is authorized.

## Baseline and dispatch checks — 2026-12-02

**Process compliance:** **The historical Critical finding `chess-a0r.3.96` remains open and visible.** Brian's Option B decision and CR-50 approval do not waive it. B14 is recorded; `bd diff baseline-b14 HEAD` contains expected execution updates for the approved CR-50 tasks only. The six old actionable close records without `close_reason` remain documented in `.pm/B12-process-compliance-CR49-approval-2026-12-01.md` and corrective evidence findings `.3.93/.3.94`.

**Checks:** `bd dep cycles` and `bd orphans` found none; `bd stale -d 3` found none; `bd lint` reports 6 legacy/template issues and 7 warnings; `bd find-duplicates` reports 27 potential pairs, with no CR-50 duplicate or overlapping active GATE-115 assignment. Architecture task `.103.1` is dispatched; no implementation task is in progress. No tests/builds were run for this planning and process-review cycle.

**Churn:** one signal: `.3.77` exceeded 2x its 45-minute estimate; its last heartbeat was 08:36Z and lease expired 08:41Z. Cause was the broad C12 audit plus reprioritization to the GATE-115 human blocker. PM logged the intervention, flagged churn, and released the claim; C12 remains open and incomplete. CR-50 `.103.1` is now dispatched under B14.

## Execution outcome — 2026-12-02

The bounded refinement `.103.1` and independent review `.103.2` completed. After the first review returned six findings, PM authorized one convergent correction pass within the approved scope and a second fresh review. The corrected artifact addresses the original findings at design level, but the second review still returned **Rework**: F-115-R2-01 shows that on first open with no intent, `Store::open` can run generic reconciliation before App semantic replay. The independent review also carries a lock-order retry case and partial count/UI contract status. No gate was passed, no implementation was authorized, and `.3.96` remains open.

Because CR-50's bounded correction cycle is complete, additional requirements/design work is held in proposed CR-51 (`chess-a0r.3.106`) with approval gate `chess-bxr`. Its tasks remain deferred pending Brian's decision. See `.pm/CR-51-GATE115-first-run-ordering-2026-12-02.md` for the proposed scope and options.
