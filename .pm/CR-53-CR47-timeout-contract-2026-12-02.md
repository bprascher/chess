# CR-53 — CR-47 unknown-outcome timeout contract

**Status:** Draft; B14 proposed delta. Approval gate `chess-273`; issue `chess-a0r.3.108`. No work in this draft has been dispatched.

## Why a decision is needed

The approved CR-47 behavior requires a bounded non-success if the actor does not acknowledge a grant. The current wait has no reply deadline, and a Store operation may commit after the caller stops waiting. Candidate A in `.pm/CR-47-timeout-design-options-2026-12-02.md` proposes a public unknown-outcome response and an eight-second budget. Independent SA and SE reviews both returned that proposal for rework: the public error and older-client handling are not specified, the eight-second number has no approved or measured basis, and bounded retry, late commit, terminal ordering and actor-stall handling need a testable contract. See `.pm/CR-47-timeout-independent-SA-review-2026-12-02.md` and `.pm/CR-47-timeout-independent-SE-review-2026-12-02.md`.

## Options

| Option | Outcome |
|---|---|
| **A — authorize bounded requirements/design work (recommended)** | Baseline the three deferred tasks below, then return an independently reviewed, concrete public-contract proposal for any required G2 decision. The eight-second estimate is not approved. |
| B — defer | Leave finding `chess-19w.7` open and postpone the contract work. |
| C — seek a private-only alternative | Direct the specialists to evaluate an existing accurate error mapping first; if none exists, return with a new decision. This may avoid a new public error but could add another review cycle. |

## Proposed tasks

| Issue | Owner | Deliverable | Estimate | Dependency |
|---|---|---|---:|---|
| `chess-a0r.3.108.1` | Systems Engineer | `.pm/CR-53-timeout-requirements.md`: measurable budget basis, user outcome, retry and verification | 90 min | Approval and baseline |
| `chess-a0r.3.108.2` | System Architect | `.pm/CR-53-timeout-architecture.md`: error encoding, frontend fallback, timing, cancellation and late-commit ordering | 150 min | `.108.1` |
| `chess-a0r.3.108.3` | Independent System Architect | `.pm/CR-53-independent-review.md`: disposition of prior findings and feasibility verdict | 90 min | `.108.2` |

Total estimate and critical path: **330 minutes (5.5 hours)**. This is a planning estimate based on the bounded task sizes, with no contingency. A separate SE review may be required if the resulting requirement change is substantive; it is not assumed complete by the SA review.

## Boundaries

Approval of Option A authorizes design and review only. It does not approve eight seconds, select a public error, accept an actor-availability risk, pass G2/G3, authorize implementation, or change a journal format. Any new public contract and any additional plan scope return for the required human decision. No Git commit, push or remote sync is authorized. Existing CR-48, CR-51 and CR-52 decisions remain separate.

**Decision requested:** Choose A, B or C. Recommendation: A, because it turns the two independent reviews into a concrete contract and preserves the human G2 decision for the resulting public semantics.
