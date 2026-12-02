# CR-49 — Controlled CR-45 DAT-8 and Store recovery alignment

**Status:** BASELINED B13 (local Beads baseline recorded 2026-12-01, America/Chicago)  
**Source baseline:** B12  
**Recorded baseline:** B13, after Brian approved Option A and authorized a local Beads baseline recording  
**CR tracker issue:** `chess-a0r.3.101`  
**Approval gate:** `chess-9fd`  
**Date:** 2026-12-01 (America/Chicago)

## Recorded approval

Brian approved Option A and authorized local B13 Beads baseline recording. The five specialist tasks are now open in Beads in dependency order. This baseline does not pass CR-45 G2, resolve `chess-45r`, or authorize implementation.

## Context and authority

Brian selected CR-45 L1 (forward-only DAT-8), D1 (enforce an older-binary launch floor or defer marker-producing release), and accepted the v1.2 DAT-8 boundary for controlled reconciliation. Brian accepted the power-loss durability, supported-volume coverage, and root-lock integration evidence gaps as open risks. These decisions are recorded at `chess-a0r.22.7`–`.22.13`.

The approved B12 graph has SE/SA proposals and implementation/review/evidence tasks, but it lacks separate controlled requirement/SDD updates and independent readiness reviews before implementation. Adding those tasks changes the baselined plan and therefore requires this CR. Existing CR-45 G2 gate `chess-45r` remains open and blocks implementation `.22.3`.

The distinct pre-marker legacy ambiguity remains an open risk (`chess-a0r.22.14`); L1 selects forward-only scope but does not claim recovery for pre-marker states. Critical process finding `.3.96` also remains open under the separately approved CR-46 corrective path. No waiver of `.3.96` is requested or implied here.

## Proposed delta

| Issue | Owner | Deliverable | Estimate | Dependency |
|---|---|---|---:|---|
| `chess-a0r.3.101.1` | Systems Engineer | Controlled DAT-5/DAT-8 requirement and RVTM update, reflecting L1, v1.2 boundary, verification cases, and evidence limits | 120 min | CR-49 approval / B13 |
| `chess-a0r.3.101.2` | System Architect | Controlled Store/App SDD and decision-log alignment, including note 14 vs note 29/CR-43, marker/lock contract, L1 and D1 | 180 min | `.101.1` |
| `chess-a0r.3.101.3` | System Architect, fresh Reviewer invocation | Independent architecture review of controlled amendments | 90 min | `.101.2` |
| `chess-a0r.3.101.4` | Systems Engineer, fresh Reviewer invocation | Independent requirement/RVTM review | 60 min | `.101.1` |
| `chess-a0r.3.101.5` | Software Engineer | Detailed-design readiness verdict against controlled requirements and architecture | 60 min | `.101.3`, `.101.4` |

**Total proposed effort:** 510 minutes (8.5 hours), excluding human gate wait. This is a planning estimate, not a commitment. A 20% contingency (102 minutes) covers reconciliation findings and one bounded loop-back; it does not change task estimates.

**Critical path:** `.101.1` → `.101.2` → `.101.3` → `.101.5` → existing human G2 gate `chess-45r` → implementation `.22.3` → independent review `.22.4` → evidence closeout `.22.5`. The SE independent review `.101.4` runs after `.101.1` in parallel with the SA review.

## Required constraints

- Keep power-loss, unsupported-volume, and root-lock gaps explicit as accepted risks, not as verified properties. Do not expand guarantees beyond the available evidence.
- Keep L1 pre-marker limitations visible as an open risk; no false-positive-prone inference or destructive legacy migration.
- D1 means no marker-producing release until an enforceable launch floor is verified; otherwise defer marker-producing release. No D3 downgrade risk is accepted.
- Keep accepted risk records `.22.11`–`.22.13` open through G3/release review. Do not close findings or pass gates by implication.
- Existing `chess-45r` is the human G2 gate. A readiness verdict or CR-49 approval does not resolve it. The open Critical process finding `.3.96` remains separately subject to its CR-46 corrective path and human gate.

## Options

| Option | Effect | Cost / risk |
|---|---|---|
| **A. Approve CR-49 and authorize local B13 baseline (recommended)** | Opens the five specialist tasks in dependency order after baseline recording. Returns the controlled package to Brian at existing G2 before `.22.3` implementation. | Adds an estimated 8.5 hours plus contingency and gate wait. Produces controlled, independently reviewed requirements/architecture before implementation. |
| **B. Defer** | Leave CR-49 and its tasks deferred; keep `chess-45r` open and `.22.3` blocked. | No new work begins; CR-45 cannot proceed to implementation. Revisit when ready. |
| **C. Reject** | Close the CR as rejected and retain current B12 plan. | CR-45 remains unimplemented; the original design proposals and risks remain recorded. |

**PM recommendation:** Option A, with no waiver of `.3.96` and no claim that the accepted risks have been verified. This is the smallest added work package that establishes controlled requirements/architecture, independent review, and design-readiness evidence before CR-45 implementation.

## Current status at B13 recording

- The CR-45 design rework `.22.6` is accepted and closed; v1.2 is the current design proposal.
- Human decisions L1, D1, and boundary acceptance are closed and recorded.
- Accepted risk records: `.22.11` power-loss durability, `.22.12` supported-volume coverage, `.22.13` root-lock integration. Open legacy risk: `.22.14`.
- G2 `chess-45r` remains open; implementation `.22.3` remains blocked.
- CR-49 and its five delta tasks are baselined B13. Approval gate `chess-9fd` is resolved; `chess-45r` remains open and blocks implementation `.22.3`.

## Approval record

Brian: approve Option A and authorize local B13 Beads baseline recording, or choose Option B/C at gate `chess-9fd`. Approval is for this change request only. CR-45 G2 remains a separate human decision after the controlled amendments and readiness review.
