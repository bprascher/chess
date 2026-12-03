# CR-47 `analysis_used` durable grant and terminal ordering contract

**Artifact:** System Architect design condition, v1.0  
**Date:** 2026-12-01  
**Baseline:** B12  
**Tracker:** `chess-19w.6`  
**Decision / gate:** Brian approved CR-47 G3 Option A (`chess-a0r.29`); gate `chess-d22` is resolved with this design condition. This artifact does not pass another gate or close the finding.  
**Stance:** Architect specification; no independent Review Board pass.  
**Skills applied:** architecture-governance, interface-contracts, decision-records.

## 1. Scope and authority

This specifies how a successful Training analysis grant is durably recorded and carried into live or synthesized terminal `GameEnd`. It implements the meaning already approved by DAT-3 and D-138: `analysis_used` is a monotonic Store latch, and the Store row is the only durable record of a Training grant before `GameEnd` exists.

Brian's Option A approval authorizes the controlled handoff condition. It does not authorize changing DAT-3, the meaning or schema of `GameEnd`, Store latch semantics, or unrelated analysis flows. Existing `GameEnd.analysis_used` is the persisted carrier; Store finalization continues to OR the request with the row. No new persistent field, journal record, or Store public method is proposed.

**Observed inputs:**

- DAT-3 requires storing per game whether analysis was used (`docs/requirements.md` §5).
- D-138 says `analysis_used` is a latch; `set_analysis_used` is the only durable record of a Training grant until `GameEnd`; it must not be cleared by finalization (`docs/architecture.md` §D-138; `chess-a0r.3.52`).
- The Store API's `set_analysis_used` transaction requires `in_progress`, sets true, and is idempotent; it returns `InvariantViolated` for a final row with false, while true stays `Ok` (`crates/chess-store/src/repo/game.rs`; Store SDD §3.7.2 dated note).
- Current `EngineGateway` logs and continues after latch failure; `run_session` and terminal replay synthesis currently set `FinalizeInputs.analysis_used = false` (`crates/chess-app/src/gateway.rs`, `session.rs`).
- The session actor serializes its own terminalization and handles messages through a bounded mailbox; the gateway's current direct Store sink is outside that actor (`session.rs`, `gateway.rs`).
- CT-APP-AU-01..05 are proposed and Not Run (`.pm/CR-47-analysis-used-SE-trace-B12.md`).

**Out of scope:** modifying controlled requirements, either SDD, RVTM or verification baseline; code/test changes; changing analysis policy, search semantics, the stored Boolean's meaning, Store API, journal schema/version, or post-game analysis semantics; closing FIND-APP-A-REV-001; release or risk acceptance.

## 2. Proposed contract — Architect

### 2.1 Meaning of successful grant and linearization point

For an eligible in-progress Training game, a grant is successful only when the Store's `set_analysis_used(game)` transaction has committed true and the session actor has acknowledged that commit to `EngineGateway`. The Store transaction commit is the **durable linearization point**. The actor reply is the **grant acknowledgment point** visible to the gateway; it must be sent only after that commit.

The gateway must await this acknowledgment before it starts `Engine::search`, emits search progress, or returns an accepted/success response to the caller. Engine handle selection may happen first so an unavailable engine does not unnecessarily set the latch. An internal audit record must not be interpreted as a user-visible grant acknowledgment; record `Allowed` only after durable grant acknowledgment, or distinguish a pending/failed audit status.

Once the Store commit succeeds, the latch remains true even if the engine search later fails, is preempted, is cancelled, or the caller disconnects. Clearing it would violate D-138. A response lost after commit is an **unknown outcome** to the caller, not a rollback: the caller may retry idempotently; it must not infer that the grant failed or clear the latch.

### 2.2 Serialization with terminalization

The existing App boundary does not serialize `EngineGateway`'s direct Store write with terminal work in `GameSession`. A DB write followed by a gateway acknowledgment is insufficient by itself: terminalization could read false/build a false `GameEnd` before that write, or a concurrent grant could commit after the journal append but before Store finalization.

