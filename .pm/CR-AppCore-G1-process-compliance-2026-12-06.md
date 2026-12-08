# Process compliance — App Core G1 gate

Date: 2026-12-06  
Scope: B22 App Core private shutdown G1 review, before human decision  
Result: **VIOLATIONS (0 critical, 0 major, 1 minor)**

| Check | Result | Evidence | Required action |
|---|---|---|---|
| C1 Gate integrity | Pass for this decision | Gates `chess-8zk` and `chess-n3k` remain open. No later-phase task was dispatched or closed by this work. `.3.12.6` and `.3.182` were already in progress before B22; no work was re-dispatched to them. | Keep `chess-8zk` open until G1 is explicitly passed and a separate G2 change request is approved. |
| C2 Gate evidence | Pass / pending | No gate was resolved in this work. The current G1 package is linked to `.190.5` and `chess-8zk`; the human decision remains pending. | Record the human's exact pass/return and conditions after response. |
| C3 Baseline integrity | Pass with recorded execution delta | Latest `bd diff baseline-b22 HEAD` shows seven added records: findings `.198`/`.199`/`.200`/`.201`/`.202`/`.203` and human approval decision `.30`. Eleven modified issues are execution status/finding closures and the `.190.5` package link. No B22 task scope or acceptance criteria were expanded. | Preserve the B22 baseline; any product-scope change requires a new approved CR. |
| C4 Readiness honored | N/A | No readiness NOT-READY verdict was issued in this G1 sequence. | None. |
| C5 Acceptance evidence | Pass for closed B22 execution tasks | `.190.1` cites the test evidence and independently verified M8 correction; `.190.2` cites the SWE report; `.190.3` cites the SA desk report; `.188.3`/`.188.4` cite independent review and fix evidence. Targeted lint passes for the fifteen reviewed B22/decision/finding records. `.190.4` is closed after the package artifact was linked. | `.190.5` remains human-only. |
| C6 Independence | Pass | Implementation author, fresh SWE reviewer, and fresh SA reviewer are separate invocations. The M8 finding was independently verified before closure. | None. |
| C7 Traceability | Pass for G1 scope | The SWE and SA reports map tests and source ordering to DD-APP-01, SEQ-APP-07, IFP-APP-05, and C2/C3/C5. Mutation and suspension evidence is linked from `.190.1`. | Do not infer public Core or production-wiring acceptance. |
| C8 Finding closure | Pass | `.198`, `.199`, `.201`, `.202`, `.203`, `.196`, and `.197` were closed with evidence. Open findings remain open, including `.3.141` (Critical) and `.3.159` (Major). | Keep out-of-scope findings visible and unresolved; this G1 decision does not accept them. |
| C9 Decision records | Pass | B22 approval is recorded as closed decision `.30`, with Brian's words and scope interpretation. The G1 decision remains pending at `.190.5`. | Record the G1 outcome after Brian responds. |
| C10 Autonomy | Pass | B22 uses `autonomy:run-to-gate`; the approved work proceeded to the human gate. No further approval was inferred. | None. |
| C11 Human-only action | Pass | Both gates remain open; no agent passed a gate or accepted a risk. | Await Brian's decision. |
| C12 Plan hygiene | Pass with baseline qualification | `bd dep cycles` reports none. Targeted `bd lint` reports no template warnings for the fifteen checked records. Full lint reports 36 legacy issues/42 warnings outside the B22 execution set. The carried tasks `.188.3` and `.188.4` had no estimates recorded in the approved B22 record; no total-effort projection is claimed. | Keep the qualification visible; do not invent estimates or alter the baseline. |
| C13 Claim hygiene | **Minor violation** | Legacy issues `.3.12.6` and `.3.182` remain `in_progress`, assigned to SWE, but have no heartbeat or lease. They started before B22. The resume handoff says not to reclaim or change them without confirming ownership; `.3.182` is excluded from B22. | Follow-up `.200` records post-gate ownership/status reconciliation. Do not re-dispatch `.3.182` without a separate approved CR. |
| C14 Artifact currency | Pass | CR-AppCore-G1 v0.1 and B22 baseline record state B22; program and Phase 3 metadata both identify `baseline_current=B22`. | None. |
| C15 Sequence conformance | Pass | `.190.1` → `.190.2` → `.190.3` → `.190.4` follows the approved critical path; `.190.5` awaits the human. | None. |
| C16 Duplicate effort | Pass for current B22 scope | `bd find-duplicates` reports broad similarity candidates, but none among the current G1 work items represents duplicate scope. | Continue to review duplicate suggestions during later phase planning. |

## Gate-relevant engineering findings

- **Critical, open, outside this G1 scope:** `chess-a0r.3.141` (FIND-CR53-RR-01), engine-time assumptions behind the 25-second analysis limit. It remains open and is neither accepted nor closed by this package.
- **Major, open, related liveness limit:** `chess-a0r.3.159` (FIND-DB-05), a stuck Store writer may hold Store close and session shutdown open. The SA condition preserves this limit; no finite shutdown bound is claimed.
- **Minor process follow-up:** `chess-a0r.3.200`, stale pre-B22 work claims.
- **Resolved glossary observation:** `chess-a0r.3.201` (GLO-R1) was closed after independent review confirmed that TUI, WAL, and FIDE are expanded at first occurrence in the current architecture; no scope change or new architecture edit was required.

## Checks run

- `bd gate list --all`: `chess-8zk` and `chess-n3k` open; no gate was resolved.
- `bd diff baseline-b22 HEAD`: execution/finding/decision changes listed in C3; no product-scope expansion.
- `bd dep cycles`: no dependency cycles.
- Targeted `bd lint` on fifteen current B22/decision/finding records: no template warnings.
- Full `bd lint`: 36 legacy issues, 42 warnings, all outside the targeted B22 task set.
- Targeted source `git diff --check`: passed.

This report evaluates process compliance only. It does not approve the G1 change, accept any project risk, resolve a gate, or declare Phase 3 complete.

## Post-report human decision record

Brian passed the G1 review on 2026-12-06 with the SA liveness condition; the decision is recorded at `.190.5`. `.159` remains open, and no finite shutdown bound is claimed. `.180` was closed from the verified mutation and suspension evidence. The separate `chess-8zk` gate remains open pending separate G2 change-control approval. This addendum records the decision; it does not change the pre-gate compliance result above.
