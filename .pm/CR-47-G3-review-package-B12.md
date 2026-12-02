# CR-47 G3 persisted `analysis_used` contract review

**Gate:** `chess-d22` — Gate: CR-47 G3 persisted analysis_used contract  
**Blocked task:** `chess-19w.3` (implementation)  
**Baseline:** B12  
**Date:** 2026-12-01 (America/Chicago)  
**Human reviewer:** Brian Prascher  
**Gate state:** Resolved on 2026-12-01 by Brian's approval of Option A; SA condition `.19w.6` is PM-accepted and closed; implementation `.19w.3` is now in progress  
**Human decision:** Option A approved by Brian (decision `chess-a0r.29`). The gate was resolved with architecture condition task `chess-19w.6`, now PM-accepted and closed; `.19w.3` is in progress.

## Post-gate condition review

The SA condition deliverable is `.pm/CR-47-analysis-used-design-condition-B12.md`. PM verified its acceptance criteria and closed `.19w.6`. The crate-private session actor route is within the approved App live/replay handoff and Brian's G3 Option A failure-ordering condition; it changes no public Store API or stored schema. Finished-game WhatIf remains outside CR-47, consistent with its unchanged post-game analysis scope and D-138's Training grant latch. Implementation `.19w.3` has started and must verify the existing error mapping and resume/replay serialization against the accepted source baseline; any need for a public error/API change requires change control. No tests or controlled edits were part of `.19w.6`, and `FIND-APP-A-REV-001` remains open.

## Original decision request (resolved by `chess-a0r.29`)

Brian approved Option A. The historical decision record and current implementation status are above. The gate is resolved; `.19w.3` is active under its approved scope.

## Evidence and current behavior

- SWE classification: `.pm/CR-47-analysis-used-classification-B12.md`.
- SE trace and proposed G3 decision: `.pm/CR-47-analysis-used-SE-trace-B12.md`.
- DAT-3 requires per-game storage of whether analysis was used. Approved architecture decision D-138 defines `analysis_used` as a monotonic Store latch and classifies the stored meaning as G3.
- Both live terminal persistence and terminal replay currently construct `FinalizeInputs { analysis_used: false }`. Store OR preserves an existing true row but a false journal `GameEnd` cannot reconstruct the fact from the journal.
- App SDD §11.5 describes the desired handoff but is explicitly unreviewed/unapproved. §11.1 permits analysis to continue after a failed latch write, leaving a possible lost fact if the process crashes before terminalization.
- Five proposed cases cover live grants, replay synthesis, Store rebuild, failed latch write, and grant/finalize ordering. They are Not Run; no tests/builds were run for classification or trace proposals.

## Gate criteria

| Criterion | Evidence | Status |
|---|---|---|
| Scope and persisted meaning traced to approved sources | DAT-3 and D-138 in SE trace | Met as source evidence |
| App source rule is approved or returned | §11.5 is unapproved; SE asks Brian to decide adoption | **Human decision required** |
| Failed grant-time write has a defined outcome | §11.1 logs and continues; SE identifies potential unrecoverable loss | **Unresolved** |
| Live/replay/rebuild and concurrency verification is measurable | CT-APP-AU-01..05 proposed | Proposed, Not Run |
| Rollback/data compatibility limits are known | Existing boolean field; no schema change proposed, but no journal corpus/release-state inventory | Partial / UNV |
| Process compliance | `.pm/B12-process-compliance-CR45-G2-rereview-2026-12-01.md` | Current full audit records the open Critical `.3.96` process finding; CR-47's own gate decision is properly recorded |

## Open findings

| Finding | Severity | Issue | Required disposition |
|---|---|---|---|
| SE-CR47-01 | Major | App §11.5 source rule is unapproved. | Brian adopts it as controlled contract or returns for another source rule. |
| SE-CR47-02 | Major | Latch write failure can be logged while analysis continues; a crash may lose the only durable record. | Choose a failure contract; do not claim an acknowledged grant is recoverable if it was never durably recorded. |
| SE-CR47-03 | Major | Grant/finalize ordering and concurrency are not yet verified. | Require defined linearization/serialization and test evidence. |
| SE-CR47-04 | Minor | No accepted live/replay/rebuild verification trace exists yet. | Register proposed cases only after G3 decision and approved trace. |

Critical finding `.3.96` remains open under GATE-115. It is unrelated to the CR-47 G3 decision and is not closed by it.

## Options

| Option | Effect | Cost / risk |
|---|---|---|
| **A. Adopt the controlled handoff (PM recommendation)** | Approve a controlled App contract: a successful Training analysis grant must be represented in live and synthesized terminal `GameEnd`; the Store latch remains the durable authority. Define failure behavior so a grant is not acknowledged as durable until the latch is persisted, or specify an equivalent crash-safe mechanism. Require live/replay/rebuild, failed-write and ordering verification. | Best aligns with DAT-3 and D-138 and preserves journal reconstruction. Requires resolving §11.1 failure behavior and possibly a bounded contract refinement before implementation. |
| **B. Return for an alternate source/failure contract** | Keep the requirement and D-138 meaning; have SE/SA propose another App allocation and failure rule, then return for G3. | Adds design time; no implementation starts. |
| **C. Keep “log and continue” and accept possible lost analysis usage** | Retain current failure behavior even though an acknowledged grant may not be represented after a crash/rebuild. | Not recommended; conflicts with the stated DAT-3/D-138 objective and would require an explicit requirement/risk disposition through change control. |

**Decision:** Brian approved Option A. DAT-3 and D-138 establish the stored fact and monotonic semantics. The user-facing grant acknowledgment and Store failure outcome must be unambiguous; the required condition task is recorded as `chess-19w.6`.

## Gate record

| Field | Value |
|---|---|
| Reviewer | Brian Prascher |
| Review date | Pending |
| Human verdict | Option A approved by Brian; decision `chess-a0r.29` |
| Gate status | Resolved by PM after compliance review; this is not finding closure |
| Conditions/actions | SA condition task `chess-19w.6` defines grant acknowledgment/failure/ordering contract and blocks `.19w.3` |
| Next implementation task | `.19w.3`, in progress after `.19w.6` condition acceptance |

Resolving this G3 gate would authorize only the reviewed contract path, not finding closure. Independent review `.19w.4`, SE evidence closeout `.19w.5`, and any later human acceptance remain required; FIND-APP-A-REV-001 stays open until verification and disposition.

## Human decision and gate resolution

Brian approved Option A on 2026-12-01 (decision `chess-a0r.29`). Per the gate condition, the PM created SA task `chess-19w.6` as a blocker of implementation `.19w.3`. The PM resolved G3 gate `chess-d22` after Brian's explicit approval and condition creation. PM has now accepted and closed `.19w.6`; `.19w.3` is in progress. FIND-APP-A-REV-001 remains open until implementation, independent review, trace and evidence are accepted.