**Recommended mechanism:** route every eligible grant request through the owning session actor, using a crate-private request/reply message (candidate shape `GrantAnalysis{kind: LiveAnalysis|WhatIf, reply}`). The same actor already serializes game commands and terminal persistence. The actor re-evaluates the specific action against its current `GameContext`; the gateway's earlier snapshot is not sufficient to authorize a grant after the game has changed state.

| Ordering in actor mailbox | Required result |
|---|---|
| `GrantAnalysis` is handled before terminal command | Actor rechecks the live Training/in-progress state; calls `Store::set_analysis_used`; after commit it replies success. The terminal handler then reads the durable latch and writes `GameEnd(true)`. |
| Terminal command is handled before `GrantAnalysis` | Actor completes terminal journal/store work and exits. The queued/later grant receives closed/final-state failure; gateway does not start search and returns no success. No false `GameEnd` may be followed by a successful grant acknowledgment. |
| Store grant write fails | Actor replies failure; no success acknowledgment or engine search/progress. The terminal command may proceed afterward only with the Store's actual latch state; no successful grant has been promised. |
| Store outcome commits but actor reply is lost/times out | Gateway does not start search or report success. Retry the same operation; Store set is idempotent. If terminalization wins before retry is processed, retry fails as late and no success is reported. |

`GameSession` terminalization must obtain the persisted `analysis_used` value from `Store::get_game` immediately before assembling/appending `GameEnd`. The actor serialization means a previously acknowledged grant is already committed and included; a later grant cannot be acknowledged until terminal handling finishes. Do not source the terminal value from the gateway's cache or an unsynchronized snapshot. Apply this to both `persist_step` and `finalize_terminal_replay` that synthesizes a missing `GameEnd`.

For terminal replay, there is no live writable session actor. Read the Store latch before appending the synthesized `GameEnd`. If that read fails, append no `GameEnd` and leave the existing terminal facts/journal available for retry. Under the existing policy, an in-progress game not live in this process is `Suspended`; LiveAnalysis/WhatIf is not allowed for that state, and the journal writer lock prevents another writer from concurrently finalizing the same game. Verify this assumption against the actual resume/lock path in implementation review.

The existing Store `finalize_game` OR behavior remains the backstop, not a substitute for a correct journal payload. A true Store row with false `GameEnd` still fails rebuild parity.

### 2.3 Grant interface card — IF-CR47-01 (private App contract)

| Field | Contract |
|---|---|
| Provider / consumer | Provider: owning `GameSession` via `SessionRegistry` / mailbox. Consumer: `EngineGateway`. Store remains the durable record owner. Drivers: DAT-3, D-138; verification CT-APP-AU-01, 04, 05. |
| Operation | Candidate crate-private `grant_training_analysis(game_id, kind) -> Result<DurableGrant, GrantError>` implemented by `SessionRegistry` by finding the writable `SessionHandle` and sending `GrantAnalysis{kind, reply}` to its actor. `kind` identifies the exact `LiveAnalysis` or `WhatIf` policy action. `DurableGrant` is an acknowledgment token/value meaning the Store commit completed; shape is internal. |
| Preconditions | The caller has passed current `Policy::check`; the purpose is an eligible in-progress Training `LiveAnalysis` or `WhatIf`; the session is live/writable and has not begun terminal persistence. The actor rechecks that exact action against its current state; a stale gateway snapshot is not authority. |
| Success | Store latch committed true; actor replies; only then may gateway begin engine search/emit progress/return acceptance. Repeat grant is idempotent. |
| Failure | Policy/state denial remains denial. Mailbox closed, terminal-in-progress/final, Store error, or request timeout yields a non-success result; do not call engine. Preserve Store's typed error internally. Map to an existing App error response if one accurately represents transient/unavailable storage; otherwise raise a separate public-error/API change for change control. Do not convert a storage failure into policy denial or silently log-and-continue. |
| Retry | Caller may retry after transient Busy/Unavailable using the same game and grant operation. Retry never clears a committed latch. Mailbox timeout may have an unknown commit outcome; retry re-enters the actor and is idempotent. No retry on terminal/final state. Bound retries by existing App request policy; do not invent an unbounded loop. |
| Concurrency | Every eligible grant attempt, including repeats after a prior true latch, passes through the session actor for current-state validation and terminal ordering. The session actor mailbox is the per-game serialization point for grant vs live terminalization. Gateway-local `analysis_latches` is at most a performance hint and may not skip actor validation or bypass Store confirmation. |
| Versioning / persistence | No public Store signature, protocol field, journal field, or stored schema change proposed. The private gateway-to-registry/actor route and terminal input sourcing change. |

