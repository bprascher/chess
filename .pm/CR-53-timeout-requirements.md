# CR-53 timeout requirements and measurement proposal

**Artifact:** CR53-SE-REQ-01 · **Version:** 0.1 · **Date:** 2026-12-02 · **Owner:** Systems Engineer · **Stance:** Engineer  
**Scope / status:** B15 task `chess-a0r.3.108.1`; proposed requirements and verification only, **TBR before G2**. Approval `chess-a0r.3.112` authorizes this design work; it does not approve a duration, public error, implementation, or risk acceptance. Local IDs below are provisional until the verification/requirements owner registers them; they are not permanent allocated project IDs.

## Intake and authority

The affected interaction is an eligible in-progress Training analysis grant: App gateway requests that the session actor durably set the Store's `analysis_used` latch before starting analysis. Stakeholders include the user seeking analysis, the App/transport maintainers, Store owner, and verification/release owners (roles inferred from interfaces, names TBC). The affected boundaries are gateway → session actor → Store and App → each supported frontend. The currently inspected shared working tree is **TBC** as the final implementation configuration by PM/configuration owner before verification; this is not a released-version audit.

Preserved source text (project-owned material):

| Source | Received text | Authority / treatment |
|---|---|---|
| `.pm/CR-47-analysis-used-design-condition-B12.md` §2.1 | “A response lost after commit is an **unknown outcome** to the caller, not a rollback: the caller may retry idempotently; it must not infer that the grant failed or clear the latch.” | Approved CR-47 condition; retain. |
| Same §3 | “No grant success and no engine search. Store commit may be unknown on timeout.” | Approved failure behavior; retain. |
| Same §2.3 | “Bound retries by existing App request policy; do not invent an unbounded loop.” | Existing constraint; exact scope and value unresolved, see TBR-53-02. |
| `docs/requirements.md` NFR-9 | “when the Game rejects a user action or an operation fails, the front-end shall show a message that states what failed and, where one exists, the user's next step.” | Parent; verbatim core statement, controlled source remains authoritative. |
| `docs/requirements.md` NFR-8 | “while an engine search or background analysis runs, every front-end shall show visible feedback to a key press, click, or tap within 100 ms (EST) on the baseline Mac.” | Related only; does not establish actor recovery bound. |

SA and SE independent reviews `.pm/CR-47-timeout-independent-SA-review-2026-12-02.md` and `.pm/CR-47-timeout-independent-SE-review-2026-12-02.md` returned candidate A for rework. The previously proposed **8 s is an illustrative, unapproved estimate**. The App SDD's 2 s mailbox wait, SQLite's 5 s busy timeout and the GUI's 10 s client timeout are estimates or distinct bounds; their sum does not establish a grant budget for all callers.

## Definitions and TBR parameters

- **Grant request:** an eligible in-progress Training `LiveAnalysis` or `WhatIf` attempt under the existing CR-47 eligibility boundary.
- **Accepted for actor processing:** the session mailbox accepts the message; this is not durable commit or grant success. **Acknowledged grant:** the actor returns success after Store latch commit.
- **Unknown outcome:** the caller cannot determine from the grant response whether the accepted request committed; no rollback is implied. An enqueue failure known to occur before acceptance is distinct.
- **`D_grant` [ms]:** maximum elapsed monotonic time from App grant operation start (before enqueue) to a non-success timeout result at the App boundary. **TBD**, App design owner with SE and interface owners, before G2; measure/justify under the plan below. It applies to a whole attempt, not independently reset stages. The owner must specify timeout race arbitration and clock/measurement uncertainty.
- **`R_auto` [count] and `C_inflight` [count]:** maximum automatic retries per user command and maximum concurrent outstanding grant attempts for that game, respectively. **TBD**, App design owner and SE, before G2; distinguish transport replay, automatic retry, and separately user-initiated commands. User retries are not represented as a lifetime maximum without an approved policy. A proposed `R_auto=0` has not been accepted as satisfying the existing B12 policy. Total per-command retry horizon **`H_retry` [ms] TBD**, same owners and deadline; do not assume `D_grant × (R_auto+1)` is an end-to-end UI bound without transport allocation.
- **`D_client,f` [ms]:** supported frontend `f` command deadline and required margin **`M_f` [ms]**, both **TBD/TBC**, respective frontend/interface owner and SA before G2. No currently verified list of supported frontends or client fallback behavior is assumed.

## Proposed requirement records and scoped trace

