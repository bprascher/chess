# CR-53 timeout requirements and measurement proposal

**Artifact:** CR53-SE-REQ-01 · **Version:** 0.3 · **Date:** 2026-12-02 · **Owner:** Systems Engineer · **Stance:** Engineer  
**Scope / status:** task `chess-a0r.3.108.4`, B17 acceptance (v0.2 was B16, v0.1 B15 `chess-a0r.3.108.1`). **Draft.** The CR-53 contract passed G2 (`chess-a0r.3.126`, relayed); this requirement text has not been independently checked, registered or baselined. The G2 line permits building on a branch and measuring; no merge, no closure of `chess-19w.7`, no risk acceptance. Local IDs are provisional until the verification/requirements owner registers them. All time and count figures are **untested estimates**. Superseded text is kept in the appendices. The timeout design is being revised in parallel (`chess-a0r.3.108.5`) and is not assumed here.

## Relayed decisions (2026-12-02)

Brian Prascher's words reached this author second-hand, through the decision beads. Verbatim from `chess-a0r.3.126`: "Retry design above: yes"; "Retry applies to: analysis-mark save only"; "I pass G2 for the CR-53 contract, items 12 to 15, with the retry design above (build on a branch and measure; no merge yet): yes". Earlier the same day: "Item 14: Yes, wait from the engine"; "Item 13: I'd like the app to automatically retry database calls when a busy signal is received; let's pin it at 5 retries over a 10 second period before informing the user that the database is busy and requiring them to manually invoke a retry -- does that work?" `chess-a0r.3.128` approved CR-55 and baseline B17 (a plan change, not a G2 pass).

| Item | Subject | Contract as passed | Treatment here |
|---|---|---|---|
| 12 | Public error | Outcome unknown gives new code `AnalysisGrantUnconfirmed` | R24 (replaces R02); encoding open (TBR-53-04) |
| 13 | Retry, analysis-mark save only | First try plus up to 5 retries, all within 10 s; each attempt waits up to about 1.5 s, about 0.2 s between; all busy gives "database busy" and manual retry | R13 to R18, R22; both v0.2 R05 variants withdrawn |
| 14 | Reply | Waits for the engine; screen limit about 25 s for live analysis and what-if only (10 s save + up to about 9 s engine worst case + margin); screen shows it is still working | R19 to R21, R25; R10 uses the former 14-W2 form |
| 15 | Values | Numbers are estimates; confirm by measurement on a branch before merge; 10 s is the starting value | Parameters below, all TBR |

**Condition on the pass:** the architect must still confirm that this one save can use a shorter database wait and that moves are not held up between retries. If either fails, the matter returns to Brian. Neither is confirmed in this document.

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

SA and SE independent reviews `.pm/CR-47-timeout-independent-SA-review-2026-12-02.md` and `.pm/CR-47-timeout-independent-SE-review-2026-12-02.md` returned candidate A for rework. Those reviews preceded the retry design; the deadline now has a starting estimate (below). The App SDD's 2 s mailbox wait, SQLite's 5 s busy timeout and the GUI's 10 s client timeout are estimates or distinct bounds; their sum does not establish a grant budget for all callers. Additional sources used in v0.2: B12 §2.2 (lost reply: “Retry the same operation; Store set is idempotent.”), architecture §5.5 and App SDD §6 (one transparent retry on `StoreBusy`), ANA-2 to ANA-4 and B12 §2.4 (post-game analysis), as read in CR53-SE-POS-01 §§2 and 4.

## Definitions and parameters

- **Grant request:** an eligible in-progress Training `LiveAnalysis` or `WhatIf` attempt under the existing CR-47 eligibility boundary. Saving its `analysis_used` latch is the **analysis-mark save**.
- **Grant operation:** everything the App does for one user command to obtain the grant, from before first enqueue to the grant result. It includes all attempts and gaps and excludes the engine.
- **Grant attempt:** one try at the analysis-mark save within a grant operation. **Busy result:** an attempt reports the database busy and not written (assumption A-53-01).
- **Acknowledged grant:** the actor returns success after the Store latch commit. Mailbox acceptance is neither commit nor success.
- **Unconfirmed (unknown) outcome:** the App cannot determine whether the latch committed; no rollback is implied. **`AnalysisGrantUnconfirmed`:** the new public error code for it.