### 2.4 Eligible analysis and scope boundary

The persisted latch applies to a Training grant while the game is in progress, which matches D-138's “grant at training time” and the Store's rule refusing a previously false terminal row. `LiveAnalysis` and in-progress Training `WhatIf` are included. Free analysis, Strict analysis, background evaluation, and finished-game `WhatIf`/post-game analysis are not newly redefined by CR-47.

The current gateway's condition also attempts `set_analysis_used` for Training `WhatIf` on a finished game; the Store rejects it when the row's latch is false, while the gateway proceeds. **OQ-CR47-01:** confirm with PM/SE that finished-game WhatIf is outside the persisted Training-grant contract under existing D-138. If Brian's approved Option A was intended to include finished-game WhatIf, the current Store rule and stored meaning conflict; stop implementation and raise a CR/scope decision rather than altering final-game semantics under CR-47.

## 3. Failure behavior and terminal/replay table

| Failure point | Durable state / response | Required recovery behavior |
|---|---|---|
| Engine handle cannot be obtained before grant | No latch write; engine error; no grant acknowledgment. | Caller may retry under existing engine retry policy. |
| Actor mailbox is full, closed, or times out before acknowledgment | No grant success and no engine search. Store commit may be unknown on timeout. | Return non-success; retry is idempotent if still live. Do not claim no write occurred after an ambiguous timeout. |
| `set_analysis_used` returns error | No grant acknowledgment; no engine search/progress; return mapped storage failure. | On retry, actor performs the same idempotent Store operation. Terminalization may proceed but must use persisted latch value. |
| Grant commit succeeds, search then fails/preempts | Latch remains true; grant had been durably acknowledged before search; search response is failure/preempted. | Do not clear; terminal `GameEnd` must be true. |
| Terminal path reads Store latch and read fails, before `GameEnd` append | No `GameEnd` append. Prior journal facts remain durable as written; terminalization reports failure and the actor/session follows existing failed-finalization/recovery handling. | Resume/replay retries the read and synthesis; do not synthesize false by default. |
| `GameEnd(true)` append succeeds; Store finalization fails | Journal has the durable true fact; Store remains pending/possibly queued per existing Store behavior. | Existing journal replay/reconciliation applies true; do not rewrite false or acknowledge final completion. |
| Terminal replay finds existing `GameEnd` | Use the persisted payload as source; Store replay maps that Boolean and finalization OR remains in force. | Do not synthesize a replacement record or source from a stale in-memory value. |

Store failure remains visible to the analysis caller. There is no “best effort” grant path. A failed or unknown write cannot be turned into successful analysis by continuing the engine request. This resolves the specific §11.1 conflict only in the proposed controlled App amendment; §11.1 itself is not edited here.

## 4. Verification trace to CT-APP-AU-01..05

All IDs and cases below remain **proposed, Not Run**. This contract makes their setup and pass/fail observations concrete; SE must register them in the controlled verification source after the design condition is accepted.

