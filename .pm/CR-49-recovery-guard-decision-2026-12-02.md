# CR-49 recovery guard — proposed next step

**Status:** Decision draft, 2026-12-02. Baseline B14. No gate decision or authorization is implied.

## Problem

Two independent reviews found that the current controlled design does not establish how every recovery entry point checks a pending or invalid marker while retaining the root lock through file mutation. `RestoreService::restore` can be called independently, so a marker check followed by releasing the lock could race with marker publication. The existing-error guard is a proposal, not demonstrated behavior. Architecture findings FND-CR49-R01/R04 and SE finding SE-CR49-01 remain open. See `.pm/CR-49-independent-architecture-review-2026-12-02.md` pass 2 and `.pm/CR-49-independent-SE-review-2026-12-02.md`.

## Options

| Option | Proposed action | Consequence |
|---|---|---|
| A — bounded design investigation | Author a source-backed inventory of every current and planned recovery entry, lock ownership and lifetime, marker check, mutation and error conversion; specify a complete guard contract, then independently review architecture and requirements/verification trace. Bring interface or schema changes back for explicit approval if needed. | Recommended. Directly resolves the evidence gap before deciding implementation details. Estimate 4–7 agent hours, including separate reviews; preliminary estimate based on one architecture pass and two focused reviews, not a commitment. |
| B — defer | Leave the findings open and defer CR-45 recovery alignment until the investigation is authorized. | No additional work; the recovery guard remains unspecified. |
| C — select a different recovery approach | Request an alternatives analysis that may change the approved recovery path, then review a new change request. | May simplify the guard but requires a broader trade study and a new human decision; effort cannot yet be estimated reliably. |

## Proposed scope for Option A

1. System Architect inventories current and planned recovery entry points, identifies the precise lock acquisition/release points, marker checks, operations, error conversions and concurrency cases, and proposes a contract consistent with the approved L1/D1 decisions.
2. Systems Engineer updates the DAT-8 trace and planned verification matrix to cover those paths; corrects stale allocation wording and identifies the owner of provisional test ID registration.
3. Fresh independent SA and SE reviewer invocations check the proposed contract and trace against source, recorded decisions and risks. Findings remain open until evidence supports their disposition.

This is a proposed scope, not a baselined work order. It does not authorize code, tests, gate passage, a new public interface, schema change, risk acceptance, Git commit, push or remote synchronization. The approved power-loss, supported-volume and root-lock risks remain open; pre-marker risk `.22.14` remains open without acceptance. If the investigation shows a new interface is required, prepare a separate controlled decision before adopting it.

## Deferred work breakdown

CR-52 `chess-a0r.3.107` is a draft against B14. The four tasks are deferred behind human gate `chess-kqz`; no task is dispatched. Estimates are planning estimates based on the previous review cycle.

| Issue | Owner | Deliverable | Estimate | Dependency |
|---|---|---|---:|---|
| `.107.1` | System Architect | `.pm/CR-52-recovery-guard-architecture.md`: entry inventory, retained lock, marker checks and errors | 120 min | Approval and baseline |
| `.107.2` | Systems Engineer | `.pm/CR-52-DAT8-trace.md`: verification, concurrency and ID registration | 75 min | `.107.1` |
| `.107.3` | Independent System Architect | `.pm/CR-52-independent-SA-review.md` | 90 min | `.107.2` |
| `.107.4` | Independent Systems Engineer | `.pm/CR-52-independent-SE-review.md` | 75 min | `.107.2` |

Total is 360 minutes (6 hours); the critical path is 285 minutes through `.107.3`. Independent reviews may run in parallel. No contingency is included. These estimates replace the preliminary 4–7 hour range above.

## Decision requested

Choose A, B or C. If A is selected, PM will record the approved scope in a local baseline before dispatch. CR-51 is a separate pending decision concerning GATE-115 first-run journal recovery.
