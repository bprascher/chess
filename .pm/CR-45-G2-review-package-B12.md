# CR-45 G2 Store recovery design review

**Gate:** `chess-45r` — Gate: CR-45 G2 Store recovery design approval  
**Blocked task:** `chess-a0r.22.3` (implementation)  
**Baseline:** B12  
**Date:** 2026-12-01 (America/Chicago)  
**Human reviewer:** Brian Prascher  
**Gate state:** Open; Brian's L1/D1/boundary decisions and three evidence-risk acceptances are recorded. Controlled alignment CR-49 is deferred pending approval; implementation `.22.3` remains blocked.
**PM verdict:** **NOT READY TO PASS YET.** Brian accepted the v1.2 design direction and named three evidence gaps as risks. Controlled requirements/SDD alignment is not complete, the separate pre-marker legacy risk remains open, and process finding `.3.96` remains Critical. This update does not pass or resolve G2.

## Re-review after SA rework v1.2

Brian's decision `chess-a0r.28` returned the original G2 package for rework. The SA delivered `.pm/CR-45-Store-recovery-design-B12.md` v1.2; PM checked the task criteria and accepted the rework at `chess-a0r.22.6`. The artifact now proposes a DAT-8 operation boundary and Store/App observable, strict marker-validation rules, a root-wide shared/exclusive locking contract, rollback behavior, and specific verification plans. It distinguishes process-crash evidence from power-loss claims and cites OQ-14 only for limited macOS/APFS primitive observations.

The revision's own verdict is **NOT READY TO PASS G2**. Brian has accepted the design direction, not the marker itself. No controlled requirement/SDD/RVTM edits or experiments have been made. Power-loss durability, supported-volume coverage, and root-lock integration gaps are accepted as open risks `.22.11`–`.22.13`; they remain unverified and do not support safety claims. The separate pre-marker legacy risk `.22.14` is still open. D1 remains a release guard: marker-producing release is deferred unless an enforceable launch floor is established. This update supersedes the v1.1 status below where they conflict; the original gate record is retained as history.

### Human decisions recorded (not a G2 pass)

1. **Legacy pre-marker partial stores (FND-CR45-02):** Brian selected L1, forward-only DAT-8; decision `.22.7`. The resulting legacy ambiguity remains an open risk `.22.14` and will return at release review.
2. **Older binaries/downgrade (FND-CR45-05):** Brian selected D1, enforce a launch floor or defer marker-producing release; decision `.22.8`. Compatibility evidence remains required before release.
3. **Proposed DAT-8 boundary and observable:** Brian accepted v1.2 for controlled reconciliation only; decision `.22.9`.
4. **Evidence risks:** Brian explicitly accepted power-loss durability, supported-volume coverage, and root-lock integration gaps as open risks; decision `.22.10`, risk records `.22.11`–`.22.13`. The acceptance makes no verification claim and does not waive process finding `.3.96`.

The PM prepared CR-49 to add controlled SE/SA alignment, independent review, and design-readiness work. Its approval gate is `chess-9fd`; the tasks remain deferred. `chess-45r` stays open and `.22.3` stays blocked until the controlled package is ready and the human G2 decision is recorded.

| Finding | v1.2 response | Remaining state |
|---|---|---|
| FND-CR45-01 | Separates process, OS, and power-loss claims; identifies limited OQ-14 APFS primitive evidence and an evidence plan. | Power-loss and volume coverage remain UNV and explicitly accepted as open risks `.22.11`–`.22.12`; no guarantee is claimed. |
| FND-CR45-02 | Brian selected L1, forward-only DAT-8. | Pre-marker ambiguity remains open risk `.22.14`; legacy recovery is not claimed. |
| FND-CR45-03 | Defines bounded schema, strict parsing, no-follow/root-relative access, alias/collision handling, fail-closed outcomes and test vectors. | Proposal only; primitive support and non-mutation evidence remain UNV. |
| FND-CR45-04 | Defines lock scope, lifetime, ordering and race cases. | Integration/data-path evidence remains UNV and is accepted as open risk `.22.13`; no proof is claimed. |
| FND-CR45-05 | Brian selected D1. | Launch-floor enforcement remains unverified; no marker-producing release until proven, otherwise defer release. |