| Parameter | Meaning | Starting value (untested estimate) | Status / owner / close by |
|---|---|---|---|
| `D_grant` | Maximum monotonic time of the grant operation; attempts and gaps do not reset it | about 10 s | TBR; App performance owner + SA + SE; measured and confirmed before merge |
| `R_auto` | Maximum automatic retries after the first attempt, per user command | 5 | Contract limit; whether 5 fit is measured before merge |
| `A_wait` | Maximum wait of one attempt for the database | about 1.5 s | TBR; as `D_grant`; SA confirms feasibility first |
| `G_retry` | Gap from a busy result to the next attempt | about 0.2 s | TBR; as `D_grant` |
| `E_max` | Worst-case engine time after acknowledgment | up to about 9 s | TBR; SA + SE; measured before merge (CR53R-10) |
| `D_screen` | Frontend reply time limit, live analysis and what-if only | about 25 s | TBR; frontend owner + SA; before merge, rechecked per frontend |
| `M_f`, `P_f`, `transport_f` | Margin, work before the grant, transport for frontend `f` | TBD | Frontend/interface owner + SA; before that frontend is accepted |

`R_auto`, `A_wait` and `G_retry` leave no slack: 6 x 1.5 s + 5 x 0.2 s = 10.0 s, before any mailbox wait, read or scheduling time `[INF]`. `D_grant` therefore governs, and fewer than 5 retries may run (TBR-53-02). `C_inflight` and `H_retry` remain withdrawn; their IDs and names are not reused. Timeout race arbitration and clock uncertainty must be specified before test.

## Proposed requirement records and scoped trace

All statements are **draft, not baselined**. Allocations are suggested and subject to SA confirmation. No controlled requirement, interface or verification catalog is changed here. R02 and R05 are retired (Appendix B).

