# CR-47 — Preserve the accumulated `analysis_used` latch in `GameEnd`

**Status:** DRAFT for Brian's review  
**Baseline modified:** B11; proposed local B12 after approval  
**Finding:** `chess-a0r.3.12.10`  
**Authority:** Brian selected Option A for the finding disposition on 2026-12-01. This authorizes this CR draft only.

## Iteration 1 — baseline correction

B11 is now the current baseline after CR-46 approval. This draft now targets B11 and proposes a B12 baseline on approval; no scope or task acceptance changed.

## Problem and proposed delta

The EngineGateway sets a Store-backed `analysis_used` latch when analysis is granted, and Store finalization ORs its existing latch with the request. App live terminal persistence and replay terminal finalization currently pass `false` into `GameEnd`, so the journal fact can disagree with the accumulated Store value and journal-driven reconstruction may lose the fact. The independent review records this as FIND-APP-A-REV-001.

Proposed change: define the approved App contract for the accumulated latch, carry its value into both live and replay `GameEnd` finalization, update the App SDD and traceability, and add verification that journal and Store state agree after live play and replay/rebuild. Preserve the Store latch semantics approved in `chess-a0r.3.52`.

## Scope and constraints

- Affects App `GameEnd` construction in live and replay paths, App SDD, requirement/verification trace, and focused App tests/evidence.
- Software Engineer first classifies the design gate and proposes the detailed change. Systems Engineer checks requirement wording, allocation, and verification trace.
- The approved App SDD note is not established by the current package; reconcile its authority before implementation.
- Do not change the Store latch contract. Do not infer G1/G2/G3 in this PM plan. Any required human design or stored-state gate remains blocking.
- Keep the finding and CR tasks open/deferred until the CR is approved and a local B12 baseline is recorded. No implementation is authorized by the finding disposition.

## Deferred work breakdown

All estimates are planning estimates; tasks remain deferred pending CR approval and B12.

| Item | Owner | Deliverable / acceptance | Estimate | Dependency |
|---|---|---|---:|---|
| `.23.1` Classify App latch change and define design delta | Software Engineer | Gate classification, live/replay data-flow design, compatibility and failure analysis, required design/review gates; no code or controlled SDD edit. | 90 min | CR approval / B12 |
| `.23.2` Reconcile requirement and verification trace | Systems Engineer | Authority review of the App `analysis_used` contract; proposed requirement/SDD trace and verification IDs with methods and success criteria; no controlled baseline edit. | 90 min | `.23.1` |
| Human design gate, if classification requires it | Brian | Review approved design package at the assigned gate before implementation. | Gate wait | `.23.1`, `.23.2` |
| `.23.3` Implement approved live/replay latch handoff | Software Engineer | Live and replay `GameEnd` contain the accumulated latch; focused tests demonstrate journal/Store agreement and no regression to Store OR semantics. | 240 min | `.23.2`, applicable human gate |
| `.23.4` Independently review and verify the change | Software Engineer, fresh Reviewer invocation | Review live/replay parity, persisted-journal compatibility, test coverage, and residual risks; no author self-approval. | 120 min | `.23.3` |
| `.23.5` Close trace and prepare acceptance evidence | Systems Engineer | RVTM/evidence updated against approved contract; unresolved gaps and residual risks stated. | 60 min | `.23.4` |
| Human stored-state/acceptance gate, if applicable | Brian | Decide acceptance of persisted `GameEnd` behavior and any residual risk. | Gate wait | `.23.5` |

Planned agent effort: 600 minutes (10 hours), excluding human gate wait; estimates reflect one App data-flow/design pass, targeted requirement trace, implementation, independent review, and verification closeout. Re-estimate after classification. Proposed critical path: `.23.1` → `.23.2` → applicable human gate → `.23.3` → `.23.4` → `.23.5` → applicable human gate. Contingency: 20% (120 minutes) for replay-state and persisted-journal edge cases.

## Risks

- If the App SDD note does not represent an approved requirement, implementation could encode an unapproved contract; SE must establish authority before the implementation task.
- If replay and live finalization calculate the latch from different sources, journals may continue to diverge from Store state; require parity cases for both paths.
- The `GameEnd` record is persisted data; compatibility and recovery effects must be explicitly assessed before gate classification is accepted.

## Options

| Option | Outcome | Cost / risk |
|---|---|---|
| **A. Approve this CR (recommended)** | Baseline the deferred delta as B12, perform classification and trace work, then implement only after required gates. | Adds about 10 hours estimated work plus gates; resolves the replay/rebuild information loss if evidence passes. |
| **B. Return for revision** | Keep the delta deferred and request specific changes to scope or acceptance. | No implementation; adds a planning iteration. |
| **C. Defer/reject** | Leave the finding open and App A acceptance blocked on the latch mismatch. | No immediate effort, but reconstruction remains incomplete. |

**Recommendation:** A, medium confidence. The current Store behavior already preserves the latch, while App live/replay terminal records pass false. The approved contract source and persisted behavior still need specialist review.

## Decision boundary

Approving Option A here would approve this CR and authorize local B12 baseline recording; it would not pass any later human design gate or accept the final implementation. No commit, push, or remote Beads sync is proposed.

## Approval and B12 record

**Status:** APPROVED by Brian, Option A, 2026-12-01 (America/Chicago); recorded in local B12. This approves the CR delta and work graph. It does not approve SDD edits or implementation, pass any conditional human gate, or close the finding.

Baseline record: `.pm/B12-baseline-record-2026-12-01.md`. The finding remains open pending specialist classification, any required review, implementation, independent review, and evidence.

## G3 decision record

Brian approved CR-47 G3 Option A on 2026-12-01 (decision `chess-a0r.29`). Gate `chess-d22` is resolved with SA condition task `chess-19w.6` blocking implementation `.19w.3`; the finding remains open.
