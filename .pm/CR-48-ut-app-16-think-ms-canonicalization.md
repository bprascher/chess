# CR-48 — Define `think_ms` canonicalization in UT-APP-16

**Status:** DRAFT for Brian's review  
**Baseline modified:** B11; proposed local B12 after approval  
**Finding:** `chess-a0r.3.12.23`  
**Authority:** Brian selected Option B for the finding disposition on 2026-12-01. This authorizes this CR draft only.

## Iteration 1 — baseline correction

B11 is now the current baseline after CR-46 approval. This draft now targets B11 and proposes a B12 baseline on approval; no scope or task acceptance changed.

## Problem and proposed delta

UT-APP-16 currently requires exact equality for `record_to_fact(fact_to_record(f, ctx)) == f` for every `Fact`. The journal payload stores `think_ms` as an integer. Encoding `think_ms: None` writes zero, while decoding returns `Some(0)`, so the strict property fails for this counterexample.

Proposed change: explicitly define canonicalization of absent think time to zero (`None` → `Some(0)`) and revise the App SDD's codec contract and UT-APP-16 success criterion to compare against the canonical form. Preserve the existing integer journal representation; do not silently alter the requirement or claim the current strict equality passes.

## Scope and constraints

- Affects App SDD codec semantics, UT-APP-16 wording, verification vectors/evidence, and possibly a small test/helper update.
- Software Engineer classifies the change and authors controlled SDD/design edits; Systems Engineer reviews requirement/verification traceability.
- Preserve existing journal payload format. If compatibility analysis shows a schema or persisted-format change is necessary, stop and return to Brian with a revised CR; that is outside this proposal.
- Do not close the finding or claim strict equality is met until the approved canonicalization property is verified.
- Keep all tasks deferred until CR approval and a local B12 baseline. This finding disposition does not approve SDD changes or implementation.

## Deferred work breakdown

All estimates are planning estimates; tasks remain deferred pending CR approval and B12.

| Item | Owner | Deliverable / acceptance | Estimate | Dependency |
|---|---|---|---:|---|
| `.24.1` Classify codec contract change and define canonical form | Software Engineer | Gate classification; proposed SDD text and formal canonicalization function/property; inspect payload compatibility; no controlled edit. | 60 min | CR approval / B12 |
| `.24.2` Review UT-APP-16 verification trace | Systems Engineer | Review requirement/property wording, method and success criteria; link vectors and RVTM; no controlled baseline edit. | 60 min | `.24.1` |
| Human design gate, if classification requires it | Brian | Review the SDD/design delta at the applicable gate before controlled edits/implementation. | Gate wait | `.24.1`, `.24.2` |
| `.24.3` Apply approved SDD and verification update | Software Engineer | Document `None` → `Some(0)` canonicalization and revise UT-APP-16; retain explicit counterexample and make no journal-format change. | 90 min | `.24.2`, applicable human gate |
| `.24.4` Verify canonical round-trip contract | Software Engineer, fresh Reviewer invocation | Independent review and focused tests show every applicable Fact variant round-trips to its documented canonical form; failures and unverified cases listed. | 90 min | `.24.3` |
| `.24.5` Close trace and prepare acceptance evidence | Systems Engineer | Updated requirement/verification trace and evidence; strict equality claim removed or scoped exactly as approved. | 45 min | `.24.4` |
| Human acceptance gate, if applicable | Brian | Review any gate assigned by classification and decide finding closure after evidence. | Gate wait | `.24.5` |

Planned agent effort: 345 minutes (5.75 hours), excluding human gate wait; estimates reflect a narrow SDD/verification delta with unchanged payload format. Proposed critical path: `.24.1` → `.24.2` → applicable human gate → `.24.3` → `.24.4` → `.24.5` → applicable human gate. Contingency: 15% (52 minutes) for undiscovered canonicalization cases.

## Risks

- If any other field has non-identity encoding semantics, revising only `think_ms` may leave UT-APP-16 inaccurate; reviewer must check the full Fact variant matrix.
- If future code treats absent think time differently from zero, the canonical form may hide meaningful state; verify domain semantics and preserve the distinction in source-level inputs where needed.
- If existing payload compatibility is not preserved, this delta must stop and return for revised change control.

## Options

| Option | Outcome | Cost / risk |
|---|---|---|
| **A. Approve this CR (recommended)** | Baseline B12 and execute the SDD/verification clarification with independent review. | About 5.75 hours estimated work plus gates; keeps existing persisted format and explicitly scopes the property. |
| **B. Return for revision** | Keep all work deferred and request changes to the canonicalization contract or acceptance. | No implementation; adds a planning iteration. |
| **C. Defer/reject** | Leave strict UT-APP-16 unmet and App A acceptance partial. | No immediate effort; the known counterexample remains. |

**Recommendation:** A, medium confidence. The domain already treats missing think time as zero for totals and the payload stores an integer, but the revised property must be checked against the entire fact matrix.

## Decision boundary

Approving Option A here would approve this CR and authorize local B12 baseline recording; it would not pass any later human design gate or close the finding without verification. No commit, push, or remote Beads sync is proposed.

## Approval and B12 record

**Status:** APPROVED by Brian, Option A, 2026-12-01 (America/Chicago); recorded in local B12. This approves the CR delta and work graph. It does not approve SDD edits or implementation, pass any conditional human gate, or close the finding.

Baseline record: `.pm/B12-baseline-record-2026-12-01.md`. The finding remains open pending specialist classification, any required review, implementation, independent verification, and evidence.
