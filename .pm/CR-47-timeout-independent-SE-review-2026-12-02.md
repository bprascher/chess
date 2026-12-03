# CR-47 timeout proposal — independent systems engineering review

**ID:** SE-CR47-TIME-REV-01 · **Version:** 1.0 · **Date:** 2026-12-02 · **Owner:** Systems Engineer · **Stance:** independent Reviewer  
**Scope:** `chess-19w.7`, `.pm/CR-47-timeout-design-options-2026-12-02.md`, approved B12 condition `.pm/CR-47-analysis-used-design-condition-B12.md`. Methods: `se-requirements`, `se-verification`, `se-rvtm-traceability`. Source/document inspection; no tests, measurements, gate decision, risk acceptance or controlled edits.

## Findings

| ID | Severity / characteristic | Evidence and impact | Recommended action |
|---|---|---|---|
| SE-TIME-01 | Major / measurable timing | Candidate A's 8 s is calculated from estimated 2 s enqueue, 5 s SQLite busy and 1 s illustrative margin. Neither `.pm/CR-47-analysis-used-design-condition-B12.md` §2.3 nor the cited App SDD establishes that sum as a grant deadline. Architecture §4.8's 10 s GUI command timeout is estimated and does not establish an end-to-end bound for every frontend. The proposal correctly labels 8 s unapproved, but cannot yet use it as a verified acceptance threshold. | Define owner, operating conditions, measurement method, timeout budget and frontend deadline allocation; obtain design/requirements review and human decision where required. Keep 8 s TBR rather than claiming compliance. |
| SE-TIME-02 | Major / user outcome and interface | NFR-9 (`docs/requirements.md:1094`) requires failure and next-step messages. Candidate A proposes a new unknown-outcome response, but its encoding, every frontend's handling and old-client fallback are unresolved. The approved B12 condition §6 says a new public protocol error requires change control. | Specify and review the public response, compatibility/fallback, live/terminal retry guidance and trace to each frontend. Classify and obtain required G2 disposition before adopting it; do not represent unknown commit as a known rollback or StoreBusy. |
| SE-TIME-03 | Major / requirement consistency | B12 condition §2.3 requires retries to be bounded under the existing App policy. Candidate A proposes zero automatic retries and one user-initiated retry per new command, without evidence that this satisfies that policy. Repeated user commands can create multiple attempts over time; the proposal does not establish a cumulative bound. | Define what is bounded (automatic attempts, time, concurrency and each user command), reconcile it with B12 and applicable error policy, and specify terminal-before-retry and actor-stalled behavior. Route any requirement or public retry semantic change through change control. |
| SE-TIME-04 | Major / verification and availability | `session.rs:160-170` awaits the actor reply; `thread.rs:166-182` explicitly executes an accepted Store job even after the caller stops waiting. A caller deadline neither cancels a late commit nor releases an actor stalled in Store. NFR-8 (`docs/requirements.md:1093`) covers visible feedback during engine search/background analysis; it does not establish an actor recovery bound. Candidate A's future transport mapping and test IDs are not implemented or registered. | Trace applicable availability and responsiveness requirements, state actor recovery as unresolved if no guarantee applies, and define controlled verification with barriers at enqueue, pre/post commit, reply, retry/terminal and stalled actor; verify each supported frontend's error/next-step and no search/progress after timeout. Establish case IDs and pass thresholds before execution. |

## Trace and assessment

| Source | Proposed downstream claim | Assessment |
|---|---|---|
| DAT-3 and D-138; B12 condition §§2–3 | Durable monotonic latch, no acknowledged grant before commit, final `GameEnd` agrees | Late-commit and ordering scenarios are identified but unverified; deterministic tests must establish Store/journal outcomes and no false success. |
| B12 condition §2.3 | Timeout returns non-success and bounded idempotent retry while live; ambiguous outcome is not treated as rollback | Candidate is directionally aligned, but retry bound and user semantics need reconciliation (SE-TIME-03). |
| NFR-9 | User sees failure and actionable next step | Proposed response has no reviewed complete frontend/transport mapping (SE-TIME-02). |
| NFR-8 | Visible input feedback during search/background analysis | Does not by itself prove the grant deadline or stalled-actor recovery; assess applicability at each mode (SE-TIME-04). |
| Proposed verification plan | Four scenario groups | Not run; no permanent case registration, approved 8 s threshold, transport implementation or all-frontend evidence. No project-wide coverage or orphan audit performed. |

**Disposition: Reject and rework for controlled requirements/verification readiness.** Candidate A is a useful basis for a human design discussion, but its proposed numeric budget, bounded retry interpretation, public outcome and actor-stall trace need defined owners and review before an implementation or verification claim. This review does not decide a gate or select a risk disposition.

**Assumptions:** The cited shared working tree is the intended review input (TBC by PM/configuration owner before implementation). Existing B12 records describe the approved contract; no released-version audit was conducted.

**Open items:** TBR-SE-TIME-01 budget/measurement and retry policy (App design owner, before G2 package); TBR-SE-TIME-02 frontend response and compatibility (interface owners, before G2); TBR-SE-TIME-03 actor-stall availability trace and verification IDs (SE/SA, before controlled execution). Dates beyond these gates are not established. No test, scheduler measurement, runtime trace, released-journal inventory or standards compliance assessment was performed.

**Next step:** Reconcile these findings with the independent SA review, prepare a controlled decision package, and obtain human G2 disposition if public semantics change. Do not approve the proposed 8 s estimate by inference.

## Change log

| Version | Date | Change |
|---|---|---|
| 1.0 | 2026-12-02 | Independent requirements and verification review of timeout options. |