| ID | Contract element and setup | Pass criteria / evidence |
|---|---|---|
| CT-APP-AU-01 | Training `LiveAnalysis` and in-progress `WhatIf`; observe actor grant request, Store commit completion, gateway search start/first progress, final `GameEnd`, and Store row. Include no-grant control. | For each eligible grant, Store commit precedes actor acknowledgment, which precedes search/progress; if acknowledgment precedes terminal handling then `GameEnd.analysis_used` and final Store row are true. No-grant control stays false. Capture ordered events and journal/Store values. |
| CT-APP-AU-02 | Terminal replay/synthesis with prior Store latch true and false; force Store read failure before synthesis. | True fixture synthesizes `GameEnd(true)`, false fixture `GameEnd(false)`; read failure appends no `GameEnd` and leaves retryable terminal facts intact. Capture journal before/after and Store row. |
| CT-APP-AU-03 | Rebuild an empty Store from journals with `GameEnd(true)` and `GameEnd(false)`; replay same journal again. | Rows match their payload booleans; repeated apply does not change either; zero payload/row mismatch. |
| CT-APP-AU-04 | Inject `set_analysis_used` failure and mailbox timeout/closed failure before grant acknowledgment. | Gateway returns non-success and engine spy observes zero `search` calls and zero progress. For an ambiguous timeout after commit, no success/search occurs for that attempt; retry either gets idempotent success while still live or fails terminal, with no false success. |
| CT-APP-AU-05 | Deterministically queue grant-before-terminal and terminal-before-grant; also grant commit/reply timeout and finalization failure/replay. | Grant-before-terminal: commit < ack < terminal `GameEnd(true)`. Terminal-before-grant: no grant ack/search; `GameEnd` reflects committed latch. No schedule yields success ack followed by `GameEnd(false)`. Preserve event/lock trace and journal/Store manifests. Existing SE proposal specifies 100 repetitions per ordering as a stability check, not statistical reliability evidence. |

The tests need controllable hooks at the Store commit/response boundary and at actor message ordering; these are verification seams, not a request to add any public interface. Existing fault injection may be reused if it can express the exact boundary. If it cannot, implementation author must propose a scoped failpoint change through the SWE gate; do not silently widen this task.

## 5. Alternatives and recommendation

| Option | Mechanism | Assessment |
|---|---|---|
| **A. Session actor is the grant/terminal sequencer (recommended)** | Send a crate-private grant message through the existing `SessionHandle`; actor persists the latch and acknowledges; terminal handling reads the durable Store latch in the same actor order. | Aligns with existing per-game actor serialization and Store durability. Requires internal App wiring/message changes but no Store public API or stored-format change. Confidence: **Medium**; the mailbox and resume/replay integration need implementation review and CT-APP-AU evidence. |
| **B. Independent Store latch plus terminal-time Store read** | Gateway writes Store directly; session/replay reads row just before appending `GameEnd`. | Rejected: a concurrent grant can commit after the terminal read or after the journal append and before Store finalization. This does not meet the no-acknowledged-grant/false-GameEnd invariant. |
| **C. Shared per-game mutex outside the actor** | Gateway and all terminalization/replay paths acquire one app-owned async lock around latch/append/finalize boundaries. | Could serialize but adds a second concurrency mechanism and lock-order/deadlock surface; it must cover every path/process and survive timeout/cancellation. No existing shared lock was found. Less simple than the actor mailbox. |

Recommendation is Option A with the eligibility scope in §2.4. The durable Store latch remains authoritative; the actor orders access and terminalization. No architecture decision selects a new storage format or public API.

## 6. Interface and SDD impact / change-control check

| Artifact/interface | Proposed impact | Authority / change boundary |
|---|---|---|
| `Store::set_analysis_used` | Reuse unchanged; no semantic/API change. | D-138 and existing Store contract. |
| Private `AnalysisUsedSink` | Keep the crate-private result contract if possible, but route implementation through `SessionRegistry`/`SessionHandle`, not direct `Store`; timeout/closed conditions must preserve typed failure. | Internal App interface/wiring change. If the implementation requires a new public Store or protocol error/type, stop and raise CR/scope change. |
| `SessionHandle` mailbox | Add a crate-private grant message/reply handled in actor order with terminal commands. | Internal App interface change. This appears necessary to meet the approved ordering condition; PM must confirm it is within CR-47 before `.19w.3`. If not, hold and return for change control. |
| `GameEnd` assembly, live and synthesized replay | Populate `analysis_used` from durable Store latch read immediately before record assembly; never default false on read error. | Existing Boolean field; no journal format change proposed. Update App SDD under CR-47 only after approval. |
| App SDD | Reconcile §7.2/§11.1 and §11.5: failed latch persistence blocks grant; grant linearization and actor ordering as above; terminal/replay source is Store latch; post-game WhatIf boundary clarified. | Controlled amendment required under CR-47; no edit in this artifact. |
| Requirement/RVTM | DAT-3 remains unchanged; SE trace registers proposed allocation and CTs after approval. | No controlled edit in this artifact. |

