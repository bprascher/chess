# CR-44 draft — App A Core lifecycle sequencing

**Status:** APPROVED by Brian Prascher on 2026-12-01 (Option A); B10 recorded locally  
**Previous baseline:** B9  
**Approved baseline:** B10 (315 issues; local branch baseline-b10; export .pm/baseline-b10.jsonl; baseline diff was clean when recorded)  
**Source finding:** `chess-a0r.3.12.7`; assessment: `.pm/app-a-core-lifecycle-sequencing-2026-12-01.md`

## Current status update — 2026-12-01 20:02 UTC

- CR-44 Option A and local B10 recording were previously approved; PM acceptance issue `.3.95` is now closed with evidence. The separate human G2 gate `chess-4wb` remains open; `.3.95.2` remains blocked and no worker implementation has started.
- The CR-43 finding `.3.81.8.3` is no longer awaiting Brian's disposition: Brian selected Option A to authorize a CR-45 draft only. The revised CR-45 package now targets current B11 and proposes B12; CR-45 itself is unapproved, so `.3.81.8` remains open and Store task `.3.81.3` remains blocked. Findings `.3.81.6` and `.3.81.7` also remain open; independent Store review `.3.81.4` has not completed.
- Current Phase 3 progress is 79/99 children closed (79%) per `bd epic status chess-a0r.3`. Four human gates are open: `chess-26s`, `chess-ama`, `chess-4wb`, `chess-n3k`.
- Current full process check finds critical `.3.96` still open. Under PM process-compliance rules, the phase-level pre-gate verdict is NOT READY TO PASS while this critical finding remains open. This does not withdraw the CR-44 design recommendation; Brian's human G2 review remains pending. No G2 pass is inferred.
- This update supersedes older progress/CR-43 disposition statements below where they said `.3.81.8.3` was pending or cited 74/94 progress.

## Approval record

Brian Prascher approved Option A on 2026-12-01 and authorized local B10 Beads baseline recording. The CR approval gate chess-un4 is resolved; task dispatch begins after B10 verification. The separate G2 design review gate chess-4wb remains open and blocks implementation. No Git commit, Git push, or remote Beads sync is authorized.

## G2 review package — ready for Brian

**Gate:** chess-4wb, G2 review of the proposed AnalysisWorker lifecycle amendment. **Status:** awaiting Brian; this proposal is not approved. **Baseline:** B10. **Review artifact:** this CR package and docs/design/SDD-chess-app.md section 11.7, version 1.0.3.

### Requested decision

Please approve the proposed SDD amendment, approve it with conditions, or return it for changes. This decision controls whether implementation task chess-a0r.3.95.2 may start. Core lifecycle integration chess-a0r.3.12.6 remains blocked until the worker is implemented and independently reviewed and the CR-43 Store implementation and independent review are complete.

### Design summary and exit criteria

| G2 criterion | Evidence | PM assessment |
|---|---|---|
| Preserve SEQ-APP-07: worker readiness precedes Core Ready, including after recovery | SDD-chess-app.md §11.7; UT-APP-41 and CT-APP-35 | Met in proposal |
| Define IFP-APP-05 shutdown for active work | §11.7 specifies admission stop, no new job claims, completion of a full active ply before the shared deadline or cancellation without partial MOVE_EVAL, lease expiry/reclaim, and worker join before Store close; UT-APP-42/43 and CT-APP-36 | Met in proposal |
| Make implementation and integration boundaries explicit | Worker start/readiness/stop/join is assigned to .3.95.2; independent review .3.95.3; Core integration .3.12.6. The latter now depends on both .3.95.3 and CR-43 implementation/review tasks. | Met in tracker and proposal |
| Stay within approved CR-44 scope | Proposal is dated in SDD v1.0.3; no public protocol, Store API, stored format, or requirement change is proposed | Met in proposal |

**Historical PM recommendation (03:43 UTC):** approve with conditions. **Current PM verdict:** NOT READY TO PASS while Phase 3 critical finding `.3.96` remains open under the full compliance rule. The CR-44 design itself preserves the existing Ready invariant and gives explicit shutdown behavior, but the human gate remains open. If Brian chooses to pass despite this PM verdict, `.3.12.6` must remain blocked until worker review and CR-43 Store implementation/review pass; UT/CT design cases are not executed evidence.

