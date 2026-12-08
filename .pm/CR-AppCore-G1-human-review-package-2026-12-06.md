# Human G1 review package — App Core private shutdown slice

**Decision issue:** `chess-a0r.3.190.5`  
**Change request:** `chess-a0r.3.190`, CR-AppCore-G1 v0.1  
**Baseline:** B22 (modifies B21)  
**Date:** 2026-12-06  
**Human decision:** PASS WITH CONDITION, Brian, 2026-12-06; recorded at `.190.5`.

## Decision requested

Brian: **pass this private App Core G1 slice with the SA condition below, or return it for rework?** The PM recommendation is **pass with condition** because the private shutdown correction and its tests pass independent SWE and SA review. A pass applies only to this slice; it does not complete Phase 3, accept unrelated findings, approve public Core/G2, or release the hold on `chess-a0r.3.12.6`.

Condition: retain the documented liveness limit. If a session actor or Store operation stalls permanently, orderly shutdown may remain blocked indefinitely; this work does not claim a finite shutdown bound. Keep `chess-a0r.3.159` open and do not treat this G1 decision as acceptance of that risk.

## Scope and exclusions

The approved work is the private `chess-app` shutdown and recovery correction in the current worktree. It covers tests for mutations M3/M6/M7/M8 and the failing-suspension recovery case. No public Core, `ServerStopping`, protocol, dependency edge, stored format, deployment decision, or production-wiring change is authorized by this package.

Public Core/G2 work remains held by `chess-8zk`. Even after a G1 pass, that gate stays open until a separate G2 change request is approved. `chess-a0r.3.182` remains outside B22 and is not authorized for re-dispatch.

## Review and verification evidence

| Criterion | Evidence | Status |
|---|---|---|
| Mutation regressions M3/M6/M7/M8 | [Test evidence](CR-AppCore-G1-test-evidence-2026-12-06.md) records each controlled mutation failing its mapped test. After SWE finding FIND-REV-APP-CORE-01, M8 now awaits and asserts cancellation before releasing the readiness gate; the direct-await mutant failed again. | Pass |
| Failing suspension | The regression asserts the failure report, actor and Store release, successful journal resume, and absence of a Shutdown record. | Pass |
| Supported profile | PM reran `cargo test --offline -p chess-app --lib --features test-support` during this resume: **114 passed, 0 failed, 0 ignored** (6.30 s). The focused corrected M8 test also passed 1/1 in the prior verification run. | Pass |
| SWE independent review | [Independent SWE report](CR-AppCore-G1-independent-review-2026-12-06.md), fresh reviewer invocation; verdict **APPROVE** for software-review evidence only. M8 ordering finding is fixed and independently verified. | Pass |
| SA G1 desk review | [SA desk review](CR-AppCore-G1-SA-desk-review-2026-12-06.md), fresh reviewer invocation; recommendation **PASS WITH CONDITIONS**. DD-APP-01, SEQ-APP-07, IFP-APP-05, and prior conditions C2/C3/C5 are assessed. | Pass with condition |
| Scope and whitespace | Only the three private App Core source files are in the scoped code diff; `git diff --check` passed. No public interface, dependency, storage, or deployment decision changed. | Pass |

## SA condition and residual limitations

The SA reviewer found orderly shutdown still depends on actor and Store operations completing. If the Store writer is permanently stalled, shutdown can remain open indefinitely. The related Major finding `chess-a0r.3.159` remains open; this package does not accept it, close it, or claim a timeout guarantee.

The Phase 3 Critical finding `chess-a0r.3.141` about engine-time assumptions and the 25-second analysis limit is also open and outside this change. This G1 decision does not disposition that finding. The program still has other open findings; a scoped G1 pass is not Phase 3 acceptance or release approval.

## Open tracker state

| ID | Status / severity | Relevance and disposition |
|---|---|---|
| `chess-a0r.3.159` | Open, Major | Store stall may hold shutdown open. Preserve as an open follow-up; no bounded-shutdown claim. |
| `chess-a0r.3.141` | Open, Critical | Engine-time contract issue outside this G1 slice; this gate neither accepts nor closes it. |
| `chess-a0r.3.200` | Open, Minor process finding | Legacy B20 tasks `.3.12.6` and `.3.182` have stale in-progress status without lease/heartbeat. Reconcile after the human gate and applicable change control; do not re-dispatch `.3.182`. |
| `chess-a0r.3.188.3` / `.188.4` | Closed after independent review | The carried B22 glossary and requirements cleanup tasks are complete. The final review found TUI/WAL/FIDE first-use expansions in the current architecture, and the `[Rreg]` link now targets the register. |

The resolved findings `.198` (M8 test ordering), `.199` (broken requirements anchor), `.201` (GLO-R1, satisfied by current first-use expansions), `.202` (stale review status), and `.203` (register navigation) are closed with evidence. Requirements findings `.196`/`.197` are also closed after independent review. The current B22 G1 slice has no open software-review finding.

## Process compliance

Full pre-gate process check: [Process compliance report](CR-AppCore-G1-process-compliance-2026-12-06.md). Result: **0 Critical, 0 Major, 1 Minor process violation**, with stale legacy claims tracked in `.200`. The check found no dependency cycles; targeted Beads lint passed for the 15 reviewed B22, decision, and finding records. Full repository lint still reports 36 legacy issues / 42 warnings outside the B22 execution set.

## Progress and effort

- B22 App Core sequence: `.190.1`–`.190.4` are closed; `.190.5` awaits Brian.
- Carried documentation work `.188.3` and `.188.4` is complete.
- Phase 3 tracker currently shows 150 of 204 child issues closed (`bd epic status chess-a0r.3`, checked 2026-12-06). This raw count includes findings, decisions, the deferred G2 CR and its planning children, and other records; it is not a product-completion percentage and should not be compared to earlier denominators as product progress.
- The approved G1 plan estimate was 420 minutes nominal plus 105 minutes contingency. Carried `.188.3` and `.188.4` have no estimates recorded, so there is no complete B22 or Phase 3 effort projection. Actual labor time is not tracked.
- No Git commit, Git push, or remote Dolt sync was performed.

**Human decision recorded:** Brian said, “I approve the G1 review of .190.5”. The decision is recorded at `.190.5` as **PASS WITH CONDITION**: retain the SA liveness limit, make no finite shutdown-bound claim, and keep `.3.159` open. This passes only the private App Core G1 slice. `chess-8zk` remains open because separate G2 change control is not yet approved; no public Core work is authorized.