| Provisional ID | Proposed statement | Source / rationale; proposed allocation | Verification method / level and pass criterion | Status |
|---|---|---|---|---|
| CR53-R01 | When an eligible grant attempt starts and no valid reply is received, the App shall return a timeout non-success at the App boundary no later than `D_grant` ms after that attempt starts. | B12 §2.3 and §3; bound the entire wait. App gateway/session boundary (suggested). | T / component: controlled monotonic clock; pre-enqueue, enqueue/reply boundary and stalled reply cases return by `D_grant`, accounting for predeclared clock tolerance and arbitration. | Draft; `D_grant` TBR (about 10 s, untested); Not Run. |
| CR53-R03 | For a grant attempt that ends without durable-grant acknowledgment, the App shall start zero engine searches for that attempt. | B12 §2.1; avoid unrecorded analysis. App gateway / engine boundary (suggested). | T / component and integration: spy records `search=0`, `progress=0`, and no `Allowed` audit for failed or timed-out attempt. Separate pre-enqueue and post-enqueue cases. | Draft; Not Run. |
| CR53-R04 | When the App processes a repeated grant request for an eligible game, the App shall preserve the monotonic latch semantics of D-138. | DAT-3 / D-138; B12 §§2.1–2.3; idempotence and no latch clearing. A repeat is user-issued or an automatic retry. Session/Store (suggested). | T / integration: after controlled late commit, a repeat does not clear true or produce a duplicate grant effect; journal `GameEnd` and Store match according to ordered terminal scenario. | Draft; outcome ordering subject to SA; Not Run. |
| CR53-R06 | The session actor shall have at most one analysis-grant Store write awaiting completion. | B12 §2.3 (grants serialized with terminal work in the session actor). Session actor (suggested). | T / integration (design case A7): barrier-held write plus further attempts; never two writes active; queued and waiting attempts recorded as evidence with no pass limit. | Draft; Not Run. |
| CR53-R07 | When the session actor receives a grant request after terminal processing of that game has begun, the App shall return a non-success result for that request. | B12 §2.2 terminal-before-grant; do not revive a completed game. Session actor (suggested). Note: a new analysis command issued after the game has finished is judged by the post-game rules (ANA-2 to ANA-4), needs no grant and may succeed; this record does not apply to it. | T / integration (design case A8): zero search and zero latch write for that request; a true latch stays true; final journal and Store row recorded. | Draft; Not Run. |
| CR53-R08 | When an analysis grant ends unconfirmed, each supported frontend shall show a message that states that analysis did not start and gives the user's next step where one exists. | NFR-9. Frontend/transport owners jointly; encoding and fallback TBD by SA. | T/D / system per supported frontend and older-client compatibility fixture: reviewed message shown; behavior on unsupported versions matches approved fallback. No next step is yet verified for a persistent stall. | Draft; frontend inventory, message and fallback TBD; Not Run. |
| CR53-R09 | While the Store call prevents the session actor from processing a grant, the App shall return a non-success for the affected attempt by `D_grant` at the App boundary. | B12 §3 bounded response; do **not** infer actor restart. App boundary (suggested). | T / integration (design case A9): hold Store/actor with barrier past `D_grant`; caller receives non-success, no search; a move is shown still blocked; release barrier for cleanup. | Draft; `D_grant` TBR; Not Run. |
| CR53-R10 | For each supported frontend with a command deadline, the time from command dispatch to display of the latest grant result shall fit within that deadline with a stated margin. | NFR-9 outcome; items 13 and 14. App/transport/frontend jointly (suggested). | A+T / system per frontend: `P_f + D_grant + E_max + transport_f + M_f <= D_screen`. With the estimates, about 10 + 9 leaves about 6 s for the other terms. Measured values and uncertainty recorded. | TBR values; Not Run. |
| CR53-R11 | The unconfirmed-grant message shall state that the game may be marked as having used analysis. | Split from v0.1 CR53-R08; NFR-9; B12 §2.1. Frontend/transport owners (suggested). | I / wire template and each supported frontend: statement present; no claim of rollback. | Draft; Not Run. |
| CR53-R12 | The unconfirmed-grant message shall state that other actions in the game may be delayed until saving finishes. | NFR-9; timeout design §4 (actor stall). Remove only if the actor stall is removed. Frontend/transport owners (suggested). | I / wire template and each supported frontend; A9 supplies evidence that a move is blocked. | Draft; Not Run. |
| CR53-R13 | For one user command that needs an analysis grant, the App shall make no more than `R_auto` automatic retries of the grant attempt, counted across all layers. | Item 13 contract; prevents the general one-retry rule (architecture §5.5) or a transport replay stacking on top. App gateway (suggested). | T / component, and dispatcher and transport once they exist: attempts at most 1 + `R_auto` per command; no hidden replay. | TBR values; Not Run. |
| CR53-R14 | The App shall start an automatic retry of a grant attempt only after the preceding attempt of that grant operation returns a busy result. | Item 13 ("when a busy signal is received"); R06. App gateway (suggested). | T / component: no retry after any other error, an unknown outcome or while an attempt is pending. | Draft; Not Run. |
| CR53-R15 | The App shall limit the database wait of each grant attempt to `A_wait`. | Item 13 contract. App/Store (suggested). | T+A / integration: held database lock; each attempt ends within `A_wait` plus predeclared tolerance. | TBR; SA confirmation pending; Not Run. |
| CR53-R16 | When a grant attempt returns a busy result and a retry is permitted, the App shall wait `G_retry` before starting that retry. | Item 13 contract. App gateway (suggested). | T / component, controlled clock: gap equals `G_retry` within predeclared tolerance. | TBR value; Not Run. |
| CR53-R17 | When every started grant attempt has returned a busy result and R13 or `D_grant` permits no further attempt, the App shall return `StoreBusy`. | Item 13 contract ("database busy"); reuse of the existing code (TBC, SA). App result mapping (suggested). | T / component and integration: lock held throughout, for both limit by count and limit by time; `StoreBusy`, zero searches. | Draft; A-53-01 TBC; Not Run. |
| CR53-R18 | When a grant operation returns `StoreBusy`, each supported frontend shall show a message that states that the database is busy and that the user must retry manually. | Item 13 contract; NFR-9. Frontend owners (suggested). | I+D / each supported frontend: both statements shown; a user retry starts a new grant operation. | Draft; Not Run. |
| CR53-R19 | When a live analysis or what-if grant is acknowledged, the App shall send the reply to that command only after the engine returns a result or a failure. | Item 14 contract. App gateway; protocol owner (`chess-a0r.3.14`). | T / integration: engine held; no reply before release; success and failure each give one reply. A failure leaves the latch set. | Draft; Not Run. |
| CR53-R20 | When a live analysis or what-if command is dispatched, each supported frontend with a command time limit shall wait `D_screen` for the reply before it ends the command. | Item 14 contract. Frontend/transport owners (suggested). | T / system per frontend: reply just inside the limit is shown; no reply ends the command at `D_screen` within tolerance. | TBR value; Not Run. |
| CR53-R21 | While a live analysis or what-if command awaits its reply, each supported frontend shall show that the command is still being processed. | Retry design as shown ("screen shows it is still working"); NFR-8 is related and unchanged. Frontend owners (suggested). | D / each supported frontend: indication present for the whole of a delayed save and a delayed search. | Draft; Not Run. |
| CR53-R22 | The App shall apply the automatic retry rule of R13 to R16 to no Store operation other than the analysis-mark save. | "Retry applies to: analysis-mark save only". App (suggested). | I+T / component: other Store writes keep their existing retry policy and database wait. | Draft; Not Run. |
| CR53-R23 | While a grant operation is waiting between grant attempts, the App shall process move commands for that game. | Condition on the G2 pass (moves not held up between retries). Session actor/gateway (suggested). | T / integration: move sent in a gap completes before the next attempt starts; if it ends the game, R07 applies. | Draft; SA confirmation pending; Not Run. |
| CR53-R24 | When a grant operation ends without the App knowing whether the Store latch committed, the App shall return `AnalysisGrantUnconfirmed`. | Item 12 contract; B12 §§2.1-2.3; replaces R02. App result mapping (suggested). | T / component and integration: expiry during enqueue, before submission, before commit, after commit/before reply, and lost reply; rollback never asserted. | Draft; encoding TBR; Not Run. |
| CR53-R25 | Each supported frontend shall apply `D_screen` to no command other than live analysis and what-if. | Item 14 contract ("only"). Frontend owners (suggested). | I+T / per frontend: other command limits unchanged. | Draft; Not Run. |