## Original decision request (resolved by `chess-a0r.28`)

Brian selected the return-for-rework outcome. The record below is historical; the current decisions needed after rework are listed above. The gate remains open and implementation `.22.3` remains blocked.

## Approved scope and decision boundary

Brian approved CR-45 Option A and authorized the B12 work graph. Subsequent decisions `.22.7`–`.22.10` select L1, D1, accept the v1.2 boundary for controlled reconciliation, and accept three evidence gaps as open risks. These decisions do not select the marker candidate, approve implementation, waive `.3.96`, or pass G2/G3.

The CR proposes that an interrupted Store set-aside remain distinguishable from a valid first launch until safely resumed or reconciled. SE proposes candidate requirement DAT-8. SA recommends a versioned pending-operation intent plus root-wide lock as a candidate. Brian accepted the v1.2 boundary for controlled reconciliation; CR-49 proposes the missing controlled edits. No controlled requirement or SDD has yet changed.

## Entry/exit criteria

| Criterion | Evidence | Status |
|---|---|---|
| Approved change request and B12 work graph | Brian's Option A; decision `chess-a0r.23`; `.pm/B12-baseline-record-2026-12-01.md` | Met |
| Requirement and verification delta proposed | `.pm/CR-45-DAT5-SE-proposal-B12.md`: DAT-8 candidate; CT-ST-091..093 and IT-DAT5-01 proposed with methods/levels/criteria | Met as proposal; not controlled or approved |
| Architecture alternatives, state model, interfaces and rollback proposed | `.pm/CR-45-Store-recovery-design-B12.md` v1.1, §§2–7 | Historical initial proposal; superseded by v1.2 re-review above |
| Requirement and architecture are aligned with conflicts resolved | SA §2 alignment table; DAT-8 boundary/Store-App allocation/verification IDs mapped; note 14 vs note 29 conflict remains | **Not met** for approval; controlled conflict and boundary need disposition |
| Legacy interrupted state has a safe, approved disposition | Brian selected L1; residual pre-marker limitation is risk `.22.14` | Scope selected; residual risk remains open for release review |
| Downgrade behavior is safe or explicitly bounded | Brian selected D1 in `.22.8` | Policy selected; launch-floor evidence required before marker-producing release; otherwise defer release |
| Supported filesystem durability and lock guarantees are evidence-based | Accepted risks `.22.11`–`.22.13`; v1.2 design marks evidence limits | UNV evidence remains explicitly accepted as risk; no guarantee is claimed |
| Verification/rollback plan covers all proposed states | SE and SA propose process-kill, retry, preservation, controls and integration cases; all Not Run; boundaries and interface details remain TBR | Partial; execution remains for implementation/G3 |
| Process sequence and human authority intact | `.pm/B12-process-compliance-CR45-G2-rereview-2026-12-01.md` | Current audit records open Critical `.3.96`; it remains unwaived and prevents a recommended pass at G2 |

## Deliverables

- [CR-45 SE DAT-5 / verification proposal](CR-45-DAT5-SE-proposal-B12.md)
- [CR-45 SA Store recovery design v1.2](CR-45-Store-recovery-design-B12.md)
- [B12 process-compliance re-review](B12-process-compliance-CR45-G2-rereview-2026-12-01.md)
- [CR-49 controlled alignment proposal](CR-49-CR45-controlled-alignment.md)
- Human decisions and risk records: `chess-a0r.22.7`–`.22.14`
- [Approved CR-45 package](CR-45-interrupted-store-set-aside.md)

No tests, builds, failpoint campaigns, concurrency experiments, filesystem durability tests, or downgrade tests were run for these proposals.

## Major open findings