All statements below are **draft, not approved or baselined**. `D_grant`, retry parameters and frontend scope have no values until approved; consequently timing requirements are **not yet fully verifiable**. Proposed allocations are subject to SA confirmation. No controlled requirement, interface or verification catalog is changed here.

| Provisional ID | Proposed statement | Source / rationale; proposed allocation | Verification method / level and pass criterion | Status |
|---|---|---|---|---|
| CR53-R01 | When an eligible grant attempt starts and no valid reply is received, the App shall return a timeout non-success at the App boundary no later than `D_grant` ms after that attempt starts. | IF-CR47-01 §2.3 and §3; bound the entire wait. App gateway/session boundary (suggested). | T / component: controlled monotonic clock; pre-enqueue, enqueue/reply boundary and stalled reply cases return by approved `D_grant`, accounting for predeclared clock tolerance and arbitration. | Draft; `D_grant` TBD; Not Run. |
| CR53-R02 | When a grant request times out after actor acceptance and before a successful acknowledgment reaches the caller, the App shall classify the Store commit outcome as unknown to that caller. | IF-CR47-01 §§2.1–2.3; writer may continue after caller timeout. App result mapping / transport (suggested). | T / integration: barrier before Store submission, before commit, and after commit/before reply; timeout outcome is unknown in each; observed final Store state may differ and is never asserted as rollback. | Draft; public representation TBR; Not Run. |
| CR53-R03 | For a grant attempt that ends without durable-grant acknowledgment, the App shall start zero engine searches for that attempt. | IF-CR47-01 §2.1; avoid unrecorded analysis. App gateway / engine boundary (suggested). | T / component and integration: spy records `search=0`, `progress=0`, and no `Allowed` audit for failed or timed-out attempt. Separate pre-enqueue and post-enqueue cases. | Draft; Not Run. |
| CR53-R04 | For each accepted grant retry while the game remains eligible, the App shall preserve the monotonic Store latch semantics of D-138. | DAT-3 / D-138; IF-CR47-01 §§2.1–2.3; idempotence and no latch clearing. Session/Store (suggested). | T / integration: after controlled late commit, retry does not clear true or produce a duplicate grant effect; journal `GameEnd` and Store match according to ordered terminal scenario. | Draft; outcome ordering subject to SA; Not Run. |
| CR53-R05 | For one user command, the App shall limit automatic grant retries to at most `R_auto` attempts after the initial attempt. | IF-CR47-01 §2.3 existing bounded App request policy. App request owner (suggested). | T / component: count attempts for each error and timeout case; `attempts ≤ 1 + R_auto`; no reset after hidden transport retry. | Draft; `R_auto` TBD and relation to existing policy TBR; Not Run. |
| CR53-R06 | For a game, the App shall limit concurrently outstanding grant attempts to `C_inflight`. | Derived from serialized grant/terminal contract; prevents an unspecified concurrency assumption. Session actor/gateway (suggested). | T / integration: barrier-held prior attempt plus concurrent retry attempts never exceed approved `C_inflight`; rejected/deferred attempts do not start search. | Draft; `C_inflight` TBD; no new concurrency contract approved; Not Run. |
| CR53-R07 | When a retry is processed after the game has become terminal, the App shall return non-success for that retry. | IF-CR47-01 §2.2 terminal-before-grant; do not revive a completed game. Session actor (suggested). | T / integration: controlled terminal-before-retry ordering yields no retry acknowledgment or search; record final journal and Store latch. | Draft; Not Run. |
| CR53-R08 | When an unknown-outcome grant result is presented, each supported frontend shall identify the failed request and an actionable next step without claiming that the Store write was rolled back. | NFR-9 and IF-CR47-01 §2.1. Frontend/transport owners jointly; interface encoding and fallback TBD by SA. | T/D / system per supported frontend and older-client compatibility fixture: exact reviewed mapping shown, next action available, no rollback claim; unsupported-version behavior matches approved fallback. | Draft; frontend inventory, message and fallback TBD; Not Run. |
| CR53-R09 | While the Store call prevents the session actor from processing a grant, the App shall return a non-success for the affected attempt by `D_grant` at the App boundary. | CR-47 bounded response; do **not** infer actor restart. App boundary (suggested). | T / integration: hold Store/actor with barrier past approved `D_grant`; caller receives non-success, no search; release barrier for cleanup. Record actor still blocked while held. | Draft; `D_grant` TBD; Not Run. |
| CR53-R10 | For each supported frontend, the App-to-frontend timeout allocation shall leave at least `M_f` ms between the latest grant timeout result and that frontend's command deadline `D_client,f`. | Derived from NFR-9 user outcome: caller needs time to receive actionable result; no claim current GUI estimate applies to other frontends. App/transport/frontend jointly (suggested). | A+T / system: for each reviewed frontend, `D_grant + transport_budget_f + M_f ≤ D_client,f`; measured transport allowance and uncertainty recorded. If inequality cannot be evidenced, requirement remains open. | Draft; all parameters and supported set TBD; Not Run. |