R13 limits retries per user command; it does **not** limit separate user commands. The number of senders waiting on a stalled actor is not bounded by any record here; repeated commands could fill the mailbox and fail moves `[INF]` (availability trace, TBR-53-03). DAT-7 lists the store-changing user actions that must be all-or-nothing; analysis is not in that list. The SE reads the list as its scope: an unconfirmed grant, or an engine failure after acknowledgment, can leave the game marked although no analysis was shown.

**Assumption A-53-01 (TBC, SA):** a busy result from the analysis-mark save means nothing was written (CR53R-11). If not shown, R17 must not be read as "not marked", and busy-after-doubt falls under R24.

## Disposition of the SE positions proposed text (CR53-SE-POS-01 §6)

| Proposed text | Disposition in v0.3 |
|---|---|
| `R_auto` = 0, exception to architecture §5.5 | Not applied; superseded by item 13. `R_auto` = 5. Architecture §5.5 and App SDD §6 still need an SA amendment for this one save |
| Withdraw `C_inflight`, `H_retry` | Applied (v0.2) |
| `D_grant` value TBR; independent of transport measurement | Applied; starting value about 10 s |
| R02 reword | Applied in v0.2; now retired in favour of R24 |
| R04, R06, R07 and R07 note, R08, R11, R12, R10 | Applied (v0.2); R04 note and R10 verification updated for items 13 and 14 |
| R05 exactly one attempt | Not applied; superseded by R13, R14 |
| R01, R03, R09 unchanged | Statements unchanged |
| §6.3 V53-04, V53-05, V53-07, TBR-53-01 split; no S12 case | Applied; V53-05 rewritten for retry |
| §5.1 W1 reply without waiting; §5.2 V1 provisional 7 s | Not applied; superseded by items 14 and 15 |

**R07 note:** A new analysis command issued after the game has finished is judged by the post-game rules (ANA-2 to ANA-4), needs no grant and may succeed. R07 does not apply to it, and R13 to R25 grant rules do not create a grant for it.

## Measurement plan — on a branch, before merge; protocol to approve before execution

1. **Owner/configuration:** App performance owner and SA identify release-candidate revision, supported frontend/transport list, supported OS/device/storage configurations, workload, clock source/resolution and instrument calibration/uncertainty. PM confirms baseline. All are TBC before the measurement protocol is approved; no facility or platform qualification is assumed.
2. **Measure stages:** instrument monotonic timestamps for command dispatch, grant start, enqueue accepted/failed, actor dequeue, Store read begin/end, writer queue/transaction begin/commit or failure, reply send/receive, timeout, transport response and frontend display. Record queue occupancy, concurrent games/requests, Store contention, warm/cold state and injected fault conditions. Correlate by opaque request ID without exposing paths or sensitive marker bytes.
3. **Scenarios:** normal and high supported load, full mailbox, delayed actor, Store read delay, SQLite busy/write delay, cancellation/disconnect, late commit, and stalled Store. Define representative load envelopes, sample size, repetitions, percentile/maximum decision rule and uncertainty **before running**. Owner: performance/verification owner with SA and SE; due before G2 budget approval. Unknown envelope or missing frontend means no validated bound for that case.
4. **Sequence (item 15):** the mechanism is built on a branch with adjustable parameters (`chess-a0r.3.108.10`, subject to its dependencies). First measure in-process, without transport; transport and CR53-R10 stay open until each frontend exists. Also record attempts per operation, per-attempt wait, gap, move latency during gaps and engine time from acknowledgment (cold start and kill point included). Nothing merges until the figures are measured and a human decision confirms or changes them.
5. **Budget construction:** confirm or revise `D_grant`, `A_wait`, `G_retry`, `E_max`, `D_screen` and component allocations from observed distributions plus justified queue, Store read/write, scheduler and measurement margins. Establish supported conditions and a deterministic timeout behavior even when a stage stalls indefinitely. Check the CR53-R10 inequality for each frontend when it can be measured and report overruns/outliers. Observed sample maxima are **not** proof of a hard worst-case bound; analytical assumptions or bounded mechanism evidence must be stated separately.
6. **Decision and configuration:** App/SA/SE propose the value and rationale; obtain the human decision, then baseline values and procedures before verification. A failed inequality, unsupported client or unexplained tail is an open finding, not permission to silently lengthen a client timeout or accept a risk. `chess-19w.7` also needs code, executed tests and independent review before it can close.