**Scope conclusion:** no public API, Store signature, persisted schema, or protocol change is required by the proposed contract. A private App mailbox/wiring change is required to close the race. This is directly tied to CR-47's approved failure/ordering condition, but PM must verify it is within the B12 CR-47 baseline before dispatch. If not, stop: do not substitute the unsafe Option B or widen scope silently.

## 7. Gate and review posture

The persisted Boolean meaning is a one-way stored-data decision already approved at G3 by Brian's Option A. This artifact is the requested implementation contract condition, not a new human gate and not evidence that the implementation is safe. No new `GATE-` record or approval is claimed. Before implementation the PM should confirm the private interface change is inside CR-47, SE should confirm DAT-3 trace and the post-game WhatIf boundary, and SWE should classify/design the exact App-internal mailbox/error mapping.

No Review Board pass is included: this is the Architect's constrained contract proposal under an already-resolved human G3 decision. An independent SWE review remains in the baseline sequence.

## 8. Assumptions, open questions, and unverified scope

| ID | Item | Validation / owner |
|---|---|---|
| ASM-CR47-01 | All eligible live Training analysis grants can be routed through the owning `SessionHandle`; session mailbox order is the existing authority for terminalization. | SWE to map gateway construction, session creation, and all terminal paths before implementation; PM to confirm scope. |
| ASM-CR47-02 | A Store row read immediately before `GameEnd` is sufficient when all live grants are sequenced by the actor, and terminal replay runs under the exclusive journal writer/recovery path. | SWE/independent Reviewer verify live and resume/replay paths, including second-process policy and journal lock. |
| OQ-CR47-01 | Does approved Option A cover Training `WhatIf` on a finished game? Store refuses setting a false latch on a final row; D-138 note describes grant at in-progress time. | PM/SE reconcile from approved CR/G3 package. If yes, return to Brian/change control; do not mutate final row semantics here. |
| OQ-CR47-02 | Which existing public App error represents a Store latch failure to the gateway caller? | SWE trace existing dispatch/error mapping. If none accurately represents StoreBusy/Unavailable, change control is required for a new public error. |

**Unverified:** no tests, builds, timing experiments, failure injection, concurrency execution, runtime traces, or released-journal inventory were performed. The source citations are read-only observations of the shared working tree and may be uncommitted; SWE must recheck the accepted implementation baseline. No durability claim beyond the existing Store transaction contract is made.

## 9. Acceptance criteria disposition

| Criterion | Status | Evidence / open condition |
|---|---|---|
| Linearization point and durable latch before success | Specified | §2.1: Store transaction commit, followed by actor reply; search/progress and success cannot precede it. |
| Store write failure behavior | Specified | §§2.3, 3: no acknowledgment or engine search; return visible failure; ambiguous timeout is retried idempotently without clearing. Exact App error mapping is OQ-CR47-02. |
| Ordering with terminalization and replay | Specified, implementation confirmation pending | §2.2 and §3: actor mailbox serialization; Store latch read before live/synthesized `GameEnd`; failure prevents false synthesis. Validate exclusive replay path under ASM-CR47-02. |
| Interfaces, SDD impact, retry behavior | Specified with scope guard | §§2.3, 6: private App routing change; existing Store API and journal field; public error/API changes require CR escalation. |
| CT-APP-AU-01..05 trace | Specified | §4 maps each case to exact event order and evidence; all remain proposed/Not Run until SE registers them. |
| Escalate out-of-scope changes | Specified | §§2.4, 6, 8: finished-game WhatIf and public error/interface changes are explicit holds requiring PM/SE or human change control; no silent scope expansion. |
| No controlled edit or implementation | Met | This is a private `.pm` design artifact only; no controlled docs, source, tests, finding status, or gate status changed. |

