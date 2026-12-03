# CR-49 independent systems engineering review

**ID:** CR49-SE-REV-01 · **Version:** 1.0 · **Date:** 2026-12-02 · **Owner:** Systems Engineer · **Stance:** independent Reviewer  
**Task:** `chess-a0r.3.101.4` · **Baseline:** B14 · **Disposition:** **Reject and rework**

## Findings

| ID | Severity | Characteristic | Evidence and impact | Recommended action |
|---|---|---|---|---|
| SE-CR49-01 | Major | Interface completeness / verifiability | DAT-8 requires no successful first-launch report during an incomplete marker-aware operation (`docs/requirements.md`, DAT-8). The verification trace says exact error and safe App commands remain subject to FND-CR49-R01. Independent architecture review pass 2 identifies independently callable `RestoreService::restore` and the absent lock lifetime/error-conversion contract (FND-CR49-R01/R04, `.pm/CR-49-independent-architecture-review-2026-12-02.md`). Consequently IT-DAT5-01's “approved recovery/failure outcome” is not yet an unambiguous executable oracle for all recovery entries. | Resolve the controlled Store/App entry-point, lock lifetime, guard and error/allowed-command contract; trace each outcome to an integration case, including concurrent marker publication. Obtain independent review. |
| SE-CR49-02 | Minor | Trace currency / identification | The trace's final paragraph says DD-ST-005 allocation still requires correction, but Store SDD §2.2 now includes DAT-8. Five verification IDs remain explicitly provisional; a scoped search is not authoritative project-wide registration. The requirement names those IDs without marking them provisional. | Reconcile the stale allocation and requirement references, identify the verification owner/catalog, and register or confirm unique IDs before controlled execution. Preserve existing IDs unless a collision requires controlled correction. |
| SE-CR49-03 | Minor | Verification completeness | The P0–C2 matrix in `docs/engineering/CR-49-DAT8-verification-trace.md` is a finite design-level inventory with before/after, uncertainty and retry oracles. It explicitly defers mapping actual syscall/failpoint operations and additional persistence steps until implementation design; CT-ST-091/092 are not yet executable controlled procedures. | Map the final implementation operations and per-entry failpoints to each row, add uncovered transitions, and approve concrete procedures before execution. Keep the process-kill and power-loss evidence classes separate. |

## Assessment and trace

| Check | Evidence / assessment |
|---|---|
| Authority and scope | DAT-8 is a child of DAT-5 and records source decisions `.22.7`–`.22.9`. Beads records L1 forward-only, D1 release guard and v1.2 observable as human choices. The draft does not claim those decisions passed G2/G3. |
| Requirement quality | The principal DAT-8 shall statement has an identifiable subject, condition and observable prohibition. Its boundary and forward-only limitation are explicit. “Successfully initialized first-launch store” depends on the unresolved Store/App observable and command mapping in SE-CR49-01; verification cannot close on the wording alone. |
| L1 and risks | Pre-marker ambiguity remains outside DAT-8 with open risk `.22.14`. Accepted risk records `.22.11`–`.22.13` remain open for review; their acceptance is not evidence that power-loss, volume coverage or root-lock behavior was verified. |
| Verification methods and levels | CT-ST-091–093 specify Store component tests, IT-DAT5-01 integration test, and A-DAT8-01 release analysis/test with intended pass conditions. All are planned and unrun. P0–C2 enumerates intent, per-entry movement, verification, removal and subsequent D-127 steps; see SE-CR49-01–03 for limits. |
| Bidirectional trace | Scoped DAT-8 links parent DAT-5, decisions, finding `.3.81.8`, Store DD-ST-005, App recovery and five proposed verification IDs. DD-ST-005 now includes DAT-8; the trace's allocation text is stale. No project-wide orphan or completeness audit was performed. Zero of five proposed verification items have execution evidence. |
| Power loss / volume | Trace explicitly says process termination cannot establish power-loss durability, and the expected macOS/internal APFS deployment is not a verified support matrix. No target-wide durability or volume claim is supported by this review. |
| Architecture alignment | The finite transition inventory is consistent at proposal level with the independent architecture review's R02 disposition. Its R01/R04 findings remain Major; neither this SE review nor the existing risk acceptances establish guard coverage or lock integration. |

## Assumptions and open items

The recorded Beads decisions are the authority for this scoped review. Implementation and device power-loss behavior were not examined or tested. The exact verification catalog owner and registration are TBC by the verification owner before execution; the source-to-design recovery API and concurrency contract are TBR by the System Architect before the next independent review. No standards edition or clause is asserted here. No gate decision, risk acceptance, code change or test result is made by this review.

**Next step:** Correct SE-CR49-01–03 within authorized change control, then obtain independent review of the corrected requirements/verification trace and architecture interfaces.

## Change log

| Version | Date | Change |
|---|---|---|
| 1.0 | 2026-12-02 | Independent review of DAT-8 and verification trace. |