## Verification matrix — all provisional / Not Run

| ID | Method / level | Preconditions / stimulus | Observable pass criterion and trace |
|---|---|---|---|
| V53-01 | T / component | Inject clock and barrier; block mailbox acceptance; run (a) a mailbox-wait failure before the deadline and (b) expiry of the deadline during enqueue. | (a) Known pre-enqueue failure is non-success. (b) `AnalysisGrantUnconfirmed`. Both: duration ≤ `D_grant` plus predeclared tolerance; zero accepted actor messages and searches. CR53-R01, R03, R24. |
| V53-02 | T / component | Accept message, hold reply; exercise reply immediately before, at and after deadline under defined arbitration. | Exactly one result per attempt; late reply cannot turn timeout into success; timeout returns `AnalysisGrantUnconfirmed`; elapsed bound holds; no search/progress/Allowed for timed-out attempt. CR53-R01, R03, R24. |
| V53-03 | T / integration | Barrier before Store submission, before commit, and after commit/before reply; timeout and release each in separate fixture. | Each accepted timeout returns `AnalysisGrantUnconfirmed`; actual Store false/true matches controlled barrier observation, not assumed rollback; no false success; zero searches. CR53-R03, R24. |
| V53-04 | T / integration | Queue grant then terminal; terminal, then a grant request; late commit then repeat while live. Control: a new `WhatIf` on the finished game. | Successful acknowledgment precedes search; grant request after terminal returns non-success with zero search and latch write; committed true is never cleared; every completed terminal journal `GameEnd` equals intended persisted latch per approved ordering. Control follows post-game rules and writes no latch. Record event trace. CR53-R04/R07. |
| V53-05 | T / component + integration | Inject busy on 0 to 6 attempts, each other error, unknown outcome, and slow busy so that count or time ends the operation; concurrent commands and cancellation; dispatcher and transport replay once they exist; one other Store write under lock. | At most 1 + `R_auto` attempts; retry only after busy; each wait within `A_wait`, gap `G_retry`, operation within `D_grant`; all busy gives `StoreBusy`; unknown gives `AnalysisGrantUnconfirmed`; at most one grant write active; no search before acknowledgment; other writes unchanged. CR53-R06, R13 to R17, R22, R24. |
| V53-06 | T / integration | Hold Store indefinitely past `D_grant`; send a move; later release barrier. | Affected caller returns non-success by `D_grant`, zero search; move shown still blocked; do not claim recovery. Cleanup releases barrier. CR53-R09; evidence for R12. |
| V53-07 | I+A+T/D / system | Each supported frontend and version/fallback combination; unconfirmed outcome and terminal request. | Reviewed message states analysis did not start, next step where one exists, possible mark and possible delay, with no rollback claim; CR53-R10 inequality holds with recorded uncertainty; busy message states busy and manual retry. CR53-R08, R10 to R12, R18. |
| V53-08 | T / integration | Lock held for part of the operation; send a move during a gap; one run where the move ends the game. | Move completes before the next attempt; terminal case gives non-success, no later latch write or search. CR53-R07, R23. |
| V53-09 | T / integration | Acknowledge the grant; hold the engine, then return success and failure. | No reply before the engine outcome; exactly one reply; latch stays set. CR53-R19. |
| V53-10 | T+D+I / system per frontend | Delay save and search near and past `D_screen`; check another command's limit. | Indication shown while waiting; limit applies as stated to live analysis and what-if only. CR53-R20, R21, R25. |

Verification owner must allocate permanent IDs, finalize test configuration, fault injection, number of repetitions, clock tolerance, decision rule and artifact locations before execution. The parameter estimates may be used as declared branch fixtures; they are not verified values. No case is allocated for process exit during the grant write (design case S12): no CR-53 record traces to it, and existing Store coverage was not checked. No test or runtime measurement has been run. Verification supports specified behavior, not a power-loss, universal scheduling or full-availability claim.

## Actor stall and explicit residual

Approving the CR-53 contract does not accept the actor stall. Current source inspection reported by the reviews shows the actor awaits Store, and an accepted writer closure can continue after the caller stops waiting. Retries are started only after a busy result, so a stalled write is not retried. A caller response deadline is therefore not proof of bounded actor or Store recovery. No CR-47-specific recovery time or supported restart policy was found in the reviewed artifacts; NFR-8 addresses feedback during analysis and is not evidence of an actor-recovery bound. **TBR-53-03:** SA and SE trace the full applicable availability requirements (`chess-a0r.3.118`, incomplete; at least PLY-7 / TBD-30, the 2 s stop of a voided game, may be exposed) and define an observable diagnostic/support route before the stall is put to Brian; if a bounded actor recovery is required, route the added behavior/contract through change control. Do not classify this open issue as an accepted risk.

