# Process compliance — CR-AppCore-G2 v0.2 baseline B23

**Date:** 2026-12-06 (America/Chicago)  
**Stance:** Monitor / Reviewer  
**Scope:** Approved CR-AppCore-G2 v0.2; local B23 baseline and entry to execution  
**Result:** **VIOLATIONS (0 critical, 0 major, 1 minor)**

| Check | Result | Evidence | Required action |
|---|---|---|---|
| C1 Gate integrity | Pass | Brian's G1 decision `.190.5` is closed PASS WITH CONDITION. G2 plan approval is recorded on `chess-a0r` and `.204`; `chess-8zk` closed after its stated G1 and G2 change-control prerequisites were met. `.204.18` is a separate human ownership/mapping decision after spike `.204.1`, and blocks implementation children `.204.2`–`.204.13`. Final engineering gate `.204.17` remains open. | Do not start code before `.204.18`; do not infer final G2 acceptance from CR approval. |
| C2 Gate evidence | Pass for entry gates; final G2 pending | `.190.5` records G1 condition; exact G2 approval appears on program and CR issues; `chess-8zk` close reason cites both approvals. `.204.17` remains the later human G2 pass/return. | Preserve the separate final G2 human review. |
| C3 Baseline integrity | Pass | `baseline-b22` preserved. Program `baseline_current=B23`; local `baseline-b23` pointer and `.pm/baseline-b23.jsonl` created. `bd diff baseline-b23 HEAD` shows four post-checkpoint execution/clarification changes: closure of `chess-8zk`, closure of the CR parent `.204`, clarification of `.204.1` output path, and the legacy `.3.12.6` record. No issue additions/removals or acceptance/dependency changes after the baseline pointer. | Keep B22 intact; route any later structural plan change through a new CR. |
| C4 Readiness honored | Pass | The first B23 task is read-only `.204.1`; it precedes the ownership decision `.204.18` and all implementation. No G2 source edits have started. | Keep implementation children gated by `.204.18`. |
| C5 Acceptance evidence | Pass for baseline actions | CR `.204` closed with reason citing human approval, B23 pointer/snapshot, and remaining child execution. Gate `chess-8zk` closed with a reason citing the G1 pass and G2 change approval. No implementation task was closed. | Require path/review/test evidence for later task closures. |
| C6 Independence | Pass by plan | `.204.14` is independent SWE review; `.204.15` is fresh SA review; neither has started. | Preserve separate author/reviewer invocations. |
| C7 Traceability | Pass by plan | Approved v0.2 maps Core and protocol scope to DD-APP-01/16, IFP-APP-02/05, SDD §11.10, UT-APP-52/53/54 and CT-APP-39. Legacy findings `.172`–`.175` and `.12.11` remain open for evidence-based closure. | Verify trace links at integration and review. |
| C8 Finding closure | Pass | `.3.141` Critical and `.3.159` Major remain open/out-of-scope. G1 condition retains `.3.159`; no finite shutdown bound is claimed. | Keep both open absent their own disposition. |
| C9 Decisions recorded | Pass | G1 decision `.190.5` and G2 CR approval are recorded in Beads. `.204.18` and `.204.17` remain pending human decisions. | Record their answers verbatim when received. |
| C10 Autonomy | Pass | Phase 3 remains `autonomy:run-to-gate`; B23 tasks inherit this. | Dispatch within the approved sequence. |
| C11 Human-only actions | Pass | PM did not approve G2: Brian's explicit response is recorded. PM closed only the entry gate after its written human prerequisites were satisfied; final G2 gate remains open. | No agent may resolve `.204.17`. |
| C12 Plan hygiene | Pass | `bd lint` on `.204` and `.204.1`–`.204.18`: no warnings (19 issues); `bd dep cycles`: none. | Keep issue acceptance/dependencies current. |
| C13 Claim hygiene | **Minor violation, tracked** | `.3.12.6` and `.3.182` remain B20-origin in-progress assignments to SWE without a recorded heartbeat/lease or confirmed owner. Process finding `.200` remains open. PM recorded churn interventions; no reclaim, reassignment, or status change was made. | Resolve ownership and exact legacy mapping at `.204.18`; preserve all existing work. |
| C14 Artifact currency | Pass | `.pm/CR-AppCore-G2-draft-2026-12-06.md` now says BASELINED B23 and records approval/execution boundary; `.pm/B23-baseline-record-2026-12-06.md` and snapshot exist; program current baseline is B23. | Keep the artifact aligned with any approved CR. |
| C15 Sequence conformance | Pass at entry | No G2 implementation started. Authorized first task is `.204.1`; `.204.18` follows and blocks implementation; reviews and final human gate follow the approved path. | Follow sequence in the B23 record. |
| C16 Duplicated effort | Pass with plan controls | v0.2 separates route groups, sequences shared dispatcher changes (`.204.10` after `.204.9`), maps recovery behavior separately, and uses `.3.184` as a closed prerequisite. | Recheck task overlap after the spike. |

## Checks run

- `bd lint` on `.204` and children `.204.1`–`.204.18`: no warnings, 19 issues.
- `bd dep cycles`: none.
- `bd diff baseline-b23 HEAD`: four execution/clarification changes listed in C3; no structural issue-set changes.
- `bd ready --exclude-type epic`: `.204.1` is the first authorized engineering spike; `.172`–`.175` remain evidence findings and are not selected ahead of the critical-path spike.
- `bd gate list`: `chess-8zk` closed; `chess-n3k` remains open.
- `bd epic status chess-a0r.3`: 152/204 children closed; this includes findings and planning issues and is not a product-completion percentage.
- `git diff --check` on the updated B23 planning artifacts: no whitespace errors.

