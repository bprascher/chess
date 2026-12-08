# Process compliance — CR-AppCore-G2 v0.2 approval

**Date:** 2026-12-06 (client date)  
**Stance:** Monitor / Reviewer  
**Scope:** B22 to proposed B23 App Core G2 change; pre-approval review  
**Result:** **VIOLATIONS (0 critical, 0 major, 1 minor)**

| Check | Result | Evidence | Required action |
|---|---|---|---|
| C1 Gate integrity | Pass | G1 decision `.190.5` is closed by Brian's pass. `chess-8zk` stays open because G2 change control is not approved. All `.204.1`–`.204.18` tasks remain deferred; no G2 implementation has started. G-5 `chess-n3k` remains open, unchanged. | Keep all G2 tasks deferred until the named plan version is approved and B23 recorded. |
| C2 Gate evidence | Pass for G1; pending for G2 | G1 package `.pm/CR-AppCore-G1-human-review-package-2026-12-06.md` records PASS WITH CONDITION; exact user decision is on `.190.5`. Condition: `.3.159` remains open and no finite shutdown bound is claimed. `chess-8zk` comment says separate G2 CR is still required. | Obtain explicit approval of CR-AppCore-G2 v0.2 before baseline/dispatch. |
| C3 Baseline integrity | Pass with draft qualification | Current baseline is B22. `bd diff baseline-b22 HEAD` shows the B22 execution/finding decisions plus draft CR `.204` and deferred children; no B23 pointer or B22 acceptance/dependency changes. `.3.180` was closed from B22 test/review evidence after G1 pass. | Keep the v0.2 delta deferred. On approval, create B23 from the exact proposed issue set and preserve B22. |
| C4 Readiness honored | Pass | G1 approved private scope; G2 spike precedes G2 implementation and requires fresh diagnostic mapping. No NOT-READY finding is bypassed. | Do not dispatch implementation before `.204.1` and human decision `.204.18`. |
| C5 Acceptance evidence | Pass for completed G1 work | `.190.1`–`.190.4`, `.190.5`, `.3.180`, `.188.3`, `.188.4` have evidence-bearing close reasons or human decision; G1 test report records mutations and 114-test run. | No G2 task is closed or claimed complete. |
| C6 Independence | Pass | G1 author, independent SWE reviewer `.190.2`, SA review `.190.3`, and PM package `.190.4` are separate. Draft G2 review tasks `.204.14` and `.204.15` are assigned to independent reviewer roles and have not started. | Preserve fresh reviewer invocations for G2. |
| C7 Traceability | Pass for proposed scope | `.204` artifact references DD-APP-01/16, IFP-APP-02/05, SDD §11.10, UT-APP-52/53/54, CT-APP-39; it maps legacy findings `.172`–`.175` and `.12.11` to evidence-based closure. | Require trace/evidence at G2 integration and review. |
| C8 Finding closure | Pass | G1 finding `.3.180` closed with test and independent review evidence. `.3.141` Critical and `.3.159` Major remain open; `.159` is explicitly not accepted by G1/G2. | Keep both out of scope and open; do not claim Phase 3 exit. |
| C9 Decisions recorded | Pass for G1 / pending G2 | CR-G1/B22 approval `.30` and G1 pass `.190.5` are recorded. CR-G2 v0.2 has no approval. | Record any G2 answer on `.204` and baseline only on explicit v0.2 approval. |
| C10 Autonomy | Pass | Phase remains `autonomy:run-to-gate`; all proposed G2 work is deferred. | Human review/decision gates remain controlling. |
| C11 Human-only actions | Pass | Brian alone passed `.190.5`; PM did not resolve `chess-8zk`, accept `.159`, or approve G2. | No agent resolves the G2 gate. |
| C12 Plan hygiene | Pass with qualification | Targeted `bd lint` on `.204` and 18 children: no warnings. `bd dep cycles`: none. `bd find-duplicates`: 26 global candidate pairs; `.204.9`/`.204.10` share dispatcher code but their route scopes are distinct and `.204.10` now depends on `.204.9`; `.3.182`/`.3.183` likewise cover distinct protocol vs recovery behavior. | Keep this sequencing and re-evaluate scope after the diagnostic spike. |
| C13 Claim hygiene | **Minor violation, tracked** | `.3.12.6` and `.3.182` remain B20 `in_progress`, assigned SWE with no recorded heartbeat/lease. Finding `.200` tracks reconciliation. Live agent inventory does not prove abandonment; new human decision `.204.18` blocks implementation pending mapping/ownership disposition. | Do not reclaim or alter old statuses/assignees before Brian's `.204.18` decision. |
| C14 Artifact currency | Pass | `.204` metadata says `proposal_version=v0.2`, `cr_status=draft`, `proposed_baseline=B23`; `.pm/CR-AppCore-G2-draft-2026-12-06.md` matches. `baseline_current` remains B22. | Keep B22 current until G2 v0.2 is approved and B23 recorded. |
| C15 Sequence conformance | Pass | G1 `.190.1` → `.190.2` → `.190.3` → `.190.4` → human `.190.5` is complete. No G2 task has started. | Start only with `.204.1` after B23 approval. |
| C16 Duplicated effort | Pass with explicit sequencing | Duplicate detector found broad boilerplate candidates. Relevant `.204.9`/`.204.10` overlap risk is controlled by explicit dependency and disjoint route acceptance; old `.3.182`/`.3.183` are mapped to different child scopes after human review. | Verify the mapping at `.204.18` before authoring tasks. |

## Gate and risk status

- G1 is passed with the recorded liveness condition; `.159` remains an open Major, and no finite shutdown bound is claimed.
- G2 plan approval is the next human decision. Approval would authorize a B23 baseline and the read-only `.204.1` spike, not immediate code.
- The public Core human gate `chess-8zk` remains open. No release or G-4 disposition is inferred.
- Current `bd epic status chess-a0r.3`: 151/204 children closed. This includes findings and deferred planning issues and is not a product-completion percentage.

## Checks run

- `bd show` on `.190.5`, `.180`, `.159`, `.8zk`, `.204`, `.204.1`, `.204.10`, `.204.13`, `.204.18`.
- `bd lint` targeted to `.204` and all 18 children: no template warnings.
- `bd dep cycles`: none.
- `bd find-duplicates`: 26 global candidates; relevant candidate dispositions are stated in C12/C16.
- `bd gate list --all`: `chess-8zk` and `chess-n3k` open.
- `bd diff baseline-b22 HEAD`: 38 affected issues, including draft proposal issues and recorded B22 executions; no B23 baseline pointer exists.

## Limits

This is a process check for a draft CR approval, not engineering verification or G2 passage. It does not authorize code, accept open findings, or declare Phase 3 complete. `.3.12.6`/`.3.182` ownership remains unresolved by design until the human gate `.204.18`.