| Finding | Severity | Evidence / current disposition | Required before G2 pass or explicitly assigned condition |
|---|---|---|---|
| FND-CR45-01 | Major | Power-loss ordering and supported-volume matrix remain UNV; process-kill is not power-loss evidence. Brian accepted these as open risks `.22.11`–`.22.12`. | Keep risk visible; make no durability/support claims beyond evidence; revisit at G3/pre-release. |
| FND-CR45-02 | Major | Brian selected L1 forward-only DAT-8; pre-marker ambiguous states retain legacy classification. | Residual risk `.22.14` remains open; no automatic legacy recovery is claimed. |
| FND-CR45-03 | Major | Bounded marker schema, no-follow behavior, path allow-list, alias/duplicate handling and failure tests remain unverified. | Define fail-closed validation contract and verification before implementation. |
| FND-CR45-04 | Major | Root-lock integration and full data-path coverage remain UNV; accepted as open risk `.22.13`. | Keep the risk visible; revisit at G3/pre-release; no lock-safety guarantee is claimed. |
| FND-CR45-05 | Major | Brian selected D1; older-binary guard remains unverified. | Verify an enforceable launch floor before marker-producing release; otherwise defer marker production. |

Critical finding `.3.96` (GATE-115 process correction) remains open and is controlled by separate gates `chess-ama` and `chess-26s`; CR-44 gate `chess-4wb` remains open. Under the full process check, the open Critical finding independently prevents a recommended pass at this gate until its approved corrective path is evidenced and accepted. CR-45 also remains not ready on its own design gaps.

## Risks and schedule

- Existing Store Part C power-loss evidence gap remains open risk `chess-a0r.3.71`; Brian previously accepted it as an open release risk, not as verified or closed. CR-45 adds its own durability unknowns above.
- B12 baseline snapshot: 18 task issues / 1,860 estimated minutes. The two post-baseline human gate-condition tasks add 360 minutes, giving 20 tracked B12 tasks / 2,220 estimated minutes. Eight tasks are closed (840 estimated minutes, 37.8%); 12 remain (1,380 minutes). Estimates exclude gate waits and are not commitments.
- Current Phase 3 position is 79/99 children closed (79%). Open project findings are 33: one Critical, 11 Major, 21 Minor. Open risks are 15, including accepted CR-45 risks `.22.11`–`.22.13` and open legacy risk `.22.14`.

## Options

| Option | Effect | Cost / risk |
|---|---|---|
| **A. Approve CR-49 and authorize local B13 Beads baseline** | Recommended next step; opens controlled SE/SA alignment, independent review, and readiness work. Approval is pending at `chess-9fd`. | Adds 510 estimated minutes plus contingency. It does not pass CR-45 G2. |
| **B. Defer CR-49** | Keep its tasks deferred, keep `chess-45r` open, and keep `.22.3` blocked. | No new work begins on CR-45 controlled artifacts. |
| **C. Reject CR-49** | Close the proposed delta and retain current B12 scope. | CR-45 remains unimplemented and G2 remains unresolved. |

**Recommendation:** Approve CR-49 and authorize B13 so the controlled amendments and readiness reviews can proceed. Keep `chess-45r` open until that work is complete and Brian makes a separate G2 decision. The full audit still has open Critical `.3.96`; no waiver is requested or inferred.

## Gate record

| Field | Value |
|---|---|
| Reviewer | Brian Prascher |
| Review date | Pending |
| PM recommendation | Keep G2 open; approve CR-49/B13 before a later gate review |
| Human verdict | Initial return recorded in `.28`; later L1/D1/boundary/risk decisions are recorded in `.22.7`–`.22.13`; no G2 pass recorded |
| Conditions/actions | SA rework `.22.6` accepted; CR-49 is deferred at approval gate `chess-9fd`; `chess-45r` remains open and `.22.3` remains blocked; `.3.96` is not waived |
| Next implementation task | `.22.3`, blocked by `chess-45r` |

A G2 pass would not resolve `chess-kn0` (G3). G3 remains after implementation, independent review, trace and evidence at `.22.5`; it is not a risk-acceptance shortcut.

## Human return record

Brian returned this G2 review as not ready on 2026-12-01 (decision `chess-a0r.28`). SA rework `.22.6` is accepted against its criteria and closed with evidence from v1.2. Brian later selected L1/D1 and accepted the v1.2 boundary for controlled reconciliation; he also accepted the three evidence gaps recorded in `.22.11`–`.22.13`. The separate pre-marker legacy risk `.22.14` remains open. Gate `chess-45r` remains open, `.22.3` remains blocked, and `.3.96` is not waived.