`R_auto`, `C_inflight`, `H_retry` and `D_grant` are distinct bounds. CR53-R05 limits automatic attempts per command; it does **not** limit the number of separate user commands over a lifetime. Whether the existing policy requires a cumulative or concurrent limit remains TBR-53-02. Any new public error, retry promise, changed actor recovery guarantee, or stored-format change needs the applicable independent design classification and human gate; no selection is made by these drafts.

## Measurement plan — to approve before execution

1. **Owner/configuration:** App performance owner and SA identify release-candidate revision, supported frontend/transport list, supported OS/device/storage configurations, workload, clock source/resolution and instrument calibration/uncertainty. PM confirms baseline. All are TBC before the measurement protocol is approved; no facility or platform qualification is assumed.
2. **Measure stages:** instrument monotonic timestamps for command dispatch, grant start, enqueue accepted/failed, actor dequeue, Store read begin/end, writer queue/transaction begin/commit or failure, reply send/receive, timeout, transport response and frontend display. Record queue occupancy, concurrent games/requests, Store contention, warm/cold state and injected fault conditions. Correlate by opaque request ID without exposing paths or sensitive marker bytes.
3. **Scenarios:** normal and high supported load, full mailbox, delayed actor, Store read delay, SQLite busy/write delay, cancellation/disconnect, late commit, and stalled Store. Define representative load envelopes, sample size, repetitions, percentile/maximum decision rule and uncertainty **before running**. Owner: performance/verification owner with SA and SE; due before G2 budget approval. Unknown envelope or missing frontend means no validated bound for that case.
4. **Budget construction:** derive proposed `D_grant` and component allocations from observed distributions plus justified queue, Store read/write, scheduler, transport and measurement margins. Establish supported conditions and a deterministic timeout behavior even when a stage stalls indefinitely. Check the `D_client,f` inequality in CR53-R10 for each frontend and report overruns/outliers. Observed sample maxima are **not** proof of a hard worst-case bound; analytical assumptions or bounded mechanism evidence must be stated separately.
5. **Decision and configuration:** App/SA/SE propose threshold, error semantics, retry limits and rationale; obtain human G2 decision where classification requires, then baseline values and procedures before verification. A failed inequality, unsupported client or unexplained tail is an open finding, not permission to silently lengthen a client timeout or accept a risk. The illustrated 8 s arithmetic supplies no acceptance threshold.

## Verification matrix — all provisional / Not Run

| ID | Method / level | Preconditions / stimulus | Observable pass criterion and trace |
|---|---|---|---|
| V53-01 | T / component | Inject clock and barrier; block mailbox acceptance; advance to approved deadline. | Known pre-enqueue failure is non-success; total duration ≤ `D_grant` plus predeclared measurement tolerance; zero accepted actor messages and searches. CR53-R01/R03. |
| V53-02 | T / component | Accept message, hold reply; exercise reply immediately before, at and after deadline under defined arbitration. | Exactly one result per attempt; late reply cannot turn timeout into success; elapsed bound holds; no search/progress/Allowed for timed-out attempt. CR53-R01–R03. |
| V53-03 | T / integration | Barrier before Store submission, before commit, and after commit/before reply; timeout and release each in separate fixture. | Each accepted timeout reports unknown; actual Store false/true matches controlled barrier observation, not assumed rollback; no false success; zero searches. CR53-R02/R03. |
| V53-04 | T / integration | Queue grant then terminal, terminal then retry, and late commit then retry while live. | Successful acknowledgment precedes search; terminal-before-retry returns non-success; committed true is never cleared; every completed terminal journal `GameEnd` equals intended persisted latch per approved ordering. Record event trace. CR53-R04/R07. |
| V53-05 | T / component + integration | Inject repeated errors, hidden transport replay, concurrent retries and cancellation. | Count `≤ 1 + R_auto` per command and at most `C_inflight` outstanding per game; horizon ≤ `H_retry` once approved; no unbounded automatic loop, duplicate success or search before acknowledgment. CR53-R05/R06; horizon proposed, acceptance TBR. |
| V53-06 | T / integration | Hold Store indefinitely past `D_grant`; later release barrier. | Affected caller returns non-success by approved bound, zero search; record that actor remains unavailable during the hold and do not claim recovery. Cleanup releases barrier. CR53-R09. |
| V53-07 | A+T/D / system | Each supported frontend and version/fallback combination; unknown outcome and terminal retry. | Failure and reviewed next step displayed without rollback claim; approved timeout/transport/client allocation inequality holds with recorded uncertainty. CR53-R08/R10. |