## Limits

This is process compliance, not engineering verification. The spike and G2 implementation/reviews have not been completed. The local baseline is not remotely synchronized. No Git commit or push was performed. Phase 3 is not complete.

## Post-spike addendum — readiness for decision `.204.18`

- SWE completed `.204.1`; PM independently reviewed the diagnostic/task map, estimate ranges, dirty-worktree caveat, and evidence output. The durable compiler output hash matches the captured normal and test-support outputs. `.204.1` is closed with an evidence-bearing reason.
- `.204.18` is now open and unblocked by `.204.1`. Its acceptance requires Brian to resolve ownership and exact mapping before implementation.
- `.204.2`–`.204.13` remain blocked by `.204.18`; no G2 implementation has started. Existing B20 assignments `.3.12.6` and `.3.182` remain unchanged and unconfirmed; process finding `.200` remains open.
- Current `bd dep cycles`: none. Targeted `bd lint` on `.204.1` and `.204.18`: no warnings. Current `bd diff baseline-b23 HEAD`: five expected issue updates (entry gate closure, CR closure, spike closure, legacy claim record, and the ownership-decision record); no issue-set or acceptance/dependency edits after baseline. Current Phase 3 count is 152/204; this is not a product-completion percentage.
- Estimate ranges from the spike remain advisory; no B23 estimate fields changed. Any adopted estimate change beyond approved contingency requires a new CR.
- Human decision package: `.pm/CR-AppCore-G2-ownership-decision-2026-12-06.md`. Final G2 gate `.204.17` remains pending after implementation/reviews.


## Post-decision addendum — `.204.18` option 1 and implementation entry

- Brian chose option 1 on 2026-12-06 (America/Chicago), confirming inactive B20 assignments and approving the exact mapping. Decision `.3.204.18` is closed with this record; the ownership package now reflects the decision.
- Legacy issues `.3.12.6`, `.3.182`, and `.3.183` are superseded to B23 successors. The confirmed inactive assignees on `.3.12.6` and `.3.182` were cleared after the decision; pre-existing worktree changes were preserved and reviewed against G1 evidence. `.3.200` is closed with the reconciliation evidence.
- `.3.204.2` has all listed dependencies closed (`.204`, `.204.1`, `.204.18`), is B23, has `agent:software-engineer`, acceptance criteria, and a 180-minute estimate. It is the next implementation task under `autonomy:run-to-gate`; no separate human gate remains before it. Final G2 gate `.204.17` remains mandatory.
- The prior verification found no dependency cycles. Current baseline metadata: program `baseline_current=B23`; B23 remains local only.
- The current queue includes `.204.2`, `.204.3`, and `.204.4` as ready tasks; `.204.2` is selected first because it verifies factory/test-support seams used by the subsequent Core implementation.

### Limits

This addendum records process state and dispatch readiness; it does not verify implementation quality. No Git commit, push, or remote Dolt sync was performed. `.3.141` Critical and `.3.159` Major remain open.

- Dispatch record: `.3.204.2` was claimed and moved to `in_progress` after a self-contained PM work order was added as a Beads comment. SWE agent `/root/b23_engine_factory` owns the bounded implementation/evidence files; `dispatch_n=1`. Acceptance remains exactly as baselined. No other B23 task was dispatched concurrently.

## Implementation dispatch and completion update

- `.3.204.2` is closed after PM independent verification of `.pm/CR-AppCore-G2-work/engine-factory-evidence.md`, 115 passing supported App unit tests, formatting, and whitespace checks. Its 113 dead-code diagnostics are tracked as described in the evidence and must be reevaluated at `.204.13`; no suppressions or public visibility widening were used.
- Churn check for `.204.2`: no repeated returns, no-op resubmission, or scope drift found. PM corrected the initial file ownership boundary after SWE inspection identified `gateway.rs`, the worker test module explicitly covered by the accepted SDD FakeEngine condition, and the crate-private `seams.rs` placement. A two-line worker bound removal and its compile-only rationale were approved and recorded in Beads. No acceptance, dependency, or baseline scope changed.
- `.3.204.3` is now claimed/in progress under `autonomy:run-to-gate` with a self-contained work order in its Beads comments; only the SWE owns this implementation work. `.204.4` remains ready but undispatched to preserve serialized changes.

## 2026-12-07 interface change-control addendum

- SA review found an actual contract inconsistency: §11.10.1 defines typed `StoreUnavailable.cause` and `BackupFailed.cause` variant sets without Rust type names; IFP-APP-06 calls the root `pub use` list exact and omits cause types. No implementation guessed at the public names.
- PM prepared proposed CR `.3.205`, human decision `.3.205.1`, and deferred SA task `.3.205.2`, with impact package `.pm/CR-AppCore-G2-interface-delta-2026-12-07.md`. No B23 acceptance, SDD, export list, or dependencies have changed pending Brian. `.3.204.3` is blocked/unassigned before source edits.
- `.3.204.4` is dispatched independently to SWE because it is ready and has no dependency on `.204.3`; it must not alter the unresolved public error contract. Only one implementation task is active.
- Churn check: `.204.3` is not an agent stall or rework loop; the hold is an evidence-backed public-interface gap requiring human change approval. `.204.4` is newly dispatched. No repeated output or duplicate work found.