## Completeness and quality self-check

| Check | Result / action |
|---|---|
| B17 acceptance | 5 retries within 10 s, save only (R13, R01, R22); about 1.5 s and 0.2 s (R15, R16); busy and manual retry (R17, R18); unconfirmed (R24); reply waits (R19); about 25 s screen limit (R20, R25); estimates marked untested; positions text dispositioned; retired IDs not reused |
| Coverage | 23 live records (R01, R03, R04, R06 to R25); each has a proposed method. Cases V53-01 to -10. 0/23 verified. R11, R12 via V53-07. Project-wide orphan, duplicate and consumer coverage not analyzed |
| Verifiability | Timing oracles wait on measured parameters, tolerance and arbitration; "about" must become a number with tolerance before baseline |
| Singular/overlap | R01 and R09 overlap; R08 and R18 each join two message contents; R17 joins two stop conditions. For the independent reviewer |
| Gaps | No record for stop, newer request or takeback during the up to about 10 s save (CR53R-07; owner `chess-a0r.3.13`, not checked here). No message record for engine failure after acknowledgment beyond NFR-9. App SDD SEQ-APP-04 order (CR53R-12) belongs to SA |
| Authorization | Only this file edited. No code, tests, merge, gate action or risk acceptance. Author's own fresh check, **not independent** (`chess-a0r.3.108.6`) |

## Open items (TBD/TBR/TBC)

| ID | Item | Owner | Close by |
|---|---|---|---|
| TBR-53-01 | (a) Measurement protocol, envelope, tolerance, decision rule; confirm `D_grant`, `A_wait`, `G_retry`, `E_max`, `D_screen`. (b) Per-frontend `P_f`, transport, `M_f` (TBD) | (a) App performance owner + SA + SE; Brian confirms values. (b) Frontend/interface owner + SA | (a) Protocol before first run; values before merge. (b) Before each frontend is accepted |
| TBR-53-02 | Zero slack in the retry arithmetic; whether fewer than 5 retries within 10 s is acceptable in practice | SE + SA; Brian if a figure changes | Before merge |
| TBR-53-03 | Actor-availability obligations (including PLY-7 / TBD-30), diagnostic/support route, whether bounded recovery needs a separate decision (`chess-a0r.3.118`) | SA + SE | Before merge |
| TBR-53-04 | Wire encoding of `AnalysisGrantUnconfirmed`, consumers, old-client fallback; reuse of `StoreBusy` (TBC) | SA/interface and frontend owners | Before protocol baseline |
| TBR-53-05 | Permanent requirement/test IDs, frontend inventory, configuration, procedures | Verification owner + PM configuration owner | Before verification baseline and execution |
| TBC-53-07 | SA confirmations: shorter database wait for this save only; moves not held up between retries; A-53-01. Failure of either of the first two returns to Brian | SA | Before build relies on them |

TBR-53-06 (item 14) is closed by `chess-a0r.3.126`; confirmation of architecture §5.1 text stays with SA and the protocol owner. All dates are tied to events; no calendar date is set.

**Next step:** reconcile with the revised design (`chess-a0r.3.108.5`), then independent re-check (`chess-a0r.3.108.6`).

## Change log

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-12-02 | Initial CR-53 draft requirement/measurement and verification trace; all cases Not Run. |
| 0.2 | 2026-12-02 | `chess-a0r.3.108.4`: applied CR53-SE-POS-01 §6. R02, R04–R08, R10 reworded; R11, R12 added; `C_inflight`, `H_retry` withdrawn; new error code (item 12, TBC); no deadline value, measure first (item 15); retry (13) and reply wait (14) carried as TBR with both alternatives; V53-01 to -07 updated; TBR-53-06 added. All cases Not Run. |

| 0.3 | 2026-12-02 | `chess-a0r.3.108.4` (B17): G2 retry contract applied. R02 and both R05 variants retired; R13 to R25 and V53-08 to -10 added; parameters given untested starting values; R10 takes the reply-waits form; positions text dispositioned. All cases Not Run. |

## Appendix A: superseded v0.1 rows (history only, not in force)

Verbatim v0.1 table rows that v0.2 replaced (only the ID cell is prefixed "v0.1"). The v0.1 definitions of `R_auto`, `C_inflight`, `H_retry` and `D_grant` are summarised in the definitions above and the change log. Section references to "IF-CR47-01" mean B12.

### Requirements

