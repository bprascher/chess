# CR-51 — Close GATE-115 first-run recovery ordering gap

**Status:** DRAFT — not approved or baselined  
**Proposed issue:** `chess-a0r.3.106`  
**B14 source baseline:** B14  
**Approval gate:** `chess-bxr`  
**Date:** 2026-12-02

## Decision requested

Approve CR-51 Option A to baseline three bounded, no-code requirements/design/review tasks locally as B15. This authorizes only the listed work; it does not pass GATE-115 G2/G3, accept findings or risks, or authorize implementation.

## What changed in the evidence

CR-50 authorized one Store feasibility refinement and an independent review. The first review returned six findings. The architect corrected the same B14 artifact, and a fresh second review found most of those gaps resolved or explicitly constrained. One major sequence gap remains: with no semantic intent yet, the proposed Store path falls through to generic recovery. Current `Store::open` runs `journal::recover::startup` before returning, and App semantic replay occurs afterward. The initial semantic-invalid journal can therefore be reconciled before App detects the invalid fact. The second review records this as `F-115-R2-01` and returns the architecture for rework.

Evidence: `.pm/GATE-115-independent-architecture-review-2026-12-02.md` Pass 2; `.pm/GATE-115-compatibility-architecture-v0.3.md` §3; `crates/chess-store/src/store.rs:175-179`; `crates/chess-store/src/journal/recover.rs:1184-1216`; `crates/chess-app/src/resume.rs:53-70`.

The review also requires a lock-release/restart interleaving case and leaves the DAT-7 recovered-count/UI convention as a controlled-interface condition. The v0.3 proposal identifies a future controlled Store capability-version migration and target-specific power-loss evidence as prerequisites; CR-51 does not authorize those implementations or release claims.

## Proposed delta

| Issue | Owner / stance | Deliverable | Estimate | Dependency |
|---|---|---|---:|---|
| `chess-a0r.3.106.1` | Systems Engineer / Engineer | Amend DAT-7 first-open ordering, physical recovery separation, count semantics and user outcome; update trace/RVTM delta | 90 min | CR-51 approval and B15 baseline |
| `chess-a0r.3.106.2` | System Architect / Engineer | Controlled Store/App startup design that prevents generic projection application before semantic validation; define entry modes, ownership, lock order/retry, failure states and trace | 150 min | `.106.1` |
| `chess-a0r.3.106.3` | System Architect / independent Reviewer | Fresh source-based review of controlled requirement/design corrections; disposition findings and verdict | 75 min | `.106.2` |

**Total estimate:** 315 minutes (5.25 hours), estimate only. Critical path is SE requirement amendment → SA design → independent review. No implementation or tests are included. After these deliverables, PM will run full process compliance and prepare the human GATE-115 G2/G3 package; the human retains all gate authority.

## Options

| Option | Effect | Cost / risk |
|---|---|---|
| **A. Approve CR-51 (recommended)** | Record a local B15 baseline and complete the requirements/design correction plus independent review before preparing GATE-115 for human review. | Adds 5.25 estimated agent hours. Preserves the approved engineering sequence and directly addresses `F-115-R2-01`. |
| **B. Defer CR-51** | Leave all three tasks deferred and keep the current GATE-115 materials unchanged. | No added work; the first-run ordering gap remains unresolved and the package cannot support the intended G2 decision. |

**Recommendation:** Option A. The unresolved behavior occurs on the first recovery attempt, before the intent-based restart protocol can protect it. A requirements/design correction is needed before a human G2/G3 decision can be based on the proposal.

## Scope and controls

- CR-51 modifies B14 only after explicit approval and local B15 baseline recording.
- No code, tests, implementation, remote sync, Git commit/push, human gate passage, or risk acceptance is authorized.
- The approved CR-46 legacy behavior, CR-50 results and original review findings remain preserved.
- `chess-a0r.3.96` remains open; no retroactive approval is claimed. Corrective acceptance `chess-26s` remains a later human gate after its defined evidence sequence.
- GATE-115 human G2 gate `chess-ama` and the separate G3 disposition remain unresolved.

## Tracker state

All proposed tasks are `deferred`; dependency order is `.106.1 → .106.2 → .106.3`. Human approval gate `chess-bxr` blocks the first task. No task is dispatched under this draft.

**Approval request:** Reply “Approve CR-51 Option A” to authorize local B15 baselining of this exact scope, or choose Option B to defer it.