### Options

1. **Approve with conditions (requires explicit override of current PM NOT READY verdict).** Allow .3.95.2 to implement the reviewed design after the gate resolves. Keep .3.12.6 blocked until .3.95.3 and CR-43 implementation/review complete. This preserves startup ordering and keeps the integration boundary verifiable.
2. **Return for changes.** Keep .3.95.2 blocked while the System Architect revises the SDD amendment and trace, then present the revised package at G2. This adds design latency and leaves Core Ready unavailable.
3. **Reject or defer CR-44.** Preserve the existing Core stop condition and continue only App A work that does not claim a complete Core Ready lifecycle. The dependency cycle remains unresolved.

### Open findings and risks

| ID | Severity/status | Disposition and gate impact |
|---|---|---|
| chess-a0r.3.81.6 — committed WAL schema was missed | Major; open; engineer rework and targeted tests now pass, independent review pending | Fix; Store implementation and Core integration remain blocked until independent verification |
| chess-a0r.3.81.7 — live journal lock was not checked | Major; open; engineer rework and targeted tests now pass, independent review pending | Fix; Store implementation and Core integration remain blocked until independent verification |
| chess-a0r.3.81.8 — partial set-aside may look like valid first launch | Major; open; SE trace confirms DAT-5 does not specify this intermediate state, while D-126/D-137 and SDD note 22 permit first-launch classification; older note 14 conflicts. Verification gap confirmed. Brian selected Option A at `.3.81.8.3` to authorize CR-45 drafting only; the CR remains unapproved; packages: `.pm/FIND-CR43-REV-03-SE-trace-2026-12-01.md` and `.pm/FIND-CR43-REV-03-human-disposition-2026-12-01.md` | No Store::open contract change is authorized. Architect's marker remains a candidate pending Brian's choice, change control, and G2/G3 review |
| chess-a0r.3.71 — Part C physical power-loss behavior unverified | Human-accepted release risk; remains open through release planning | No power-loss test is claimed; reconfirm or obtain suitable evidence at release planning |

The CR-43 findings concern Store fresh-start behavior; they do not change the AnalysisWorker proposal, but they block Core integration until resolved. The SE trace for finding 03 is complete; Brian selected Option A at `.3.81.8.3` to authorize CR-45 drafting only; the CR remains unapproved, so no Store behavior change is authorized. GATE-109 failpoint implementation condition chess-a0r.3.60 is closed with focused evidence; this does not approve a release gate.

### Process compliance and progress snapshot

Full pre-gate checks on 2026-12-01 found no skipped gate in the current CR-44 sequence, no dependency cycles or orphan issues, and no unapproved public/storage/API change. The two time-order candidates were expected: D4R-03 gate chess-t38 is post-delivery acceptance; D4 work followed Brian's 2026-11-28 authorization recorded in chess-658 before the 2026-11-29 task resume. Brian's approvals for CR-43, CR-44, and D4R-03 are recorded on the corresponding gate records.

Plan hygiene exceptions remain visible: bd lint reports five legacy template warnings; the human-owned C12 issue chess-a0r.3.77 has an expired lease and was not reclaimed; duplicate detection reports 15 generic review-template pairs with no overlapping active deliverable. The open CR-43 Major findings are engineering findings, not process-compliance violations. Dependency cycles/orphans are clear. No implementation has started behind chess-4wb.

Historical snapshot: Phase 3 was 74/94 direct children closed (78%) per bd epic status chess-a0r.3; this is issue-count progress, not an effort forecast. CR-43 implementation chess-a0r.3.81.3 is blocked pending the architecture/design disposition of .3.81.8; the two other rework findings passed a focused PM rerun (8/8) but await independent review. App A parent chess-a0r.3.12 is ready for contract-safe work; its earlier lease was reclaimed and the churn event is recorded.

### Gate record fields

| Field | Value |
|---|---|
| Reviewer / approver | Brian Prascher |
| Date | 2026-12-01 |
| PM recommendation | Approve with conditions (above) |
| Conditions | .3.12.6 stays blocked until .3.95.3 and CR-43 implementation/review are complete; implementation must match the G2-approved SDD |
| Required action | Resolve human gate chess-4wb; do not close it by PM or agent |