| Provisional ID | Proposed statement | Source / rationale | Verification | Status |
|---|---|---|---|---|
| v0.1 CR53-R01 | When an eligible grant attempt starts and no valid reply is received, the App shall return a timeout non-success at the App boundary no later than `D_grant` ms after that attempt starts. | IF-CR47-01 §2.3 and §3; bound the entire wait. App gateway/session boundary (suggested). | T / component: controlled monotonic clock; pre-enqueue, enqueue/reply boundary and stalled reply cases return by approved `D_grant`, accounting for predeclared clock tolerance and arbitration. | Draft; `D_grant` TBD; Not Run. |
| v0.1 CR53-R02 | When a grant request times out after actor acceptance and before a successful acknowledgment reaches the caller, the App shall classify the Store commit outcome as unknown to that caller. | IF-CR47-01 §§2.1–2.3; writer may continue after caller timeout. App result mapping / transport (suggested). | T / integration: barrier before Store submission, before commit, and after commit/before reply; timeout outcome is unknown in each; observed final Store state may differ and is never asserted as rollback. | Draft; public representation TBR; Not Run. |
| v0.1 CR53-R03 | For a grant attempt that ends without durable-grant acknowledgment, the App shall start zero engine searches for that attempt. | IF-CR47-01 §2.1; avoid unrecorded analysis. App gateway / engine boundary (suggested). | T / component and integration: spy records `search=0`, `progress=0`, and no `Allowed` audit for failed or timed-out attempt. Separate pre-enqueue and post-enqueue cases. | Draft; Not Run. |
| v0.1 CR53-R04 | For each accepted grant retry while the game remains eligible, the App shall preserve the monotonic Store latch semantics of D-138. | DAT-3 / D-138; IF-CR47-01 §§2.1–2.3; idempotence and no latch clearing. Session/Store (suggested). | T / integration: after controlled late commit, retry does not clear true or produce a duplicate grant effect; journal `GameEnd` and Store match according to ordered terminal scenario. | Draft; outcome ordering subject to SA; Not Run. |
| v0.1 CR53-R05 | For one user command, the App shall limit automatic grant retries to at most `R_auto` attempts after the initial attempt. | IF-CR47-01 §2.3 existing bounded App request policy. App request owner (suggested). | T / component: count attempts for each error and timeout case; `attempts ≤ 1 + R_auto`; no reset after hidden transport retry. | Draft; `R_auto` TBD and relation to existing policy TBR; Not Run. |
| v0.1 CR53-R06 | For a game, the App shall limit concurrently outstanding grant attempts to `C_inflight`. | Derived from serialized grant/terminal contract; prevents an unspecified concurrency assumption. Session actor/gateway (suggested). | T / integration: barrier-held prior attempt plus concurrent retry attempts never exceed approved `C_inflight`; rejected/deferred attempts do not start search. | Draft; `C_inflight` TBD; no new concurrency contract approved; Not Run. |
| v0.1 CR53-R07 | When a retry is processed after the game has become terminal, the App shall return non-success for that retry. | IF-CR47-01 §2.2 terminal-before-grant; do not revive a completed game. Session actor (suggested). | T / integration: controlled terminal-before-retry ordering yields no retry acknowledgment or search; record final journal and Store latch. | Draft; Not Run. |
| v0.1 CR53-R08 | When an unknown-outcome grant result is presented, each supported frontend shall identify the failed request and an actionable next step without claiming that the Store write was rolled back. | NFR-9 and IF-CR47-01 §2.1. Frontend/transport owners jointly; interface encoding and fallback TBD by SA. | T/D / system per supported frontend and older-client compatibility fixture: exact reviewed mapping shown, next action available, no rollback claim; unsupported-version behavior matches approved fallback. | Draft; frontend inventory, message and fallback TBD; Not Run. |
| v0.1 CR53-R09 | While the Store call prevents the session actor from processing a grant, the App shall return a non-success for the affected attempt by `D_grant` at the App boundary. | CR-47 bounded response; do **not** infer actor restart. App boundary (suggested). | T / integration: hold Store/actor with barrier past approved `D_grant`; caller receives non-success, no search; release barrier for cleanup. Record actor still blocked while held. | Draft; `D_grant` TBD; Not Run. |
| v0.1 CR53-R10 | For each supported frontend, the App-to-frontend timeout allocation shall leave at least `M_f` ms between the latest grant timeout result and that frontend's command deadline `D_client,f`. | Derived from NFR-9 user outcome: caller needs time to receive actionable result; no claim current GUI estimate applies to other frontends. App/transport/frontend jointly (suggested). | A+T / system: for each reviewed frontend, `D_grant + transport_budget_f + M_f ≤ D_client,f`; measured transport allowance and uncertainty recorded. If inequality cannot be evidenced, requirement remains open. | Draft; all parameters and supported set TBD; Not Run. |