Verification owner must allocate permanent IDs, finalize test configuration, fault injection, number of repetitions, clock tolerance, decision rule and artifact locations before execution. `D_grant`/`R_auto`/`C_inflight`/`H_retry`/frontend scopes cannot be substituted with estimates without review. No test or runtime measurement has been run. Verification supports specified behavior, not a power-loss, universal scheduling or full-availability claim.

## Actor stall and explicit residual

Current source inspection reported by the reviews shows the actor awaits Store, and an accepted writer closure can continue after the caller stops waiting. A caller response deadline is therefore not proof of bounded actor or Store recovery. No CR-47-specific recovery time or supported restart policy was found in the reviewed artifacts; NFR-8 addresses feedback during analysis and is not evidence of an actor-recovery bound. **TBR-53-03:** SA and SE trace the full applicable availability requirements and define an observable diagnostic/support route before G2; if a bounded actor recovery is required, route the added behavior/contract through change control. Do not classify this open issue as an accepted risk.

## Completeness and quality self-check

| Check | Result / action |
|---|---|
| Source trace | 10 provisional requirement records have source/derivation rationale and proposed verification; allocations are suggested, not approved. Scope is this interaction only, no system-wide completeness claim. |
| Timing completeness | CR53-R01/R09/R10 and V53 timing oracles are incomplete until numeric budgets, environments, tolerance and per-frontend allocation are decided. No 8 s approval claimed. |
| Retry consistency | CR53-R05/R06 and V53-05 expose, but do not resolve, the existing-policy interpretation and per-command vs cumulative/concurrent bounds. `H_retry` is a proposed verification parameter, not an approved requirement. |
| Singular/clear | R04 combines retry and monotonic latch at a shared boundary and R08 combines user message and no-rollback claim; independent reviewer should split if the controlled requirement format requires single assertions. All provisional IDs need registry confirmation. |
| Coverage | 10/10 provisional records have at least one proposed method and case; 0/10 verified. Seven proposed cases have at least one requirement link. Project-wide orphan, duplicate and consumer coverage not analyzed. |
| Authorization | No code, tests, controlled SDD/requirements, gate pass, risk acceptance, or implementation authorization. The existing B12 condition remains authoritative until controlled change. |

## Open items (TBD/TBR/TBC)

| ID | Item | Owner | Close by |
|---|---|---|---|
| TBR-53-01 | Supported operating envelope, measurement protocol, `D_grant`, `D_client,f`, `M_f`, clock tolerance and decision rule | App performance owner + SA + SE; human where gate requires | Before G2 package. |
| TBR-53-02 | Meaning of existing bounded retry policy; `R_auto`, `C_inflight`, `H_retry`, separate user commands and terminal retry | App design owner + SE; interface owner | Before G2 package. |
| TBR-53-03 | Applicable actor-availability obligations, diagnostic/support route and whether bounded recovery requires a separate change/risk decision | SA + SE | Before G2 package. |
| TBR-53-04 | Accurate public error encoding, all frontend consumers and old-client fallback | SA/interface and frontend owners | Before G2 package. |
| TBR-53-05 | Permanent requirement/test IDs, complete frontend inventory, configuration and approved procedures | Verification owner + PM configuration owner | Before verification baseline and execution. |

**Questions for review:** Which supported frontend and operating-load envelopes govern the measurement? Does the existing retry policy bound only automatic attempts per command, concurrent accepted attempts, or additional cumulative retries? Does any existing availability requirement impose actor recovery after a stalled Store call? These are technical inputs for the SA/SE review; no human approval is inferred.

**Next step:** `chess-a0r.3.108.2` SA develops the concrete interface, timing and ordering proposal against these explicit TBRs; independent review follows. Escalate a public protocol or requirements change for the designated G2 decision.

## Change log

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-12-02 | Initial CR-53 draft requirement/measurement and verification trace; all cases Not Run. |