## Approved objective

Resolve the App A lifecycle dependency cycle and define AnalysisWorker shutdown behavior before Core lifecycle implementation continues.

**Recommendation: approve Option A.** The existing SDD requires AnalysisWorker to start before `Core::Ready`, but the worker is assigned to App Part B (`.3.13`), which depends on App Part A (`.3.12`). A narrow worker task under Phase 3 can make the existing worker contract available before Core lifecycle completion without moving all of Part B or weakening the Ready condition. The SDD also needs to define what shutdown does to active background work.

## Options

- **A — Approve the scoped design and implementation delta and authorize local B10 Beads baseline recording (recommended).** Record the approved scope as B10, then open and dispatch the architect task. The later G2 review still blocks implementation. Core lifecycle remains blocked until the worker implementation and CR-43 Store fresh-start are complete.
- **B — Approve design work only.** Author and review the SDD amendment, then return with a separate implementation CR. Core lifecycle remains blocked in the meantime.
- **C — Defer or reject.** Keep the current B9 dependency order and do not implement Core lifecycle to Ready. Independent App A service work may continue.

## Proposed scope

1. Define an implementation-ready AnalysisWorker lifecycle contract that preserves `SEQ-APP-07` (worker ready before Core Ready) and resolves `IFP-APP-05` shutdown behavior, including active job handling and lease implications. Record the task split and trace in the App SDD. No database format, public protocol, or Store API changes are proposed.
2. After Brian’s G2 review of that amendment, implement the worker prerequisite as a distinct Phase 3 task, with tests proving the worker is available before Ready and follows the approved shutdown behavior.
3. Conduct an independent software review of the implementation and evidence.
4. After the worker task and approved CR-43 Store task `.3.81.3` complete, resume `.3.12.6` for Core integration. Do not close `.3.12` or expose Ready before all SDD startup prerequisites are met.

The proposed task tree and acceptance criteria were recorded in Beads children under CR-44 (`chess-a0r.3.95.1` through `.3.95.3`) after Brian's approval and local B10 recording. Human CR approval gate `chess-un4` is resolved; G2 design gate `chess-4wb` remains open. The following options and next-step sections preserve the approval-time proposal and are historical; the approved choice was Option A.

## Impact and estimates

| Work | Owner | Estimate | Basis |
|---|---|---:|---|
| Architecture amendment and worker task split | System Architect | 90 min | Focused update to one SDD lifecycle contract and trace |
| AnalysisWorker prerequisite implementation and tests | Software Engineer | 240 min | Estimate based on a bounded component/bootstrap slice; refine after design |
| Independent implementation review | Software Engineer, Reviewer stance | 90 min | Separate invocation; focused code and test evidence |
| **Total** |  | **420 min** | Estimate, not commitment; excludes G2 review latency |

**Critical path:** SA amendment → Brian G2 review → worker implementation → independent review → Core lifecycle integration. CR-43 Store task `.3.81.3` remains a parallel prerequisite to Core integration. Contingency: 20% (84 min) for design/test rework; excluded from estimates.

## Risks and constraints

- If the worker depends on Store D5 APIs not available before `.3.13`, the design must identify a smaller bootstrap seam or revise the task split before implementation.
- Shutdown behavior must not silently abandon leased work or claim successful drain without evidence.
- The assessment states that B9’s current App A/Core order is NOT READY. Do not implement a Core `Ready` path that bypasses AnalysisWorker.
- Existing App A service and codec work that stays within approved contracts may continue.
- No Git commit, Git push, or remote Beads sync is authorized by this CR.

## Human gates

- **CR approval:** Brian explicitly authorizes local B10 Beads baseline recording before dispatch; no remote sync, Git commit, or Git push.
- **G2 design review:** Brian reviews the architect’s SDD amendment before worker implementation. This gate is separate from CR approval.
- No gate is passed by the PM or an agent.

## What happens next

- **A:** Record the approved CR as local B10, open the deferred tasks, and dispatch the System Architect task. The later G2 gate still blocks implementation.
- **B:** Record/dispatch only the architecture amendment and G2 review; draft the implementation delta after the approved design.
- **C:** Leave all CR-44 work deferred; preserve the current Core stop condition and continue independent ready work.