### Verification cases

| ID | Method / level | Preconditions / stimulus | Pass criterion |
|---|---|---|---|
| v0.1 V53-01 | T / component | Inject clock and barrier; block mailbox acceptance; advance to approved deadline. | Known pre-enqueue failure is non-success; total duration ≤ `D_grant` plus predeclared measurement tolerance; zero accepted actor messages and searches. CR53-R01/R03. |
| v0.1 V53-02 | T / component | Accept message, hold reply; exercise reply immediately before, at and after deadline under defined arbitration. | Exactly one result per attempt; late reply cannot turn timeout into success; elapsed bound holds; no search/progress/Allowed for timed-out attempt. CR53-R01–R03. |
| v0.1 V53-03 | T / integration | Barrier before Store submission, before commit, and after commit/before reply; timeout and release each in separate fixture. | Each accepted timeout reports unknown; actual Store false/true matches controlled barrier observation, not assumed rollback; no false success; zero searches. CR53-R02/R03. |
| v0.1 V53-04 | T / integration | Queue grant then terminal, terminal then retry, and late commit then retry while live. | Successful acknowledgment precedes search; terminal-before-retry returns non-success; committed true is never cleared; every completed terminal journal `GameEnd` equals intended persisted latch per approved ordering. Record event trace. CR53-R04/R07. |
| v0.1 V53-05 | T / component + integration | Inject repeated errors, hidden transport replay, concurrent retries and cancellation. | Count `≤ 1 + R_auto` per command and at most `C_inflight` outstanding per game; horizon ≤ `H_retry` once approved; no unbounded automatic loop, duplicate success or search before acknowledgment. CR53-R05/R06; horizon proposed, acceptance TBR. |
| v0.1 V53-06 | T / integration | Hold Store indefinitely past `D_grant`; later release barrier. | Affected caller returns non-success by approved bound, zero search; record that actor remains unavailable during the hold and do not claim recovery. Cleanup releases barrier. CR53-R09. |
| v0.1 V53-07 | A+T/D / system | Each supported frontend and version/fallback combination; unknown outcome and terminal retry. | Failure and reviewed next step displayed without rollback claim; approved timeout/transport/client allocation inequality holds with recorded uncertainty. CR53-R08/R10. |

### Open items

| ID | Item | Owner | Close by |
|---|---|---|---|
| v0.1 TBR-53-01 | Supported operating envelope, measurement protocol, `D_grant`, `D_client,f`, `M_f`, clock tolerance and decision rule | App performance owner + SA + SE; human where gate requires | Before G2 package. |
| v0.1 TBR-53-02 | Meaning of existing bounded retry policy; `R_auto`, `C_inflight`, `H_retry`, separate user commands and terminal retry | App design owner + SE; interface owner | Before G2 package. |
| v0.1 TBR-53-04 | Accurate public error encoding, all frontend consumers and old-client fallback | SA/interface and frontend owners | Before G2 package. |

## Appendix B: rows retired in v0.3 (history only, not in force; IDs not reused)

| Provisional ID | Proposed statement | Source / rationale | Verification | Status at v0.2 |
|---|---|---|---|---|
| v0.2 CR53-R02 | When `D_grant` expires before the App has a grant result, the App shall return `AnalysisGrantUnconfirmed` to report the Store commit state of that attempt as unconfirmed. | B12 §§2.1–2.3; item 12; writer may continue after the caller stops waiting. App result mapping (suggested). | T / component and integration: expiry at every stage, including during enqueue, before Store submission, before commit, and after commit/before reply, returns the code; observed final Store state may differ and is never asserted as rollback. | Draft; code TBC (item 12); `D_grant` TBD; Not Run. |
| v0.2 CR53-R05 (variant N, TBR) | For one user command that needs an analysis grant, the App shall make exactly one grant attempt. | B12 §2.3 permits, and does not require, a retry; item 13 alternative 13-N. App request owner (suggested). | T / component, and dispatcher and transport once they exist: exactly one attempt for every error and timeout; slow `Busy` with the deadline above and below the lock wait (design case A6). | Draft; **TBR item 13**; Not Run. |
| v0.2 CR53-R05 (variant Y, TBR) | For one user command that needs an analysis grant, the App shall make no more than one automatic retry, only after the first attempt returns `StoreBusy`. | Architecture §5.5; App SDD §6; item 13 alternative 13-Y. App request owner (suggested). | T / component, and dispatcher and transport once they exist: attempts ≤ 2 per command, 1 for every other error; no hidden replay in another layer; whole operation ends by `D_grant`. | Draft; **TBR item 13**; Not Run. |
