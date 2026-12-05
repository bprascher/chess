# CR-53 timeout requirements and measurement proposal

**Artifact:** CR53-SE-REQ-01 · **Version:** 0.9 · **Date:** 2026-12-04 · **Owner:** Systems Engineer · **Stance:** Engineer

**Scope / status:** applies the requirement-side changes of design CR53-SA-ARCH-01 **v0.5** section 13 (Q-1 to Q-16; read at sha256 prefix `468bf53b`) and the targeted re-check `.pm/REVIEW-2026-12-03-CR53-CR56-REV01.md` section 1 (RC-01 to RC-08), and completes the availability trace of `chess-a0r.3.118`. **Draft. Not checked** (`chess-a0r.3.108.9` or a fresh checker), registered or baselined; this text has no approval of its own. The CR-53 contract passed G2 and the two stop and end reply rules (R35, R36 behaviour) passed G2; every message format and wire shape is TBR. Build on a branch and measure; no merge, no closure of `chess-19w.7`, no stall or risk accepted. Local IDs are provisional. All time and count figures are **untested estimates**. **v0.7** applies Brian's timeout answers 1 to 5 of 2026-12-04 (`chess-a0r.3.108`). **v0.8** applies section 13.1 (Q-17 to Q-23) of design v0.6 (read at sha256 prefix `331b7090`; not checked). Replaced v0.5 text is in Appendix D and replaced v0.6 text in Appendix E and v0.7 text in Appendix F.

## Relayed decisions (2026-12-02 and 2026-12-03)

Brian Prascher's words reached this author second-hand, through the decision beads. Verbatim from `chess-a0r.3.126`: "Retry design above: yes"; "Retry applies to: analysis-mark save only"; "I pass G2 for the CR-53 contract, items 12 to 15, with the retry design above (build on a branch and measure; no merge yet): yes". Earlier the same day: "Item 14: Yes, wait from the engine"; "Item 13: I'd like the app to automatically retry database calls when a busy signal is received; let's pin it at 5 retries over a 10 second period before informing the user that the database is busy and requiring them to manually invoke a retry -- does that work?" `chess-a0r.3.128` approved CR-55 and baseline B17 (a plan change, not a G2 pass).

2026-12-03, relayed in `chess-a0r.3.138` as replies to a numbered list, verbatim: "5. A" and "6. Yes, my CR-53 G2 covers the new chess-store method". The bead records the questions as: "5 CR-53 live analysis: the 25 s limit runs until the engine's first result. 6 CR-53 G2 covers chess-store set_analysis_used_within." Answer 5 chose option A of design section 6.2. Not covered by either answer: any stall or PLY-7 breach, any merge, a shorter wait for the preceding read, stopping retries on a user stop or stale request, and any CLI exit class.

Later on 2026-12-03, recorded second-hand in bead comments (a direct quote governs over the gloss):

| Ref | Recorded words | Covers | Does not cover |
|---|---|---|---|
| Decision 3 (`chess-a0r.3.108`) | reply "A" | Both test-only seams (`chess-store` failpoint, tokio `test-util`) | Any non-test use |
| Decision 4 (`chess-a0r.3.108`, `.108.14`) | "I pass G2 for the two stop and end reply rules; formats later" | CR53-R35 behaviour (for a Training grant the text says the game may be marked: R39) and CR53-R36 behaviour | Message formats and wire shapes (TBR, `chess-a0r.3.14`); R33 |
| Decision 5 (`chess-a0r.3.108`, `.108.14`) | reply "A" to U-3. As recorded: if the user stops, asks again or makes a move while the app is still retrying the analysis-mark save, retrying stops for that request: no further attempt and no search; a save already in progress may still mark the game | CR53-R33 | Takeback, game end, last subscriber leaving (since decided: answer 2 of 2026-12-04 below); mechanism |
| Shared writer (`chess-a0r.3.146`) | "My CR-53 G2 still stands for the brand build with the shared-writer limit." ("brand" read as "branch": it replied to an option worded "branch build") | Build and measure on a branch | The limit for release; decide again before any merge |
| Engine start (`chess-a0r.3.141`, `.163`; design section 0) | DEC-1 reply "C" | Change how the engine starts for analysis; engine questions answered as direction | **G2 on the engine design not given** |
| Database behaviour (`chess-a0r.3.154`) | reply "A" to database question 1. As recorded: an ordinary move never waits for the database; fix this first (proposal stage 1) | **Direction only** | Any design, requirement or gate; needs independent review and his G2 |

Timeout answers of 2026-12-04, each recorded as Brian's reply "A" in a `chess-a0r.3.108` comment. The text in quotes is the recorder's wording of the option, not Brian's own words:

| Answer | As recorded | Applied in |
|---|---|---|
| 1 (Q-B2) | "once the app is closing, start no new analysis-mark save attempt and report an unanswered attempt as unconfirmed; an attempt already under way may still succeed." | R34, R38 |
| 2 (Q-B3) | "takeback, game end and the last screen watching the game closing also stop the analysis-mark retries, with the same 'stopped before a result' behaviour and no analysis search; a save already under way may still mark the game." | R33, R35, R39 |
| 3 (U-6) | "when the screen's 25 s limit expires with no first result, the front-end sends stop and tells the user the game may be marked." | R40, R41 |
| 4 (U-5) | "leave NFR-8 as it is; no 100 ms input-feedback requirement added for the analysis-mark save wait." | NFR-8 trace |
| 5 (Q-B1, `.118`) | "measure; design D (separate read-only reset check) and E (show a stuck game, log it, limit shutdown) alongside 'moves never wait'; decide C (take the mark save out of the game handler) after measurement; not F. A stuck disk freezing a game remains and comes back to him. No stall accepted." | Availability section |

Brian answered both follow-up questions “A. Yes (Recommended)” on 2026-12-04, as recorded on `chess-a0r.3.108`. These decisions establish behaviour and leave formal gate approval, wording and wire format pending.

| Follow-up | Behaviour decided | Applied in |
|---|---|---|
| 1 | If a move, takeback, game end or the last watching screen closing makes an analysis request stale after the mark was saved but before the first result, the App replies once with “stopped before a result”. | R35, V53-15 |
| 2 | At the 25 s screen limit with no first result, the front-end also says that analysis did not answer and ignores a late result for that request. The stop and possible-mark notice still apply. | R40 to R42, V53-10 |

| Item | Subject | Contract as passed | Treatment here |
|---|---|---|---|
| 12 | Public error | Outcome unknown gives new code `AnalysisGrantUnconfirmed` | R24 (replaces R02); encoding open (TBR-53-04) |
| 13 | Retry, analysis-mark save only | First try plus up to 5 retries, all within 10 s; each attempt waits up to about 1.5 s, about 0.2 s between; all busy gives "database busy" and manual retry | R13 to R18, R22; both v0.2 R05 variants withdrawn |
| 14 | Reply | Reply waits for the engine; for live analysis the about 25 s limit runs until the first engine result (2026-12-03). Screen limit applies to live analysis and what-if only. As shown to Brian on 2026-12-02: 10 s save + up to about 9 s engine worst case + margin; screen shows it is still working | R19 to R21, R25 to R28; R10 uses the former 14-W2 form. The engine figure does not hold (U-1; engine-start change chosen, its G2 not given) |
| 15 | Values | Numbers are estimates; confirm by measurement on a branch before merge; 10 s is the starting value | Parameters below, all TBR |

**Condition on the pass:** the architect had to confirm that this one save can use a shorter database wait and that moves are not held up between retries; the 2026-12-02 record says that if either fails the matter returns to Brian. The first is confirmed by inspection `[INF]` (ARCH 1.1) and needs a new `chess-store` method, which his G2 covers (answer 6). **The second is confirmed only in part** (ARCH 1.2, OI-8, `chess-a0r.3.146`): the game's own actor is free in a gap, but all games in a process share one writer thread, so with grants in progress in `k` games a move can wait behind them, about `k` x 1.5 s `[INF]`. A move that arrives during an attempt of its own game waits for that attempt. **Brian has heard the limit and ruled for the branch build only** (quote above); it is not accepted for release. Nothing has been built or tested.

**What the passes do not cover:** `R_reply`, `A_min`, the one-attempt-per-game permit, the shortened last attempt and the live first-result records are later design (the re-review found the first four inside the approved words `[INF]`). Also outside them: message formats and wire shapes, the mechanisms of design 6.3 and 6.4.2, the end rule and `Internal` rule of v0.5 until checked, the OI-9 rule, any CLI exit class, any stall or PLY-7 breach, and any merge.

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
- **Grant operation:** everything the App does for one user command to obtain the grant, from before the first step (including any wait to send) to the grant result. It includes all attempts and gaps and excludes the engine.
- **Grant attempt:** one try at the analysis-mark save within a grant operation. It is **delivered** once the session actor's mailbox accepts it and **outstanding** from then until the actor ends it, even if the caller has stopped waiting. **Busy result:** an attempt reports the database busy and not written (assumption A-53-01).
- **Not attempted:** the actor ends a delivered attempt without starting a Store write. It is neither a busy result nor an acknowledgment.
- **Further attempt permitted:** the retry count (R13) allows another attempt and `D_grant` still has room for `A_min` + `R_reply`.
- **During the analysis-mark save:** until the save call returns. A move or takeback sent before that counts as during the save (design OI-9, rule C-4, case A21; **TBR**, unchecked design).
- **First engine result:** the first progress update of a live analysis search or, if the search ends without one, its final result.
- **Acknowledged grant:** the actor returns success after the Store latch commit. Mailbox acceptance is neither commit nor success.
- **Unconfirmed (unknown) outcome:** the App cannot confirm whether the game's latch was committed; no rollback is implied. The statement is about the game's mark, not only about this request. **`AnalysisGrantUnconfirmed`:** the new public error code for it.

| Parameter | Meaning | Starting value (untested estimate) | Status / owner / close by |
|---|---|---|---|
| `D_grant` | Maximum monotonic time of the grant operation; attempts and gaps do not reset it | about 10 s | TBR; App performance owner + SA + SE; measured and confirmed before merge |
| `R_auto` | Maximum automatic retries after the first attempt, per user command | 5 | Contract limit; whether 5 fit is measured before merge |
| `A_wait` | Maximum database lock wait of the analysis-mark save in one attempt | about 1.5 s | TBR; as `D_grant`; feasibility confirmed by inspection (ARCH 1.1) |
| `G_retry` | Gap from a busy result to the next attempt | about 0.2 s | TBR; as `D_grant` |
| `R_reply` | Part of `D_grant` held back to return the last result | 0.2 s | TBR design value (ARCH 2); as `D_grant`; protocol M2 |
| `A_min` | Shortest database lock wait for which an attempt still writes | 0.1 s | TBR design value (ARCH 2); used as a branch rule only; the value is not measured |
| `E_reply,whatif` | Time from grant acknowledgment to the what-if reply (engine completion or failure) | TBD. The former basis "up to about 9 s" does not hold (see below) | SA + SE; measured before merge (protocol M7; design paths in the table below) |
| `E_reply,live` | Time from grant acknowledgment to the live analysis reply (first engine result, or failure before one) | TBD | SA + SE; measured before merge (protocol M7) |
| `D_screen` | Frontend reply time limit, live analysis and what-if only. For live analysis it covers the wait for the first engine result at the front-end | about 25 s (approved; unchanged) | Approved starting value, adequacy open (U-1); frontend owner + SA; before merge, rechecked per frontend |
| `M_f`, `P_f`, `transport_f` | Margin, work before the grant, transport for frontend `f` | TBD | Frontend/interface owner + SA; before that frontend is accepted |

`R_auto`, `A_wait` and `G_retry` leave no slack: 6 x 1.5 s + 5 x 0.2 s = 10.0 s, before any mailbox wait, read or scheduling time `[INF]`. The design therefore shortens an attempt's lock wait to what remains after `R_reply` (R29): under a continuous lock the sixth attempt starts near 8.5 s, waits about 1.3 s and ends near 9.8 s `[INF]`. `D_grant` governs, and fewer than 5 retries may run (TBR-53-02). Some busy codes return at once, so six attempts can also end after about 1 s `[INF]`; that is expected and R17 applies. `A_wait` bounds only the save's lock wait. The preceding game read (5 s busy timeout and an unbounded wait for a free read connection), the writer-thread queue and disk I/O are not bounded by `A_wait`; `D_grant` covers them at the caller only. With several games, writer-queue time includes other games' attempts (OI-8). `C_inflight` and `H_retry` remain withdrawn; their IDs and names are not reused. `E_max` is retired in v0.4 and not reused. Timeout race arbitration and clock tolerance are set in the measurement protocol.

## Engine time against the approved screen limit (RR-01, `chess-a0r.3.141`)

*These are the times of the engine as built. Brian has chosen to change how the engine starts for analysis (U-1 answered "C", `chess-a0r.3.163`, G2 not given); do not carry these figures into controlled text as a target.*

The 25 s limit was shown to Brian as 10 s save + "up to about 9 s engine worst case" + margin. **That 9 s is not a bound on any path that starts the engine.** A start waits twice for a reply (`uciok`, `readyok`), 5 s each; a start that times out is killed (reap up to 1 s) and restarted once; a further `readyok` wait of up to 5 s can precede the search, and a timeout there is not restarted; a search is killed 2 s after its limit, then reaped `[OBS chess-engine driver.rs 424-434, 535-550, 696-715, 787-799; config.rs 39-43]`.

The figures below are those of design section 6.1, which the SE re-added from these timers. They are the latest times the timers allow, **including the 1 s kill-and-reap allowances**, rounded up to whole seconds `[INF]`. Nothing was measured and none is a proven worst case. "10 +" adds a full save. Live is to the first result or failure.

| Path | What-if, latest success: engine / with save | What-if, failure reported: engine / with save | Live, first result or failure: engine / with save |
|---|---|---|---|
| P1 warm, nothing to prepare | 4 / 14 s | 5 / 15 s | 13 / 23 s |
| P2 warm, MultiPV change or new game to prepare | 9 / 19 s | 10 / 20 s (prepare timeout: 6 / 16 s) | 18 / **28 s** |
| P3 cold, first start succeeds | 19 / **29 s** | 20 / **30 s** | 28 / **38 s** |
| P4 cold with one restart | 30 / **40 s** | 31 / **41 s** (both starts time out: 22 / **32 s**) | 39 / **49 s** |
| P5 interactive lane held | add the lane wait `L` to P1 to P4 | add `L` | add `L` |

Bold exceeds 25 s. `L` has no bound when several interactive requests are ahead. One healthy live search ahead can make `L` about 10 s `[INF]`, and live P1 has only 2 s of margin. Excluded from every row: the context lookup before the grant, process spawn, any wait on a write to an engine that has stopped reading (each up to 5 s more), scheduling, front-end work, transport, display. A healthy engine is expected to give a first live result about 1 s after the search starts (ANA-1, TBD-19, `EST`), unmeasured.

**What cannot hold:** with the approved figures, it cannot be shown that 25 s covers the save plus the engine on the paths in bold or with the lane held. On those paths the screen can give up on a request that is still working, with the game already marked. R10 is kept as written and stays open; no approved figure is changed (U-1).

## Proposed requirement records and scoped trace

All statements are **draft, not baselined**. Allocations are suggested and subject to SA confirmation. No controlled requirement, interface or verification catalog is changed here. R02 and R05 are retired (Appendix B).

| Provisional ID | Proposed statement | Source / rationale; proposed allocation | Verification method / level and pass criterion | Status |
|---|---|---|---|---|
| CR53-R01 | For each grant operation, the App shall return the result at the App boundary no later than `D_grant` after the operation starts. | B12 §2.3 and §3; bound the entire wait; RR-02. App gateway/session boundary (suggested). | T / component: controlled monotonic clock; wait to send, enqueue, reply boundary, stalled reply and repeated busy attempts all return by `D_grant`, within the protocol clock tolerance and arbitration. | Draft; `D_grant` TBR (about 10 s, untested); Not Run. |
| CR53-R03 | For a grant operation that ends without durable-grant acknowledgment, the App shall start zero engine searches for that operation. | B12 §2.1; avoid unrecorded analysis; RR-02. App gateway / engine boundary (suggested). | T / component and integration: spy records `search=0`, `progress=0`, and no `Allowed` audit for each failed or timed-out operation. Separate pre-enqueue and post-enqueue cases. A later successful attempt in the same operation is followed by exactly one search. | Draft; Not Run. |
| CR53-R04 | When the App processes a repeated grant request for an eligible game, the App shall preserve the monotonic latch semantics of D-138. | DAT-3 / D-138; B12 §§2.1–2.3; idempotence and no latch clearing. A repeat is user-issued or an automatic retry. Session/Store (suggested). | T / integration: after controlled late commit, a repeat does not clear true or produce a duplicate grant effect; journal `GameEnd` and Store match according to ordered terminal scenario. | Draft; outcome ordering subject to SA; Not Run. |
| CR53-R06 | The session actor shall have at most one analysis-grant Store write awaiting completion. | B12 §2.3 (grants serialized with terminal work in the session actor). Session actor (suggested). | T / integration (design case A7): barrier-held write plus further attempts; never two writes active; queued and waiting attempts recorded as evidence with no pass limit. | Draft; Not Run. |
| CR53-R07 | When the session actor receives a grant request after terminal processing of that game has begun, the App shall return a non-success result for that request. | B12 §2.2 terminal-before-grant; do not revive a completed game. Session actor (suggested). Note: a new analysis command issued after the game has finished is judged by the post-game rules (ANA-2 to ANA-4), needs no grant and may succeed; this record does not apply to it. | T / integration (design case A8): zero search and zero latch write for that request; a true latch stays true; final journal and Store row recorded. | Draft; Not Run. |
| CR53-R08 | When an analysis grant ends unconfirmed, each supported frontend shall show a message that states that analysis did not start and gives the user's next step where one exists. | NFR-9. Frontend/transport owners jointly; encoding TBR by SA. | T/D / system per supported frontend: reviewed message shown. Older client: a different protocol version is refused at `hello` (architecture §5.6, D-16). No next step is yet verified for a persistent stall. | Draft; frontend inventory and message format TBR; Not Run. |
| CR53-R09 | While a Store call prevents the session actor from processing a grant attempt, the App shall return a non-success result for the grant operation no later than `D_grant` after the operation starts. | B12 §3 bounded response; do **not** infer actor restart; RR-02. App boundary (suggested). | T / integration (design cases A9b): hold the Store call past `D_grant`; caller receives non-success, no search; a move is shown still blocked; release for cleanup. Needs seam S1. | Draft; `D_grant` TBR; Not Run. |
| CR53-R10 | For each supported frontend with a command deadline, the time from command dispatch to display of the command reply shall fit within that deadline with a stated margin. | NFR-9 outcome; items 13 and 14; answer 5. App/transport/frontend jointly (suggested). | A+T / system per frontend, separately for k = what-if (reply at completion) and k = live (reply at first engine result): `P_f + D_grant + E_reply,k + transport_f + M_f <= D_screen`. Measured values and uncertainty recorded. | **Open: cannot be shown to hold on several engine paths with the approved figures (U-1).** TBR/TBD values; Not Run. |
| CR53-R11 | The unconfirmed-grant message shall state that the game may be marked as having used analysis. | Split from v0.1 CR53-R08; NFR-9; B12 §2.1. Frontend/transport owners (suggested). | I / wire template and each supported frontend: statement present; no claim of rollback. | Draft; Not Run. |
| CR53-R12 | The unconfirmed-grant message shall state that other actions in the game may be delayed until saving finishes. | NFR-9; timeout design §4 (actor stall). Remove only if the actor stall is removed. Frontend/transport owners (suggested). | I / wire template and each supported frontend; A9 supplies evidence that a move is blocked. | Draft; Not Run. |
| CR53-R13 | For one user command that needs an analysis grant, the App shall make no more than `R_auto` automatic retries of the grant attempt, counted across all layers. | Item 13 contract; prevents the general one-retry rule (architecture §5.5; App SDD error table, `StoreBusy`) or a transport replay stacking on top. App gateway (suggested). | T / component, and dispatcher and transport once they exist: attempts at most 1 + `R_auto` per command; the dispatcher's general `StoreBusy` retry does not apply to the analysis command; no hidden replay. | TBR values; Not Run. |
| CR53-R14 | The App shall start an automatic retry of a grant attempt only after the preceding attempt of that grant operation returns a busy result. | Item 13 ("when a busy signal is received"); R06. App gateway (suggested). | T / component: no retry after any other error, an unknown outcome or while an attempt is pending. | Draft; Not Run. |
| CR53-R15 | In each grant attempt, the App shall limit the database lock wait of the analysis-mark save to no more than `A_wait`. | Item 13 contract ("about 1.5 s"); RR-03 option (a). Read, writer-queue and disk time are not bounded by this record; R01 bounds the caller. App/Store (`set_analysis_used_within`, answer 6). | T+A / integration: database lock held by a second connection; each save's lock wait ends within `A_wait` plus the protocol tolerance. | TBR value; Not Run. |
| CR53-R16 | When a grant attempt returns a busy result and a retry is permitted, the App shall wait no less than `G_retry` before starting that retry. | Item 13 contract; RR-11 (a wait to send can lengthen the gap). App gateway (suggested). | T / component, controlled clock (seam S2): gap is at least `G_retry` less clock resolution. | TBR value; Not Run. |
| CR53-R17 | When at least one grant attempt of the operation has returned a busy result, every delivered attempt has returned a busy result or was not attempted, and no further attempt is permitted, the App shall return `StoreBusy`. | Item 13 contract ("database busy"); RC-01; Q-2; reuse of the existing code. Does not apply to an operation ended by a stop (R33, R35) or by core shutdown (R34, R38). App result mapping (suggested). | T / component and integration: lock held throughout, for the limit by count and by time; early exhaustion by immediate busy codes; no further attempt fits after a busy result (A19 b, d); `StoreBusy`, zero searches. | Draft; end rule unchecked; A-53-01 supported by inspection; Not Run. |
| CR53-R18 | When a grant operation returns `StoreBusy`, each supported frontend shall show a message that states that the database is busy and that the user must retry manually. | Item 13 contract; NFR-9. Frontend owners (suggested). | I+D / each supported frontend: both statements shown; a user retry starts a new grant operation. | Draft; Not Run. |
| CR53-R19 | When a what-if grant is acknowledged, the App shall send the reply to that command only after the engine returns a result or a failure. | Item 14 contract; limited to what-if by answer 5. App gateway; protocol owner (`chess-a0r.3.14`). | T / integration: engine held; no reply before release; success and failure each give one reply. A failure leaves the latch set. | Draft; Not Run. |
| CR53-R20 | When a live analysis or what-if command is dispatched, each supported frontend with a command time limit shall allow at least `D_screen` for the reply to that command. | Item 14 contract; answer 5. Frontend/transport owners (suggested). | T / system per frontend: a reply just inside the limit is shown; with no reply the command is not ended before `D_screen`, within tolerance. | TBR (U-1); Not Run. |
| CR53-R21 | While a live analysis or what-if command awaits its reply, each supported frontend shall show that the command is still being processed. | Retry design as shown ("screen shows it is still working"); NFR-8 is related and unchanged. Frontend owners (suggested). | D / each supported frontend: indication present for the whole of a delayed save and a delayed search. | Draft; Not Run. |
| CR53-R22 | The App shall apply the automatic retry rule of R13 to R16 to no Store operation other than the analysis-mark save. | "Retry applies to: analysis-mark save only". App (suggested). | I+T / component: other Store writes keep their existing retry policy and database wait. | Draft; Not Run. |
| CR53-R23 | When a move command for a game is sent during a gap between grant attempts, the session actor shall process that move before it processes the next grant attempt of that game. | Condition on the G2 pass (moves not held up between retries); RR-11 (order of processing, not completion time). Session actor/gateway (suggested). | T / integration: record actor processing order for a move sent in a gap; if it ends the game, R07 applies. | Draft; confirmed by inspection (ARCH 1.2) for the order in one game's actor; it does not bound the wait on the shared writer thread (OI-8, U-2); Not Run. |
| CR53-R24 | When a delivered grant attempt ends without a reply, the analysis-mark save call returns `StoreError::Internal`, or `D_grant` ends while a delivered attempt is unanswered, the App shall return `AnalysisGrantUnconfirmed`. | Item 12 contract ("outcome unknown"); B12 §§2.1-2.3; replaces R02; RC-01, RC-04; Q-3 (split: see R37, R38). A lost writer reply and other faults are the same value `[OBS by SA, thread.rs, error.rs]`. `Internal` from the preceding read, and every other typed error from either call, keeps its code. Does not apply to an operation ended by a stop (R35). App result mapping (suggested). | T / component and integration: session actor ends after delivery without replying; writer reply lost; `Internal` injected from the save, first attempt and after a busy one (A20); expiry during enqueue is covered by R37; expiry before submission, before commit, after commit/before reply, reply withheld to the deadline; rollback never asserted. | Draft; encoding TBR; Not Run. |
| CR53-R25 | Each supported frontend shall apply `D_screen` to no command other than live analysis and what-if. | Item 14 contract ("only"). Frontend owners (suggested). | I+T / per frontend: other command limits unchanged. | Draft; Not Run. |
| CR53-R26 | When a live analysis grant is acknowledged, the App shall send the reply to that command when the engine returns its first result, or fails before returning one. | Answer 5 (option A); RR-04. App gateway; protocol owner (`chess-a0r.3.14`). Reply shape is design work (U-4). | T / integration: engine held, then (a) first progress update, (b) final result with no update, (c) failure before a result; one reply in each, none before. | Draft; design TBD (SA); Not Run. |
| CR53-R27 | When a live analysis engine fails after the reply has been sent, the App shall report the failure to the subscribed front-end. | NFR-9; RR-04; answer 5. App/protocol owner; the message shown is governed by NFR-9 (design 6.3: lines already shown stay, marked incomplete). | T / integration, then D per frontend: fail the engine after the first result; one failure report reaches the subscriber and a message states what failed and any next step; the latch stays set. | Draft; event shape TBD (U-4); Not Run. |
| CR53-R28 | When the front-end receives the first live analysis result within `D_screen`, it shall apply `D_screen` to no later result of that analysis. | Answer 5 and RR-04. R42 governs results for an expired request. Frontend owners (suggested). | T / system per frontend: after an on-time first result, a later result received after `D_screen` is shown and no timeout notice appears. | Draft. Not Run. |
| CR53-R29 | In each grant attempt, the App shall limit the database lock wait of the analysis-mark save to no more than the time remaining in `D_grant` less `R_reply`. | Derived from R01 and the zero-slack arithmetic (ARCH 2); RR-05. Session actor (suggested). | T / component and integration: late attempts get the shortened wait; protocol M1, M2. | Draft; `R_reply` TBR; Not Run. |
| CR53-R30 | When the database lock wait available to a grant attempt is less than `A_min`, the session actor shall make no Store latch write for that attempt. | ARCH 2 and 3; RR-05; RC-01. Session actor (suggested). | T / component: remaining time just below and at `A_min` plus `R_reply`; below gives zero writes and a **not-attempted** result; as a first attempt the operation gives `AnalysisGrantUnconfirmed` (R37), after a busy result `StoreBusy` (R17) (A19 a, b). | Draft; `A_min` TBR; Not Run. |
| CR53-R31 | For each game, the App shall have at most one grant attempt outstanding to the session actor. | SE ruling on design ESC-4 (see below); makes "a move waits at most one attempt" true. App session handle, shared by its clones (suggested). | T / integration (design case A7): concurrent requests with a held write; never two outstanding; an abandoned caller does not release the slot early; send failure and actor exit release it. | Draft; Not Run. |
| CR53-R32 | When a live analysis or what-if request is stopped or made stale while the analysis-mark save is being performed, the App shall start no search for that request. | `chess-a0r.3.13` acceptance (added by Brian item 16, B16) `[OBS]`; for takeback, game end and last screen closing also answer 2 of 2026-12-04; design 6.4.1; Q-7. "During" is defined above. App gateway / analysis service (suggested). | T / component and integration (A12, A21): stop, newer request, move, takeback, game leaving `InProgress`, last subscriber gone; a move queued behind a successful save; zero searches. | Draft text; behaviour on `.13` acceptance (not a G2 pass of its own); queued-move case TBR; Not Run. |
| CR53-R33 | When the user stops a live analysis or what-if request, asks for analysis again, makes a move or takes back a move in the game, the game ends, or the last screen watching the game closes while the App is retrying the analysis-mark save for that request, the App shall start no further grant attempt for that request. | Decision 5; answer 2 of 2026-12-04. A save already under way may still mark the game. **TBC:** a void or reset that ends the live game counts as "game end" `[INF]`. Suspend as a separate cause is not covered by any recorded words. App gateway / analysis service (suggested). | T / component and integration (A12, A18): each of the six triggers in a gap and during an attempt; zero further attempts; zero searches; a started write recorded; cancelling a queued request does not stop another request's search. Triggers without a built source: Not Run until built (`chess-a0r.3.13` and later). | Behaviour decided; draft text; mechanism TBR; Not Run. |
| CR53-R34 | When core shutdown begins, the App shall start no further grant attempt. | Answer 1 of 2026-12-04; RR-12; design section 8 and 8.2 B-2. An attempt already under way may still succeed. Results: R38, or `Closed` when nothing of the request is unanswered (design O1, O2; the `Closed` result is design, not in the answer). App core / session registry (suggested). | T / integration (A13) with the shutdown signal wired as design 8.2 B-2, two or more games mid-grant: no attempt sent and no save started once the signal has been seen; every loop ends; total time recorded against the 5 s server stop estimate, with no pass limit (`chess-a0r.3.118`). | Behaviour decided; draft text; mechanism TBR; Not Run. |
| CR53-R35 | When a live analysis or what-if request is stopped or superseded before its reply, or the App stops retrying its analysis-mark save for a trigger of R33, the App shall send one non-success reply stating that the request stopped before a result. The same reply is required if a move, takeback, game end or the last watching screen closing makes an analysis request stale after its analysis mark was saved and before its first result. | Decision 4, timeout answer 2 and follow-up 1 on `chess-a0r.3.108`. Reading answer 2 to cover the move trigger during retries too is `[INF]`. The earlier R32 search-start rule concerns a stop or stale request during the save. | T / integration (A15): each R33 trigger during retries, stop and newer request before the first result, and each of the four stale triggers after the mark is saved with the first result held. Each gives one non-success reply stating the request stopped before a result. | Existing stop and supersede rule passed G2. Retry triggers and the post-save stale rule are behaviour decisions. The extension's gate, exact wording and wire shape remain pending (`chess-a0r.3.14`). What-if mapping and cases outside the four events remain TBR. Not Run. |
| CR53-R36 | When a live analysis search ends after a reply that did not carry its final result, the App shall send exactly one end indication to the subscribed front-end. | Decision 4 (as above); design 6.3 (completed, failed, stopped or superseded); Q-10. **TBR:** reporting a made-stale end as "stopped". | T / integration (A15): each of the four ends; nothing follows the end. R27 gives the failed case. | Behaviour passed G2; format and wire shape TBR (`chess-a0r.3.14`); Not Run. |
| CR53-R37 | When no further grant attempt is permitted, no delivered attempt of the operation has returned a busy result, and every delivered attempt, if any, was not attempted, the App shall return `AnalysisGrantUnconfirmed`. | Item 12; RC-01; Q-3 (split from R24). The last condition is an SE tightening: without it a typed error or denial on a final attempt would also match. This request wrote nothing; the message speaks about the game. Does not apply to an operation ended by a stop or shutdown. App result mapping (suggested). | T / component: first attempt arrives with too little time left; permit or send wait leaves no room, nothing busy, before and at `D_grant` (A17, A19 a, c); `AnalysisGrantUnconfirmed`; zero Store writes. | Draft; end rule unchecked; Not Run. |
| CR53-R38 | When core shutdown begins while a delivered grant attempt is unanswered, the App shall return `AnalysisGrantUnconfirmed`. | Answer 1 of 2026-12-04; item 12; design O1. The attempt may still succeed. | T / integration (A13): shutdown while an attempt is held (seam S1); unconfirmed; the actual latch recorded, not assumed. | Behaviour decided; draft text; encoding TBR; Not Run. |
| CR53-R39 | When the App sends the stopped-before-a-result reply of R35 for a Training analysis grant, that reply shall state that the game may be marked as having used analysis. | Decision 4 as recorded ("for a Training grant it says the game may be marked"); NFR-9; B12 §2.1. App; frontend owners (suggested). | T + I / integration and each supported frontend: statement present; no claim of rollback. | Behaviour passed G2; wording and format TBR (`chess-a0r.3.14`); Not Run. |
| CR53-R40 | When `D_screen` expires on a live analysis command and the front-end is still waiting for the first engine result, the front-end shall send a stop for that request. | Answer 3 of 2026-12-04, U-6. Applying the rule to a what-if command with no reply is `[INF]`, TBR. Frontend owners (suggested). | T / system per frontend (design A24): no first result by the limit. Exactly one stop is sent for that request. During the retries it has the effect of R33. | Behaviour decided for live analysis. Stop message format TBR. Not Run. |
| CR53-R41 | When the screen limit expires as in R40, the front-end shall tell the user that analysis did not answer. If the request needed a Training analysis grant, the notice shall also tell the user that the game may be marked as having used analysis. | Answer 3 and follow-up 2 on `chess-a0r.3.108`. NFR-9. Limiting the possible-mark notice to a request that needed the mark is `[INF]`. Frontend owners (suggested). | I + D / each supported frontend (design A24): the notice says analysis did not answer. For a request needing a Training grant it also says the game may be marked, with no claim of rollback. | Behaviour decided for live analysis. Exact wording, presentation, what-if mapping and the extension's gate remain pending. Not Run. |
| CR53-R42 | After the screen limit expires as in R40, the front-end shall ignore any later engine result for that request. | Follow-up 2 on `chess-a0r.3.108`. A later result for a different request is outside this rule. R28 governs later results when the first result arrived within the screen limit. Frontend owners (suggested). | T / system per frontend (V53-10): deliver a first result after the screen limit for the expired request. The front-end displays no result from that request and the late result does not replace its notice. Control: a first result for a new request within its own limit still displays. | Behaviour decided for live analysis. Request correlation and message formats, what-if mapping, treatment of other late messages and the extension's gate remain pending. Not Run. |

R13 limits retries per user command; it does **not** limit separate user commands. R31 limits what each game has in the mailbox, not what several games queue on the one writer thread (OI-8); the number of callers waiting to send for a game is not limited by any record `[INF]` (availability trace below). DAT-7 lists the store-changing user actions that must be all-or-nothing; analysis is not in that list. **SE reading, not in Brian's relayed words and not approved:** the list is the scope of DAT-7, so an unconfirmed grant, or an engine failure after acknowledgment, can leave the game marked although no analysis was shown.

**SE ruling on design ESC-4 (RR-05):** option 2, one outstanding grant message per game, is accepted and recorded as R31. It supersedes the SE position CR53-SE-POS-01 ESC-4 option 1 (no permit). The reason: moves now flow between attempts, and without the permit a move could wait behind several attempts. R06 is kept.

**Assumption A-53-01:** a busy result from the analysis-mark save means nothing was written (CR53R-11). Shown by inspection `[INF]` (ARCH 4; mapping and call order upheld by CR53-SA-REV-02). Commit-failure rollback and the commit hook were not re-read by that reviewer `[UNV]`, and the injected commit-time failure test is Not Run. If it fails, R17 must not be read as "not marked", and busy-after-doubt falls under R24.

### Outcome to user and wire (RR-14)

SE input to the design's outcome table. Wire codes other than the two approved outcomes are TBR (SA, `chess-a0r.3.14`).

| Outcome of the grant operation | What the user must be told | Wire |
|---|---|---|
| Success | Analysis result | existing success |
| All attempts busy | Database busy; retry manually (R18) | `StoreBusy`; no further dispatcher retry (R13) |
| Unconfirmed | R08, R11, R12 | `AnalysisGrantUnconfirmed`; body TBR |
| No further attempt possible and none answered busy (R37) | As unconfirmed | `AnalysisGrantUnconfirmed` |
| Never delivered because the mailbox is full | Analysis did not start: the game is not responding; wait, then try again | existing `Internal{id}` with command-specific text (design 5) |
| Never delivered because the session actor is gone, or core shutdown before delivery | Analysis did not start: this game is not open for analysis now. Not worded as "game not found"; no claim that nothing was saved | existing `NotFound` with command-specific text (design 5) |
| Delivered, then the reply lost, **or the save call returned `Internal`** | As unconfirmed (R24) | `AnalysisGrantUnconfirmed` |
| Core shutdown with a delivered attempt unanswered (R38) | As unconfirmed | `AnalysisGrantUnconfirmed` |
| Denied | Existing denial reason | existing `Denied` |
| Typed Store error answered by the attempt, other than `Internal` from the save call (`Internal` from the preceding read keeps its code) | Analysis did not start; no claim that nothing was saved | existing store code |
| Engine cannot be obtained **before the save** | Analysis did not start: the engine is not available; try again. No statement that the game is marked, or that it is not | existing `EngineUnavailable{cause}` |
| Engine failure **after an acknowledged grant**, before the first result | Analysis stopped: the engine failed; start analysis again. "Marked" is said only when this request needed and got the mark (Training, unfinished) | existing `EngineUnavailable{cause}` |
| Stopped or superseded before the reply, retries stopped by a R33 trigger, or made stale by one of the four post-save events before the first result (R35, R39) | Stopped before a result. For a Training grant, the game may be marked | Format TBR (`chess-a0r.3.14`) |
| Screen limit expires with no first live result (R40 to R42) | Analysis did not answer. For a request needing a Training grant, the game may be marked | Front-end sends stop and ignores any late result for that request. Format TBR |

When more than one row could apply, the order of design section 4 decides (shutdown, then stop, then the attempt result) `[INF; unchecked design]`.

## CR-47 trace and parent requirements (RR-09, RR-13)

CR-53 changes the approved CR-47 condition (`.pm/CR-47-analysis-used-design-condition-B12.md`, B12). B12 is not rewritten; the change is to be recorded in the controlled amendment and Decision Log (`chess-a0r.3.108.7`, `.108.8`).

| B12 part | Effect of CR-53 | Authority / evidence |
|---|---|---|
| §1 ("no ... Store public method is proposed") | **Amended:** adds `set_analysis_used_within` | `chess-a0r.3.138` answer 6 |
| §2.3 interface card IF-CR47-01 (single grant request; no public Store signature change) | **Amended:** one message per attempt carrying action, deadline, permit and the position epoch (taken, since U-3 is answered; mechanism TBR); a private attempt result including not attempted; `Internal` from the save becomes unconfirmed; retry loop outside the actor | Retry design `chess-a0r.3.126`; decision 5; answer 2 of 2026-12-04; message detail is later design |
| §6 interface table (`Store::set_analysis_used`, "Reuse unchanged") | **Amended:** the existing method stays unchanged; the grant uses the new one | Answer 6 |
| §2.1 (linearization, latch, unknown outcome), §2.2 (terminal ordering), §3 (failure behaviour) | Preserved | R03, R04, R07, R24 |
| §2.3 "No retry on terminal/final state" and "Bound retries ... do not invent an unbounded loop" | Met by R07 and R13 | |
| CT-APP-AU-01, -04, -05 | To be re-run against the retry loop (V53-12) | Not Run |

| Parent | Trace |
|---|---|
| NFR-9 | R08, R11, R12, R18, R27, R35, R39, R41, R42 and the outcome table above |
| NFR-8 | Related only. It applies while an engine search or background analysis runs, not during the up to about 10 s save. **SE disposition (RR-13):** no record extends the 100 ms feedback to the save wait, and design v0.4 has removed its claim that input feedback stays within NFR-8 there. R21 requires an indication, not an input response time. **Decided 2026-12-04 (answer 4):** NFR-8 stays as it is; no new requirement (U-5 closed) |

## Disposition of the SE positions proposed text (CR53-SE-POS-01 §6)

| Proposed text | Disposition in v0.3 |
|---|---|
| `R_auto` = 0, exception to architecture §5.5 | Not applied; superseded by item 13. `R_auto` = 5. Of the SE ESC-3 conditions, 1, 2 and 4 are kept (R22, R13, user repeat); condition 5 (reading of B12 §2.2) is moot now that retries exist. Architecture §5.5 and App SDD §6 still need an SA amendment for this one save |
| Withdraw `C_inflight`, `H_retry` | Applied (v0.2) |
| `D_grant` value TBR; independent of transport measurement | Applied; starting value about 10 s |
| R02 reword | Applied in v0.2; now retired in favour of R24 |
| R04, R06, R07 and R07 note, R08, R11, R12, R10 | Applied (v0.2); R04 note and R10 verification updated for items 13 and 14 |
| R05 exactly one attempt | Not applied; superseded by R13, R14 |
| R01, R03, R09 unchanged | Unchanged in v0.2 and v0.3; reworded in v0.4 to bound the grant operation (RR-02) |
| §6.3 V53-04, V53-05, V53-07, TBR-53-01 split; no S12 case | Applied; V53-05 rewritten for retry |
| §5.1 W1 reply without waiting; §5.2 V1 provisional 7 s | Not applied; superseded by items 14 and 15 |
| ESC-4 option 1 (one active write, no permit) | v0.4: superseded by the SE ruling above (R31) |

**R07 note:** A new analysis command issued after the game has finished is judged by the post-game rules (ANA-2 to ANA-4), needs no grant and may succeed. R07 does not apply to it, and R13 to R36 grant rules do not create a grant for it.

## Measurement protocol CR53-MP-01 (proposed; on a branch, before merge)

This is the **one** protocol for CR-53. The SA agrees to it (ARCH 8.1) and has accepted M6, M11, M12 and M13 with the changes now entered below (RC-05; they must be in place before the first run). Agreement between authors is not approval. The design keeps its own cases A1 to A23. Sample counts and rules are protocol choices, not measured facts. All cases are Not Run.

**Setup.** Record revision, configuration, Apple M4 baseline, release build, storage, monotonic clock and its resolution. Instrument timestamps per attempt: send, delivery, actor dequeue, game read begin/end, writer queue, transaction begin, commit or failure, reply received; correlate by opaque request ID, without paths or marker bytes. **Tolerance `J`:** the largest overshoot in 200 idle timer waits at `A_wait` and 200 at `G_retry`, plus clock resolution, recorded before the other runs. `J` is not widened after results are seen; an overshoot from SQLite's own busy waiting `[UNV]` is reported as a finding. A reply ready when the deadline is observed counts as before the deadline.

| ID | Value or claim | Stimulus | Samples | Pass rule | Confirmable on the branch? |
|---|---|---|---|---|---|
| M1 | `D_grant`, `R_auto`, `A_wait`, `G_retry` as **mechanism**; R29 | Second connection holds the write lock throughout | 30 operations | Every operation ends `StoreBusy` by `D_grant` + `J`; at most 1 + `R_auto` attempts; each lock wait at most its permitted wait + `J`; each gap at least `G_retry` less clock resolution; latch false; the writer connection's busy timeout is 5 s afterwards. Attempts run are reported; if 5 retries do not fit, Brian is given the numbers (TBR-53-02) | Yes |
| M2 | `R_reply` = 0.2 s | Lock released near the end of attempt 6 so that this attempt takes it | 30 operations in which attempt 6 took the lock; misses counted | Time from lock taken, through full-sync commit, to the caller's result is at most `R_reply`, and the caller has success by `D_grant` + `J` | Yes, on the baseline Mac only |
| M3 | `A_min` = 0.1 s | Controlled remaining time either side of the threshold | Component test | Below the threshold: zero writes and a not-attempted result; first attempt gives unconfirmed, after a busy result `StoreBusy` (A19) | Branch rule only; **the value is not measured** |
| M4 | Idle save | No contention; warm, and first after start | 200 | Every sample succeeds below `D_grant` less `J` | Yes |
| M5 | Largest writer-thread job queued ahead (job identified before the run) | Queue it, then request a grant | 30 | Report totals and outcomes; any sample above `D_grant` less `J` goes to Brian with the numbers | Only for jobs that exist on the branch |
| M6 | How long moves are held | Baseline: 200 idle non-ending moves, maximum `B`. `W` = the 100 ms lock wait of a move's store apply `[OBS repo/apply.rs APPLY_BUSY_TIMEOUT]`, which a held lock adds. Then lock held: (i) one game with **at least two concurrent requests**; (ii) `k` = 2 and more games, each with its own grant; non-ending moves in gaps and during attempts | 30 operations per placement and `k`. **Trial isolation:** each trial starts with an empty apply backlog and no parked game; one measured move per trial; then release the lock and require `sync_backlog` to succeed and `parked_games` to be empty; a trial failing that check is reported and the next starts from a fresh store. The analysis worker's writes are not on the branch and are **not covered** (each can wait up to 5 s ahead of a move `[INF]`) | Order: a gap move is processed by its actor before that game's next attempt. (i) gap move at most `B` + `W` + `J`; during an attempt at most the rest of that attempt + `B` + `W` + `J`. (ii) gap or attempt: at most `k` x `A_wait` + `B` + `W` + `J` (SA change, accepted); record writer-queue time | Yes; game-ending moves, resign and abort are recorded without a pass limit |
| M7 | `E_reply,whatif`, `E_reply,live` | Real engine in process, measured from grant acknowledgment: warm; warm with a MultiPV change (P2); cold; one forced handshake restart; lane held by another interactive search; lane held by background work. Time to first update and to completion | 30 per path and kind | Report distribution and maximum per path against the design table; every sample above `D_screen` less `D_grant` (15 s with the estimates) is listed for U-1. No sample set proves a bound. Forced restart by the method of ARCH 8.1 (a script named by `CHESS_STOCKFISH`; not tried `[UNV]`); it exercises the `uciok` wait only. The `readyok`-late and silent paths use a scripted spawner (design case A14) | Yes for the engine as built; excludes transport and display; re-run on any engine-start design that is built (`chess-a0r.3.163`) |
| M8 | Values as **adequate for users** | Measure how long real writers hold the database lock: import apply, player reset, restore, migration, backup, backlog passes, a second process | 30 per writer that exists | Report each hold against `D_grant` less `R_reply`; longer holds go to Brian | **Only for writers built on the branch.** M1 measures configured waits and says nothing about adequacy |
| M9 | `D_screen`, CR53-R10, design case A11 | None until protocol and front-ends exist | | | **Not confirmable on this branch** |
| M10 | PLY-7 / TBD-30 (2 s) while a grant is in progress | When the lease tick is built: reset from a second process during an attempt and in a gap; with `k` of 2 or more games; with a third writer holding the lock; with the save held (S1) | 30 per placement | Time from the reset commit to the game stopped and the user told, each at most 2 s (PLY-7); every miss listed. A held save is expected to fail and is reported | **Not confirmable on this branch** (`chess-a0r.3.118`) |
| M11 | Shutdown with grants in progress (R34, R38) | Core shutdown with two or more games mid-grant, lock held (A13), with the shutdown signal wired as design 8.2 B-2 | 30 | No attempt sent and no save started once the signal has been seen; every loop ends; total time reported against the 5 s server stop estimate, which is **not** a pass rule: the design expects it can be exceeded `[INF]` | Yes for the core; server stop path only when built |
| M12 | Stop or stale request during the grant (R32, R33) | Stop, newer request, move, takeback, game end and last screen closing, in a gap and during an attempt (A12, A21) | Component and integration cases | R32: zero searches. R33: zero further attempts; a started write is recorded | Built part: cancel input, moves and game end. Stop, newer-request, takeback and last-screen sources: **Not Run** until built (`chess-a0r.3.13` and later) |
| M13 | R24, R37 results; `R_reply` offsets | Actor ends after delivery; writer reply lost; `Internal` injected (A20); no attempt fits (A19); lock released at several offsets near the end of attempt 6 (A16, A17) | Component and integration cases | R17, R24, R37 results; A16 times reported under M2 | Yes with seam S1 where a held or failed write is needed |

**Test seams (admitted, test-only: decision 3).** S1: a `test-support` failpoint on the new Store method in `chess-store`, with `chess-app`'s `test-support` enabling `chess-store/test-support`. S2: tokio `test-util` for paused time, as a development dependency only; it reverses an earlier "not admitted" note `[OBS docs/engineering/step2-engine-evidence.md, EF-09 row]`. S1 is needed by V53-03 (barrier parts), V53-06, V53-17 and design cases A5, A9b, A20, A21; whether the existing `FaultPlan` can hold, fail and lose the reply of that write is `[UNV]`. The software engineer classifies the change under the SWE gate.

**Exit of the branch measurement:** M1, M2, M4, M5, M6, M7, M11 and the buildable parts of M8 and M13 reported with raw samples; M3 tested as a rule; M9, M10 and any unbuilt part of M12 stated as open. Observed maxima are **not** a worst-case proof and are estimates for other machines. A failed pass rule is an open finding, not permission to lengthen a limit or accept a risk. Values are then proposed by App, SA and SE, decided by Brian, and baselined before verification. `chess-19w.7` also needs code, executed tests and independent review before it can close.

## Verification matrix — all provisional / Not Run

| ID | Method / level | Preconditions / stimulus | Observable pass criterion and trace |
|---|---|---|---|
| V53-01 | T / component | Inject clock and barrier: (a) mailbox full before the deadline; (b) `D_grant` ends while waiting to send, or during enqueue, with no busy result; (c) `D_grant` ends while waiting to send a later attempt after a busy result; (d) first attempt reaches the actor with less than `A_min` + `R_reply` left, and the same after a busy result; (e) permit or send wait leaves no room before `D_grant` ends (A19). | (a) `MailboxFull`. (b) `AnalysisGrantUnconfirmed`. (c) `StoreBusy`. (d), (e): unconfirmed with nothing busy, `StoreBusy` after a busy result; zero Store writes in (d). All: operation ends by `D_grant` plus tolerance; nothing further delivered; zero searches. CR53-R01, R03, R17, R24, R30, R37. |
| V53-02 | T / component | Accept the message, hold the reply; reply immediately before, at and after the operation deadline under the protocol arbitration (seam S2). | Exactly one result per grant operation; a late reply cannot turn timeout into success; timeout with the attempt unanswered returns `AnalysisGrantUnconfirmed`; the operation ends by `D_grant`; no search, progress or `Allowed` for a non-success operation. CR53-R01, R03, R24. |
| V53-03 | T / integration | Barrier before Store submission, before commit, and after commit/before reply; hold past the operation deadline and release, each in a separate fixture (seam S1). | Each returns `AnalysisGrantUnconfirmed` by `D_grant` from operation start; actual Store false/true matches the controlled observation, not assumed rollback; no false success; zero searches. CR53-R01, R03, R24. |
| V53-04 | T / integration | Queue grant then terminal; terminal, then a grant request; late commit then repeat while live. Control: a new `WhatIf` on the finished game. | Successful acknowledgment precedes search; grant request after terminal returns non-success with zero search and latch write; committed true is never cleared; every completed terminal journal `GameEnd` equals intended persisted latch per approved ordering. Control follows post-game rules and writes no latch. Record event trace. CR53-R04/R07. |
| V53-05 | T / component + integration | Inject busy on 0 to 6 attempts, immediate and slow busy, each other error, an unanswered attempt, and no further attempt fitting before `D_grant` (A19), so that count or time ends the operation; concurrent commands and cancellation; dispatcher and transport replay once they exist; one other Store write under lock. | At most 1 + `R_auto` attempts; retry only after busy; each save lock wait within `A_wait`; gap at least `G_retry`; operation within `D_grant`; all busy gives `StoreBusy`; nothing busy and no attempt possible, unanswered or reply lost gives `AnalysisGrantUnconfirmed`; at most one grant write active; no search before acknowledgment; other writes unchanged. CR53-R06, R13 to R17, R22, R24, R37. |
| V53-06 | T / integration | Hold the Store call indefinitely past `D_grant` (seam S1); send a move; later release. | The grant operation returns non-success by `D_grant` from its start, zero search; move shown still blocked; do not claim recovery. Release cleans up. CR53-R09; evidence for R12. |
| V53-07 | I+A+T/D / system | Each supported frontend: unconfirmed, busy, mailbox-full, actor-gone, reply-lost, engine-failure and terminal requests; a client of a different protocol version. | Messages match the outcome table: unconfirmed states analysis did not start, next step where one exists, possible mark and possible delay, no rollback claim; busy states busy and manual retry; the mismatched client is refused at `hello`; CR53-R10 inequality evaluated with recorded uncertainty. CR53-R08, R10 to R12, R18. |
| V53-08 | T / integration | Lock held for part of the operation; send a move during a gap; one run where the move ends the game. | The actor processes the move before the next attempt (completion time is not the oracle here; M6 times it); terminal case gives non-success, no later latch write or search. CR53-R07, R23. |
| V53-09 | T / integration | Acknowledge the grant; hold the engine. What-if: return success, then failure. Live: first update; final result with no update; failure before any result; failure after the reply. | What-if: no reply before the outcome, exactly one reply. Live: reply at the first engine result or earlier failure, exactly one; a later failure is reported once to the subscriber. Latch stays set. CR53-R19, R26, R27. |
| V53-10 | T+D+I / system per frontend | Delay the save and engine near and past `D_screen`. In separate live cases, return the first result within the limit, send it only after the limit, fail before the first result and before expiry, and send later results and a failure after an on-time first result. After expiry, make a new request and deliver its first result within its own limit. Check another command's limit. | While waiting, the indication is shown. `D_screen` applies to live analysis and what-if replies only. A first result or failure received before expiry is shown. After an on-time first live result, later results and failures are reported even past `D_screen`. When the live command reaches the limit while still waiting (A24), one stop is sent for that request. The screen says analysis did not answer and, for a request needing the Training grant, that the game may be marked. A late result for the expired request is ignored, including while a new request is active, and never replaces the notice. The new request can display its own result. To exercise expiry during the save, inject timing that makes the screen limit expire first. What-if expiry behaviour and handling of other late messages are TBR. CR53-R20, R21, R25, R27, R28, R40 to R42. |
| V53-11 | T / component + integration | Concurrent requests for one game with a held write; abandoned caller; send failure; actor exit; remaining time either side of `A_min` + `R_reply`; late attempts. | Never two attempts outstanding; slot released in each case; shortened wait applied; below `A_min`: zero writes and a not-attempted result (first attempt unconfirmed, after busy `StoreBusy`). CR53-R17, R29 to R31, R37. |
| V53-12 | T / integration | Re-run CT-APP-AU-01, -04 and -05 (B12 §4) against the retry loop. | Their B12 pass criteria hold for first-attempt success and for success after a retry. CR53-R03, R04, R07. |
| V53-13 | T / component (`chess-store`) | Use the new method against a held lock, with success and with an error; then run another write on the writer connection. | The connection's previous busy timeout (5 s) is in force afterwards on the success and error paths. The panic path is not claimed to restore it; a writer that restarts opens a new connection `[OBS by reviewer, not by SE]`. CR53-R22 (RR-16). |
| V53-14 | T / component + integration | End the session actor after delivery without a reply; lose the Store writer's reply; inject `Internal` from the save, first attempt and after a busy one; return `Unavailable` from the save; return `Internal` from the preceding read (A20). Injected cases need S1. | Actor end, lost reply and `Internal` from the save give `AnalysisGrantUnconfirmed` with no retry; `Unavailable` from the save and `Internal` from the read keep their codes; zero searches in all. CR53-R14, R24. |
| V53-15 | T / integration | Design cases A12, A15, A18: stop, ask again, move, takeback, game end and last screen closing during the retries (built part: cancel input, moves, game end). A25: hold the first result after a successful save and, in four runs, make the request stale by move, takeback, game end and last watching screen closing. Also exercise explicit stop and a newer request before the first result, and each end of a live stream after a reply. | Zero searches after a stop during the save. Zero further attempts for each R33 trigger. Each stop-before-result case, including each of the four post-save stale cases, gives one non-success reply stating that the request stopped before a result. For a Training grant the reply includes the possible mark. Releasing the held engine result gives no second reply for that request. After an earlier live reply, exactly one end indication is sent. Another request's search keeps running. CR53-R32, R33, R35, R36, R39. |
| V53-16 | T / integration | Design case A13: core shutdown with two or more games mid-grant, signal wired as 8.2 B-2; also a new request afterwards. | No attempt sent and no save started once the signal is seen; unanswered attempt gives unconfirmed, otherwise `Closed`; every loop ends; total time recorded. CR53-R34, R38. |
| V53-17 | T / integration | Design case A21 (S1): hold the save; send a move; release to success. | The move is applied before the grant reply; result stopped; zero searches. CR53-R32 (queued-move case TBR). |
| V53-18 | T / component | Design case A23: cancel input raised during a grant. | The gateway call returns; exactly one `Denied` audit entry; no `Allowed`. CR53-R03. |
| V53-19 | T / integration | Design case A22: engine factory fails; separately, engine fails after an acknowledged grant. | First: mark call never made, latch false, pre-save message class. Second: latch true, after-grant message class. NFR-9; outcome table; CR53-R19, R26. Wire message not testable until `chess-a0r.3.14`. |

Verification owner must allocate permanent IDs, finalize test configuration and artifact locations, and apply CR53-MP-01 and its seams before execution. The parameter estimates may be used as declared branch fixtures; they are not verified values. No case is allocated for process exit during the grant write (design case S12): no CR-53 record traces to it, and existing Store coverage was not checked. No test or runtime measurement has been run. Verification supports specified behavior, not a power-loss, universal scheduling or full-availability claim.

## Availability trace and options (`chess-a0r.3.118`)

### For Brian: what can go wrong, in plain language

Before analysis starts in a Training game, the app saves a mark saying analysis was used. While one part of the app (the game's "handler", one per open game) waits for that save, it can do nothing else for that game. All games in one app process also share one database writer. **Nothing here is accepted. Approving the CR-53 contract and your branch-build ruling accept no stall.**

Two cases matter. The times are worked out from the design and source code; **nothing has been built or measured.**

1. **The database is busy** (someone else is writing). The save is tried for up to about 10 s, each try about 1.5 s.
   - A move in that game waits for the try in progress.
   - Moves in other open games can wait about 1.5 s for each game that is saving.
   - If another window resets the player, this game should stop within 2 s. It can take about 3.5 s or more. If a third writer keeps holding the database, there is no limit while it holds it, with or without analysis.
2. **The save never returns** (a stuck disk or a defect). The 10 s message still reaches the person who asked for analysis, but the game stays frozen with no time limit. No other move, resign, abort, reset stop or clean close of that game gets through. Because the writer is shared, moves and clean closes in other games in the same process stop too. Moves already confirmed are safe. The only way out known today is to quit or kill the app and resume.

### Trace against requirements

Tags: `[OBS]` read in source or document, `[INF]` inferred. The lease tick, takeback, clocks timers, server and front-ends are not built.

| Requirement | Busy database (bounded tries) | Save never returns | Finding |
|---|---|---|---|
| PLY-7 / TBD-30 (EST): front-end stops a voided game within 2 s and tells the user | 2 s tick period + rest of an attempt (about 1.5 s) + read and writer queue + the check itself: about 3.5 s or more `[INF]` | No limit | **Exposed.** The 2 s equals the tick period, so there is no margin even when idle `[INF]` |
| PLY-7, lease check under a held lock (independent of CR-53) | `lease_beat` is a **write** (immediate transaction, writer thread, 5 s busy wait) `[OBS coord.rs lease_beat; store.rs write; open.rs BUSY_TIMEOUT]`. While another writer holds the lock it fails busy after up to 5 s and detects nothing; designed into the actor loop (DD-APP-10), it would also hold that game's moves and every game's writes for that wait `[INF]` | No limit, for every open game in the process | **Exposed; new finding SE-118-1.** Resolves the `[UNV]` in design OI-3. Needs a finding record |
| PLY-7, move in the window is stored and the game stays voided | A grant on a voided game fails with a store error; the design does not make the game void itself from it `[OBS repo/game.rs set_analysis_used; INF]` | Not reached | Held for data; detection still waits for the tick |
| NFR-2: no completed move lost | Held: an acknowledged move is journalled and flushed first | Held for acknowledged moves. A move sent but not yet handled is unconfirmed and is lost if the app is killed; a move journalled but waiting on the writer is kept `[INF]` | Not breached as read |
| NFR-9: a failed operation gives a message and next step | Analysis: held by R01, R08 to R12, R17, R18 | The analysis caller gets a message. A **move** caller has no time limit in `chess-app` `[OBS session.rs make_move]`; front-ends with their own limit would say the core is not responding; the CLI has none designed `[INF]` | **Exposed** |
| NFR-8 (EST): input feedback within 100 ms while a search or background analysis runs | No search in this game during the save. Applies if background analysis runs; feedback that waits for the handler would miss `[INF]` | Same, with no limit | Exposed only if a front-end ties feedback to the reply; U-5 |
| DAT-3: recorded think time per move | A held move is stamped when handled, so think time includes the wait `[OBS session.rs]` | The move is never recorded | **Exposed** (accuracy of record) |
| RULE-4: clocks | The stalled game is Training, so untimed. A **Strict** game in the same process can wait about 1.5 s per saving game between a move being stamped and shown, while the opponent's clock already runs `[OBS stamp before persist; INF]` | That Strict game freezes, including its flag timer once built `[INF]` | **Exposed through the shared writer** (`chess-a0r.3.146`) |
| RULE-5: clock restored to its last recorded value; suspend on tab close (Q66) | Suspend of the stalled game waits for the attempt | Not suspended or recorded until restart. Strict games: 1 s checkpoints stop if their handlers wait on the writer, so the "at most 1 s lost" design estimate would not hold `[INF]` | **Exposed** |
| PLAT-4: stopping `chess serve` suspends each open game and exits 0 | Sessions are stopped one after another `[OBS session.rs shutdown]`; with several games mid-attempt the 5 s estimate (architecture §4.8) can be passed `[INF]` | Shutdown never completes in `chess-app` as coded (no overall limit). A forced exit leaves games without a suspend record `[INF]` | **Exposed** |
| ENG-3: computer move within its time limit | The stalled game is on the human's turn (ANA-1), so none there. Another game's computer move can be shown late by the writer wait `[INF]` | Other games' computer moves are not applied | Exposed for other games, if the limit is read to the move shown |
| RULE-2, GAME-2, GAME-4: resign, abort, ending a game, freeing the slot | Delayed; no time limit stated | Blocked until restart | No stated limit breached; user cannot end the game |
| DAT-4: one front-end per live game | Held | Held: the stuck process keeps the lock, so the game cannot be resumed elsewhere until it is quit or killed `[INF]` | Held; limits recovery |
| DAT-7: all-or-nothing store actions; a reset in the **same** process | Waits for the handler `[INF; PlayerService not built]` | Reset commits, but the live game's void step cannot finish `[INF]` | To be checked when built |
| Mailbox (design estimate: 64 waiting, 2 s) | Later commands queue; analysis is limited to one attempt per game (R31), callers waiting for it are not limited | Mailbox fills; later commands get an internal error after 2 s | No requirement; adds to NFR-9 |

**Diagnostic route (none exists today).** NFR-10 already requires logging of store errors, but a save that never returns raises no error. A proposed observable, not yet a requirement: log a warning, and tell the user, when a handler has waited on one save longer than a set time (value TBD).

### Options for Brian (Q-B1)

No option below is approved or designed. Effort is relative and not estimated. Options can be combined.

| Option | What it does, plainly | Cost | Consequence: helps / does not help |
|---|---|---|---|
| **A. Measure first, change nothing** | Finish the branch build; measure waits (M6, M11; M10 once the tick exists) | None beyond planned work | Gives real numbers. All exposures above stay. Merge stays blocked until you decide |
| **B. Ordinary moves never wait for the database** (your database direction, question 1) | A move is confirmed once safely in the game's move log; the database catches up | Medium to high: new design, likely a new store method, independent review, your G2 | Helps ordinary moves in all games and Strict clocks behind the shared writer. Does not help the reset stop, game-ending moves, a move held by its own game's save (needs C), or clean close |
| **C. Take the mark save out of the game's handler** | The game stays responsive while the save runs | High: changes how the mark and game end are ordered (approved CR-47 condition and R06); new G2; delays or reworks the planned build | Helps same-game moves, reset stop and close. Without B, moves still queue at the shared writer. A wrong ordering could record a finished game's mark wrongly |
| **D. Check for a reset separately, by reading only** | A small separate watcher asks "was this game voided?" without needing the write lock, and stops the game even while the handler waits | Medium: app design change and G2; a store change is not expected `[INF]`; the heartbeat write stays separate | Helps the 2 s target under a busy database and a stuck writer. Does not help moves. A stuck disk can still stop reads |
| **E. Make a stuck game visible and closable** | After a set time, tell the user the game is not responding, what is safe, and to quit and reopen; log it; give shutdown an overall time limit and stop games side by side | Low to medium: new requirements and screen wording; value TBD | Does not unfreeze anything and cannot cancel a stuck write. The user learns what happened and how to recover; the server can exit |
| **F. Allow more than 2 s** | Change the PLY-7 figure through change control | Low effort | The other window keeps playing a voided game longer (completed moves are still stored, game stays voided). Covers no stuck save; a held database still has no limit |

**Decided 2026-12-04 (answer 5):** measure (A); design D and E alongside B ("moves never wait"); decide C after measurement; **not F**. D and E are not designed here (planned in B19). **A stuck disk freezing a game remains and comes back to Brian. No stall is accepted.** The "No option below is approved or designed" statement still holds for design approval and gates.

Requirements for B, C, D and E are written after their design (B19). M10 and M11 stay in the protocol (design 6.6).

### Questions put to Brian (answered 2026-12-04)

| ID | Question | Answer |
|---|---|---|
| Q-B1 | Which options above should be designed before merge? | "A": measure; design D and E with "moves never wait"; C after measurement; not F |
| Q-B2 | When the app is shutting down, should it stop starting new tries of the mark save, and report a try still unanswered as "unconfirmed" (R34, R38)? | "A": yes (R34, R38) |
| Q-B3 | Should the "stop retrying" and "stopped before a result" rules also apply when you take back a move, when the game ends, and when the last screen watching leaves? | "A": yes (R33, R35, R39) |

### Limits of this trace

Requirements were checked for those a stalled handler or writer can reach; not a full pass over every requirement. Not analyzed: machine sleep, disk full or read-only, writer-thread restart, the analysis worker's writes, import, backup and restore running at the same time, desktop shell close. SA co-owns `.118`; the SA has not reviewed this section.

## Completeness and quality self-check

| Check | Result / action |
|---|---|
| B17 acceptance | 5 retries within 10 s, save only (R13, R01, R22); about 1.5 s and 0.2 s (R15, R16); busy and manual retry (R17, R18); unconfirmed (R24, R37, R38); reply waits (R19, R26); about 25 s screen limit (R20, R25, R28). The later screen-expiry decisions are recorded in R40 to R42. Estimates marked untested. Retired IDs not reused |
| Coverage | 40 live records (R01, R03, R04, R06 to R42). R33, R34, R38 and R40 to R42 record behaviour decisions. The pre-existing R35, R36 and R39 behaviours passed G2. R35's retry and post-save stale extensions have recorded behaviour decisions. Formats TBR. Each record has a proposed method. Cases V53-01 to -19. 0/40 verified. Project-wide orphan, duplicate and consumer coverage not analyzed |
| Verifiability | Timing oracles wait on measured values; several cases need seam S1 or S2; "about" must become a number with tolerance before baseline. R10 cannot currently be shown to hold (U-1); the moves condition holds only for one game (`chess-a0r.3.146`); M10 cannot run until the lease tick exists |
| Singular/overlap | R01 and R09 overlap; R15 and R29 are two upper limits on one wait; R08 and R18 each join two message contents; R17 and R37 join three conditions, R24 three triggers, R33 six triggers and R40 two command kinds (the shutdown trigger is now split out as R38); R27 overlaps the failed case of R36. For the check |
| Gaps | No record yet for the separate reset check or the stuck-game route (options D, E: to be designed, planned in B19). R42 needs reliable request correlation. Progress validity and the client-known analysis ID remain with `chess-a0r.3.14`. OI-7 is `chess-a0r.3.145`; OI-8 is `chess-a0r.3.146`. TBC-53-11 answered by R17, R30, R37 (for check). App SDD SEQ-APP-04 order (CR53R-12) belongs to SA |
| Authorization | Only this file edited, plus tracker comments. No code, builds, tests, git writes, baselined-document edits, gate action or risk acceptance. Author's own self-check, **not independent** |

## Open items (TBD/TBR/TBC)

| ID | Item | Owner | Close by |
|---|---|---|---|
| TBR-53-01 | (a) Confirm `D_grant`, `A_wait`, `G_retry`, `R_reply`, `A_min`, `D_screen`; measure `E_reply,k`. (b) Per-frontend `P_f`, transport, `M_f` (TBD) | (a) App performance owner + SA + SE; Brian confirms values. (b) Frontend/interface owner + SA | (a) Before merge. (b) Before each frontend is accepted |
| TBR-53-02 | Zero slack in the retry arithmetic, handled by the shortened attempt; whether fewer than 5 retries within 10 s is acceptable in practice | SE + SA; Brian if a figure changes | Before merge |
| TBR-53-03 | Availability trace written (below, for check). Options chosen for design (answer 5): D and E with "moves never wait"; C after measurement; not F. Open: designs of D and E (planned in B19), their requirements, diagnostic route; the stuck-disk remainder returns to Brian (`chess-a0r.3.118`) | SA + SE; acceptance Brian | Before merge |
| TBR-53-04 | Wire encoding of `AnalysisGrantUnconfirmed`, outcome-to-wire codes, live reply shape and later failure report, consumers; any CLI exit class (U-4) | SA/interface and frontend owners (`chess-a0r.3.14`, `.3.17`) | Before protocol baseline |
| TBR-53-05 | Permanent requirement/test IDs, frontend inventory, configuration, procedures | Verification owner + PM configuration owner | Before verification baseline and execution |
| TBC-53-07 | **Closed:** shorter database wait and moves between retries confirmed by inspection (ARCH 1, upheld by re-review); the new Store method is covered by G2 (`chess-a0r.3.138` answer 6). A-53-01 test remains Not Run | SA | Closed 2026-12-03 |
| TBC-53-08 | **Closed:** a delivered attempt whose reply is lost, and a lost writer reply, are unconfirmed (R24; design rows 107 to 109); a typed Store error keeps its code. Applies item 12 `[INF]`; for the re-check to confirm | SA + SE | Closed 2026-12-03 |
| TBC-53-09 | **Closed:** SA confirms a different `protocol_version` is refused at `hello`; no separate fallback `[OBS by SA, architecture §5.6]` | SA | Closed 2026-12-03 |
| TBC-53-10 | **Closed as method, untried:** a script named by `CHESS_STOCKFISH` that never answers on its first run and becomes the real binary on its second (ARCH 8.1). The override must be an absolute path `[OBS locate.rs]` | SA + software engineer | Try before the first M7 run |
| TBC-53-11 | **Answered, for check:** a very late delivery is not attempted; "database busy" only after a real busy answer (R17, R30, R37; RC-01) | SA; checker | `chess-a0r.3.108.9` |
| TBR-53-08 | **Closed** 2026-12-04 by answer 1 (R34, R38) | SE | Closed |
| TBR-53-09 | R33 and R35 during retries decided by answer 2. R35 reply for the four post-save stale events before the first result decided by follow-up 1. Open: formal gate and wire shape, what-if mapping, the indication for an end after an earlier reply (R36), and whether a reset-voided game counts as "game end" (TBC) | SE, protocol owner and Brian | With `chess-a0r.3.14` |
| TBR-53-11 | Live expiry notice and late-result behaviour decided by follow-up 2. Open: formal gate, wording and presentation, request correlation and wire shapes, what-if expiry mapping, exact timer tie handling and rules for other late messages | SE, frontend and protocol owners, and Brian | Before UI and CLI front-ends are built |
| TBR-53-10 | Queued move behind a successful save (OI-9, rule C-4): unchecked design | SA; checker | `chess-a0r.3.108.9` |

TBR-53-06 (item 14) is closed by `chess-a0r.3.126` and answer 5; the architecture §5.1 text stays with SA and the protocol owner. All dates are tied to events; no calendar date is set.

## Decision state

| ID (design) | State | Still open |
|---|---|---|
| U-1 (DEC-1, `chess-a0r.3.141`) | Answered "C": change how the engine starts (`.163`) | G2 on the engine design not given; R10 open |
| U-2 (DEC-4, `chess-a0r.3.146`) | Answered for the branch build: "My CR-53 G2 still stands for the brand build with the shared-writer limit." | Design choice made (answer 5); acceptance of the shared-writer limit still before merge |
| U-3 (DEC-2) | Answered "A": R33 | Extended 2026-12-04 (answer 2). Remaining: TBR-53-09 |
| U-4 (DEC-5, DEC-6) | The earlier R35 and R36 behaviour passed G2, "formats later". Follow-up 1 decides the post-save stale extension | Extension's formal gate, wire shapes (`chess-a0r.3.14`), CLI exit class (possibly G3, `.3.17`) |
| U-5 | **Answered "A"** 2026-12-04: leave NFR-8 as it is | None |
| U-6 (DEC-3) | **Answered "A"** 2026-12-04. At the live screen limit the front-end sends stop and says the game may be marked. Follow-up 2 adds the analysis-did-not-answer notice and ignoring a late result for that request (R40 to R42) | TBR-53-11 |
| U-7 (DEC-7) | Answered "A": both seams, test-only | None |

## Carry list for controlled edits (`chess-a0r.3.108.7`; RC-03, Q-16)

| Carry | Items |
|---|---|
| Recorded and approved scope | Earlier recorded behaviour decisions and gate scopes. Parameters as untested estimates. R01, R03, R04, R06 to R31; R32, R33 (all six triggers), R34, R38; earlier R35, R36, R39; original R40 and possible-mark notice in R41. NFR-8 unchanged. R17, R24, R30, R37 only once `chess-a0r.3.108.9` accepts the corrections |
| Decided behaviour, gate pending | R35 post-save stale reply and R41 to R42 live timeout additions, as recorded in the two follow-ups |
| Marked TBR | Every format, wording and wire shape (design 6.3, 6.4, section 5); the 6.3 and 6.4.2 mechanisms; the name of the end indication after an earlier reply (R36); the `Closed` result of design O2; the queued-move rule (OI-9); remaining TBR-53-09 and TBR-53-11 items |
| Not carried | Engine-start design (`.163`); design 6.1 per-path times as a target; any design or requirement for options B, C, D or E |

The `chess-a0r.3.108.8` acceptance "equals G2-approved design" cannot cover the TBR rows, or the behaviour decisions not worded as G2, without PM wording.

## Disposition of CR53-SA-REV-02 (this round, requirements side)

Proposed by the author; the targeted re-check decides. `chess-a0r.3.141` and `.3.142` stay open.

| Finding | Disposition | Where / what remains |
|---|---|---|
| RR-01 (`.3.141`) | Applied on the requirements side: `E_max` retired and split, R10 open, measurement M7, engine table | Design 6.1 (SA); U-1 |
| RR-02 | Applied | R01, R03, R09; V53-01 to -03, -06 |
| RR-03 | Applied, option (a) | R15; unbounded read and queue time stated; V53-05, M1 |
| RR-04 (REQ rows) | Applied | Header, relayed decisions, row 14, parameters, R10, R19, R20, R21 (unchanged text: its "awaits its reply" already ends at the first live result), R26 to R28, V53-09, -10, TBC-53-07. Stop or preemption before the first result is design work (SA) |
| RR-05 | Applied | Confirmations, A-53-01, `R_reply`, `A_min`, R29 to R31, ESC-4 ruling, stop-record owner |
| RR-06 | Records proposed (R32, R33, R35) | **Open, before merge;** R33 needs U-3 |
| RR-07 | Exposure restated, with OI-8 | Open (`chess-a0r.3.118`); U-2 |
| RR-08 | Applied; SA agrees CR53-MP-01 (ARCH 8.1) | Revised M6 not yet seen by SA; seams: U-7 |
| RR-09 | Applied | CR-47 trace table; controlled record in `.108.7`/`.108.8` |
| RR-10 | Applied, design row 97 kept | R17, R24, V53-01 (b), (c) |
| RR-11 | Applied | R16, R23, V53-05, V53-08; early exhaustion note |
| RR-12 | Records and cases added (R34, M11, V53-16) | Open: server stop budget residual |
| RR-13 | Dispositioned: no new record | SA to remove the claim; U-5 |
| RR-14 | Applied on the requirements side | Outcome table, older-client position (TBC-53-09), dispatcher exception (R13). Design table and controlled-text list: SA |
| RR-15 | Dispositioned: limits of the passes recorded | Exit class U-4; `.108.8` acceptance wording is PM's |
| RR-16 | Applied on the requirements side | V53-13; design case A10 wording: SA |

## Reconciliation with design v0.4

*History of the v0.5 round. Where it differs from the records above (R33 pending, open items), this version governs.*

| Design item | Requirements response |
|---|---|
| 8.1 single protocol | Accepted; CR53-MP-01 here is the protocol |
| 8.1 M1 (connection back at 5 s) | Added |
| 8.1 M6 `k` rule | Accepted, and **corrected further:** both rules add the 100 ms apply lock wait `W`, which an idle baseline does not contain. Design case A9 has the same omission |
| 8.1 M7 stimuli | Added (P2, background lane, from grant acknowledgment) |
| 8.1 shutdown and stop cases | R32, R34 added; R33 pending U-3; M11, M12; V53-15, -16 |
| S1, S2 | Agreed test-only; decision U-7 |
| TBC-53-08 | R24 extended; V53-14; M13 |
| TBC-53-09, -10 | Closed; -10 untried |
| OI-6 | `E_max` split, `R_reply`, `A_min`, R31 ruling, save lock wait, "no less than", A-53-01 all in v0.4 or here |
| OI-8 shared writer thread | Condition on the pass, R23, R31 note, M6, U-2 |
| 6.1 engine times | Table replaced by the design figures, with reap allowances |
| 6.3, 6.4 | R35, R36, R32, R33; R27 note |
| A-53-02 (listed changes) | Taken in above. No line-by-line independent reconciliation |

**Assumption A-53-04 (replaces A-53-03):** this draft matches CR53-SA-ARCH-01 v0.6 as read at sha256 prefix `331b7090` (sections 0, 3 to 6, 8, 9.2 and 13.1; not line by line elsewhere). Validate: fresh check.

## Design v0.6 section 13.1 (Q-17 to Q-23) and points for the checker

| Item | Applied |
|---|---|
| Q-17 | R34, R38 decided (v0.7); `Closed` of O2 stays design, now in the TBR carry row |
| Q-18 | R33 triggers (v0.7); R32 cites answer 2 |
| Q-19 | R35, R39 during retries. Follow-up 1 now decides the post-save reply for four stale events. The end indication after an earlier reply stays TBR |
| Q-20 | R40 and R41 with A24. Follow-up 2 carries the updated notice and late-result rule in R41 and R42 |
| Q-21 | NFR-8 unchanged (v0.7) |
| Q-22 | Answer 5 in the availability section; B to E requirements follow design |
| Q-23 | Carry list, M12, V53-15 aligned; V53-16 already matched |

| Point | Disagreement or doubt (SE; for `chess-a0r.3.108.9`) | Proposed |
|---|---|---|
| CK-1 | R33 says "no further grant attempt", but the App learns of a move or game end only when the actor handles it. An attempt message already sent after a busy result could be delivered and then refused as stale, with no write `[INF from design 3, C-3]` | Confirm that a refused-stale delivery is not an "attempt", or reword R33 to "no further save" |
| CK-2 | Design C-3 treats any leaving of `InProgress` as stopped, which would include suspend. No recorded words cover suspend as a separate cause (design 6.4.1 says so) | Mark the suspend case TBR, or show it only arises from closing or the last screen leaving |
| CK-3 | Design v0.6 section 5 and section 6.3 treated the post-save stale reply differently | Follow-up 1 resolves the reply for four events. Align the sections with that scope and keep the end indication and format pending |
| CK-4 | A24 includes expiry "during the save". With `D_grant` about 10 s inside `D_screen` about 25 s this arises only with injected values or a large front-end delay `[INF]` | Say so in A24 |
| CK-5 | A24 inferred that a late answer should not replace the message | Follow-up 2 decides that late results for an expired live request are ignored. Treatment of other late messages stays TBR |


## Disposition of re-check findings RC-01 to RC-08 (requirement side)

Proposed by the author; a checker decides. No bead is closed here.

| Finding | Applied here | Remains |
|---|---|---|
| RC-01 (`.108.13`) | Definitions; R17, R30, R37; outcome table; M3; V53-01, -05, -11 (Q-1, Q-2, Q-4, Q-5) | Check; test |
| RC-02 (`.108.14`) | R32, R33, R34, R38 separated with their authority; M11, V53-16 wired as 8.2 B-2 (Q-7 to Q-9) | `.108.10` work order to carry B-2 (PM); shutdown behaviour decided 2026-12-04 |
| RC-03 (`.108.14`) | Carry list records prior G2 scope for R35, R36 and R39, and the follow-up behaviour decisions with gate pending. Formats TBR (Q-10, Q-16) | `.108.8` acceptance wording (PM) |
| RC-04 (`.108.13`) | R24, outcome table, M13, V53-14 | Check; test |
| RC-05 (`.108.15`) | M6 trial isolation and exclusion; M7, M11, M12, M13 (Q-12) | In place before the first run; not run |
| RC-06 (`.108.15`) | Outcome table split; V53-19 | Wire (`.3.14`) |
| RC-07 (`.108.15`) | Follow-up 1 resolves the R35 post-save reply for four stale events. R36 end-indication wording remains TBR. Epoch in the CR-47 trace, mechanism TBR. V53-15, -17 and -18 | Design check (`.108.9`) |
| RC-08 (`.108.15`) | Header, decisions, passes, gaps, seams brought up to date; U-2 quoted (Q-13 to Q-15) | None known on this side |

**Next step:** fresh independent check of this version and the trace below; then `chess-a0r.3.108.7`. Q-B1 to Q-B3 are answered (2026-12-04).

## Change log

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-12-02 | Initial CR-53 draft requirement/measurement and verification trace; all cases Not Run. |
| 0.2 | 2026-12-02 | `chess-a0r.3.108.4`: applied CR53-SE-POS-01 §6. R02, R04–R08, R10 reworded; R11, R12 added; `C_inflight`, `H_retry` withdrawn; new error code (item 12, TBC); no deadline value, measure first (item 15); retry (13) and reply wait (14) carried as TBR with both alternatives; V53-01 to -07 updated; TBR-53-06 added. All cases Not Run. |

| 0.3 | 2026-12-02 | `chess-a0r.3.108.4` (B17): G2 retry contract applied. R02 and both R05 variants retired; R13 to R25 and V53-08 to -10 added; parameters given untested starting values; R10 takes the reply-waits form; positions text dispositioned. All cases Not Run. |
| 0.4 | 2026-12-03 | Correction round for CR53-SA-REV-02 (`chess-a0r.3.142`, `.3.141`): 2026-12-03 answers 5 and 6; R01, R03, R09 bound the operation; R15 limited to the save's lock wait; R10, R16, R17, R19, R20, R23, R24 reworded; R26 to R31 and V53-11 to -13 added; `E_max` retired; engine-time table; CR-47 trace; one proposed measurement protocol; decisions U-1 to U-5. No approved figure changed. All cases Not Run. |
| 0.5 | 2026-12-03 | Reconciled with design v0.4: R24 covers a lost reply; R32 to R36 (R33 pending) and V53-14 to -16 added; protocol M1, M6, M7 revised and M11 to M13 added; engine table replaced with design figures including reap allowances; shared-writer limit (OI-8) recorded against the pass condition; TBC-53-08 to -10 closed, -11 opened; decision list aligned with DEC-1 to DEC-7. No approved figure changed. All cases Not Run. |
| 0.6 | 2026-12-04 | Applied design v0.5 section 13 (Q-1 to Q-16) and RC-01 to RC-08: definitions; R08, R17, R24, R30, R32 to R36 revised; R37 to R39 added; R33 decided, R35 and R36 behaviour passed G2; protocol M3, M6, M7, M10 to M13; V53-01, -05, -11, -14 to -16 revised, -17 to -19 added; outcome table; carry list; availability trace and options (`chess-a0r.3.118`). No approved figure changed. All cases Not Run. |
| 0.7 | 2026-12-04 | Brian's timeout answers 1 to 5: R33 extended to takeback, game end and last screen closing; R35 covers those during retries; R34, R38 decided; R40, R41 added (screen limit expiry); NFR-8 unchanged; availability options decided for design (D, E with "moves never wait"), C deferred, F rejected; no stall accepted. All cases Not Run. |
| 0.8 | 2026-12-04 | Design v0.6 section 13.1 (Q-17 to Q-23) applied: R32, R33, R40, R41, M12, V53-10, V53-15 and carry list aligned; checker points CK-1 to CK-5. No approved figure changed. All cases Not Run. |
| 0.9 | 2026-12-04 | Recorded two follow-up decisions in `chess-a0r.3.108`. R35 covers four post-save stale cases before a first result. R41 and new R42 cover the timeout notice and late-result handling. Updated V53-10, V53-15 and the carry list. The extensions' formal gate, protocol and what-if mapping remain pending. All cases Not Run. |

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

## Appendix C: v0.3 text replaced in v0.4 (history only, not in force)

Verbatim v0.3 lines. Table rows are prefixed "v0.3" in the first cell.

### Header, decisions, definitions and notes

> **Artifact:** CR53-SE-REQ-01 · **Version:** 0.3 · **Date:** 2026-12-02 · **Owner:** Systems Engineer · **Stance:** Engineer  
>
> **Scope / status:** task `chess-a0r.3.108.4`, B17 acceptance (v0.2 was B16, v0.1 B15 `chess-a0r.3.108.1`). **Draft.** The CR-53 contract passed G2 (`chess-a0r.3.126`, relayed); this requirement text has not been independently checked, registered or baselined. The G2 line permits building on a branch and measuring; no merge, no closure of `chess-19w.7`, no risk acceptance. Local IDs are provisional until the verification/requirements owner registers them. All time and count figures are **untested estimates**. Superseded text is kept in the appendices. The timeout design is being revised in parallel (`chess-a0r.3.108.5`) and is not assumed here.
>
> **Condition on the pass:** the architect must still confirm that this one save can use a shorter database wait and that moves are not held up between retries. If either fails, the matter returns to Brian. Neither is confirmed in this document.
>
> - **Grant operation:** everything the App does for one user command to obtain the grant, from before first enqueue to the grant result. It includes all attempts and gaps and excludes the engine.
>
> - **Grant attempt:** one try at the analysis-mark save within a grant operation. **Busy result:** an attempt reports the database busy and not written (assumption A-53-01).
>
> `R_auto`, `A_wait` and `G_retry` leave no slack: 6 x 1.5 s + 5 x 0.2 s = 10.0 s, before any mailbox wait, read or scheduling time `[INF]`. `D_grant` therefore governs, and fewer than 5 retries may run (TBR-53-02). `C_inflight` and `H_retry` remain withdrawn; their IDs and names are not reused. Timeout race arbitration and clock uncertainty must be specified before test.
>
> R13 limits retries per user command; it does **not** limit separate user commands. The number of senders waiting on a stalled actor is not bounded by any record here; repeated commands could fill the mailbox and fail moves `[INF]` (availability trace, TBR-53-03). DAT-7 lists the store-changing user actions that must be all-or-nothing; analysis is not in that list. The SE reads the list as its scope: an unconfirmed grant, or an engine failure after acknowledgment, can leave the game marked although no analysis was shown.
>
> **Assumption A-53-01 (TBC, SA):** a busy result from the analysis-mark save means nothing was written (CR53R-11). If not shown, R17 must not be read as "not marked", and busy-after-doubt falls under R24.
>
> Verification owner must allocate permanent IDs, finalize test configuration, fault injection, number of repetitions, clock tolerance, decision rule and artifact locations before execution. The parameter estimates may be used as declared branch fixtures; they are not verified values. No case is allocated for process exit during the grant write (design case S12): no CR-53 record traces to it, and existing Store coverage was not checked. No test or runtime measurement has been run. Verification supports specified behavior, not a power-loss, universal scheduling or full-availability claim.
>
> Approving the CR-53 contract does not accept the actor stall. Current source inspection reported by the reviews shows the actor awaits Store, and an accepted writer closure can continue after the caller stops waiting. Retries are started only after a busy result, so a stalled write is not retried. A caller response deadline is therefore not proof of bounded actor or Store recovery. No CR-47-specific recovery time or supported restart policy was found in the reviewed artifacts; NFR-8 addresses feedback during analysis and is not evidence of an actor-recovery bound. **TBR-53-03:** SA and SE trace the full applicable availability requirements (`chess-a0r.3.118`, incomplete; at least PLY-7 / TBD-30, the 2 s stop of a voided game, may be exposed) and define an observable diagnostic/support route before the stall is put to Brian; if a bounded actor recovery is required, route the added behavior/contract through change control. Do not classify this open issue as an accepted risk.
>
> TBR-53-06 (item 14) is closed by `chess-a0r.3.126`; confirmation of architecture §5.1 text stays with SA and the protocol owner. All dates are tied to events; no calendar date is set.
>
> **Next step:** reconcile with the revised design (`chess-a0r.3.108.5`), then independent re-check (`chess-a0r.3.108.6`).
>

### Contract row

| Item | Subject | Contract as passed | Treatment here |
|---|---|---|---|
| v0.3 14 | Reply | Waits for the engine; screen limit about 25 s for live analysis and what-if only (10 s save + up to about 9 s engine worst case + margin); screen shows it is still working | R19 to R21, R25; R10 uses the former 14-W2 form |

### Parameters

| Parameter | Meaning | Starting value | Status |
|---|---|---|---|
| v0.3 `D_grant` | Maximum monotonic time of the grant operation; attempts and gaps do not reset it | about 10 s | TBR; App performance owner + SA + SE; measured and confirmed before merge |
| v0.3 `A_wait` | Maximum wait of one attempt for the database | about 1.5 s | TBR; as `D_grant`; SA confirms feasibility first |
| v0.3 `E_max` | Worst-case engine time after acknowledgment | up to about 9 s | TBR; SA + SE; measured before merge (CR53R-10) |
| v0.3 `D_screen` | Frontend reply time limit, live analysis and what-if only | about 25 s | TBR; frontend owner + SA; before merge, rechecked per frontend |

### Requirement records

| Provisional ID | Proposed statement | Source / rationale | Verification | Status |
|---|---|---|---|---|
| v0.3 CR53-R01 | When an eligible grant attempt starts and no valid reply is received, the App shall return a timeout non-success at the App boundary no later than `D_grant` ms after that attempt starts. | B12 §2.3 and §3; bound the entire wait. App gateway/session boundary (suggested). | T / component: controlled monotonic clock; pre-enqueue, enqueue/reply boundary and stalled reply cases return by `D_grant`, accounting for predeclared clock tolerance and arbitration. | Draft; `D_grant` TBR (about 10 s, untested); Not Run. |
| v0.3 CR53-R03 | For a grant attempt that ends without durable-grant acknowledgment, the App shall start zero engine searches for that attempt. | B12 §2.1; avoid unrecorded analysis. App gateway / engine boundary (suggested). | T / component and integration: spy records `search=0`, `progress=0`, and no `Allowed` audit for failed or timed-out attempt. Separate pre-enqueue and post-enqueue cases. | Draft; Not Run. |
| v0.3 CR53-R08 | When an analysis grant ends unconfirmed, each supported frontend shall show a message that states that analysis did not start and gives the user's next step where one exists. | NFR-9. Frontend/transport owners jointly; encoding and fallback TBD by SA. | T/D / system per supported frontend and older-client compatibility fixture: reviewed message shown; behavior on unsupported versions matches approved fallback. No next step is yet verified for a persistent stall. | Draft; frontend inventory, message and fallback TBD; Not Run. |
| v0.3 CR53-R09 | While the Store call prevents the session actor from processing a grant, the App shall return a non-success for the affected attempt by `D_grant` at the App boundary. | B12 §3 bounded response; do **not** infer actor restart. App boundary (suggested). | T / integration (design case A9): hold Store/actor with barrier past `D_grant`; caller receives non-success, no search; a move is shown still blocked; release barrier for cleanup. | Draft; `D_grant` TBR; Not Run. |
| v0.3 CR53-R10 | For each supported frontend with a command deadline, the time from command dispatch to display of the latest grant result shall fit within that deadline with a stated margin. | NFR-9 outcome; items 13 and 14. App/transport/frontend jointly (suggested). | A+T / system per frontend: `P_f + D_grant + E_max + transport_f + M_f <= D_screen`. With the estimates, about 10 + 9 leaves about 6 s for the other terms. Measured values and uncertainty recorded. | TBR values; Not Run. |
| v0.3 CR53-R13 | For one user command that needs an analysis grant, the App shall make no more than `R_auto` automatic retries of the grant attempt, counted across all layers. | Item 13 contract; prevents the general one-retry rule (architecture §5.5) or a transport replay stacking on top. App gateway (suggested). | T / component, and dispatcher and transport once they exist: attempts at most 1 + `R_auto` per command; no hidden replay. | TBR values; Not Run. |
| v0.3 CR53-R15 | The App shall limit the database wait of each grant attempt to `A_wait`. | Item 13 contract. App/Store (suggested). | T+A / integration: held database lock; each attempt ends within `A_wait` plus predeclared tolerance. | TBR; SA confirmation pending; Not Run. |
| v0.3 CR53-R16 | When a grant attempt returns a busy result and a retry is permitted, the App shall wait `G_retry` before starting that retry. | Item 13 contract. App gateway (suggested). | T / component, controlled clock: gap equals `G_retry` within predeclared tolerance. | TBR value; Not Run. |
| v0.3 CR53-R17 | When every started grant attempt has returned a busy result and R13 or `D_grant` permits no further attempt, the App shall return `StoreBusy`. | Item 13 contract ("database busy"); reuse of the existing code (TBC, SA). App result mapping (suggested). | T / component and integration: lock held throughout, for both limit by count and limit by time; `StoreBusy`, zero searches. | Draft; A-53-01 TBC; Not Run. |
| v0.3 CR53-R19 | When a live analysis or what-if grant is acknowledged, the App shall send the reply to that command only after the engine returns a result or a failure. | Item 14 contract. App gateway; protocol owner (`chess-a0r.3.14`). | T / integration: engine held; no reply before release; success and failure each give one reply. A failure leaves the latch set. | Draft; Not Run. |
| v0.3 CR53-R20 | When a live analysis or what-if command is dispatched, each supported frontend with a command time limit shall wait `D_screen` for the reply before it ends the command. | Item 14 contract. Frontend/transport owners (suggested). | T / system per frontend: reply just inside the limit is shown; no reply ends the command at `D_screen` within tolerance. | TBR value; Not Run. |
| v0.3 CR53-R23 | While a grant operation is waiting between grant attempts, the App shall process move commands for that game. | Condition on the G2 pass (moves not held up between retries). Session actor/gateway (suggested). | T / integration: move sent in a gap completes before the next attempt starts; if it ends the game, R07 applies. | Draft; SA confirmation pending; Not Run. |
| v0.3 CR53-R24 | When a grant operation ends without the App knowing whether the Store latch committed, the App shall return `AnalysisGrantUnconfirmed`. | Item 12 contract; B12 §§2.1-2.3; replaces R02. App result mapping (suggested). | T / component and integration: expiry during enqueue, before submission, before commit, after commit/before reply, and lost reply; rollback never asserted. | Draft; encoding TBR; Not Run. |

### Verification cases

| ID | Method / level | Preconditions / stimulus | Pass criterion and trace |
|---|---|---|---|
| v0.3 V53-01 | T / component | Inject clock and barrier; block mailbox acceptance; run (a) a mailbox-wait failure before the deadline and (b) expiry of the deadline during enqueue. | (a) Known pre-enqueue failure is non-success. (b) `AnalysisGrantUnconfirmed`. Both: duration ≤ `D_grant` plus predeclared tolerance; zero accepted actor messages and searches. CR53-R01, R03, R24. |
| v0.3 V53-02 | T / component | Accept message, hold reply; exercise reply immediately before, at and after deadline under defined arbitration. | Exactly one result per attempt; late reply cannot turn timeout into success; timeout returns `AnalysisGrantUnconfirmed`; elapsed bound holds; no search/progress/Allowed for timed-out attempt. CR53-R01, R03, R24. |
| v0.3 V53-03 | T / integration | Barrier before Store submission, before commit, and after commit/before reply; timeout and release each in separate fixture. | Each accepted timeout returns `AnalysisGrantUnconfirmed`; actual Store false/true matches controlled barrier observation, not assumed rollback; no false success; zero searches. CR53-R03, R24. |
| v0.3 V53-05 | T / component + integration | Inject busy on 0 to 6 attempts, each other error, unknown outcome, and slow busy so that count or time ends the operation; concurrent commands and cancellation; dispatcher and transport replay once they exist; one other Store write under lock. | At most 1 + `R_auto` attempts; retry only after busy; each wait within `A_wait`, gap `G_retry`, operation within `D_grant`; all busy gives `StoreBusy`; unknown gives `AnalysisGrantUnconfirmed`; at most one grant write active; no search before acknowledgment; other writes unchanged. CR53-R06, R13 to R17, R22, R24. |
| v0.3 V53-06 | T / integration | Hold Store indefinitely past `D_grant`; send a move; later release barrier. | Affected caller returns non-success by `D_grant`, zero search; move shown still blocked; do not claim recovery. Cleanup releases barrier. CR53-R09; evidence for R12. |
| v0.3 V53-07 | I+A+T/D / system | Each supported frontend and version/fallback combination; unconfirmed outcome and terminal request. | Reviewed message states analysis did not start, next step where one exists, possible mark and possible delay, with no rollback claim; CR53-R10 inequality holds with recorded uncertainty; busy message states busy and manual retry. CR53-R08, R10 to R12, R18. |
| v0.3 V53-08 | T / integration | Lock held for part of the operation; send a move during a gap; one run where the move ends the game. | Move completes before the next attempt; terminal case gives non-success, no later latch write or search. CR53-R07, R23. |
| v0.3 V53-09 | T / integration | Acknowledge the grant; hold the engine, then return success and failure. | No reply before the engine outcome; exactly one reply; latch stays set. CR53-R19. |
| v0.3 V53-10 | T+D+I / system per frontend | Delay save and search near and past `D_screen`; check another command's limit. | Indication shown while waiting; limit applies as stated to live analysis and what-if only. CR53-R20, R21, R25. |

### Positions disposition

| Proposed text | Disposition |
|---|---|
| v0.3 `R_auto` = 0, exception to architecture §5.5 | Not applied; superseded by item 13. `R_auto` = 5. Architecture §5.5 and App SDD §6 still need an SA amendment for this one save |

### Positions rows also adjusted

> v0.3: "| R01, R03, R09 unchanged | Statements unchanged |"; R07 note ended "R13 to R25 grant rules do not create a grant for it."

### Self-check

| Check | Result / action |
|---|---|
| v0.3 B17 acceptance | 5 retries within 10 s, save only (R13, R01, R22); about 1.5 s and 0.2 s (R15, R16); busy and manual retry (R17, R18); unconfirmed (R24); reply waits (R19); about 25 s screen limit (R20, R25); estimates marked untested; positions text dispositioned; retired IDs not reused |
| v0.3 Coverage | 23 live records (R01, R03, R04, R06 to R25); each has a proposed method. Cases V53-01 to -10. 0/23 verified. R11, R12 via V53-07. Project-wide orphan, duplicate and consumer coverage not analyzed |
| v0.3 Verifiability | Timing oracles wait on measured parameters, tolerance and arbitration; "about" must become a number with tolerance before baseline |
| v0.3 Singular/overlap | R01 and R09 overlap; R08 and R18 each join two message contents; R17 joins two stop conditions. For the independent reviewer |
| v0.3 Gaps | No record for stop, newer request or takeback during the up to about 10 s save (CR53R-07; owner `chess-a0r.3.13`, not checked here). No message record for engine failure after acknowledgment beyond NFR-9. App SDD SEQ-APP-04 order (CR53R-12) belongs to SA |
| v0.3 Authorization | Only this file edited. No code, tests, merge, gate action or risk acceptance. Author's own fresh check, **not independent** (`chess-a0r.3.108.6`) |

### Open items

| ID | Item | Owner | Close by |
|---|---|---|---|
| v0.3 TBR-53-01 | (a) Measurement protocol, envelope, tolerance, decision rule; confirm `D_grant`, `A_wait`, `G_retry`, `E_max`, `D_screen`. (b) Per-frontend `P_f`, transport, `M_f` (TBD) | (a) App performance owner + SA + SE; Brian confirms values. (b) Frontend/interface owner + SA | (a) Protocol before first run; values before merge. (b) Before each frontend is accepted |
| v0.3 TBR-53-02 | Zero slack in the retry arithmetic; whether fewer than 5 retries within 10 s is acceptable in practice | SE + SA; Brian if a figure changes | Before merge |
| v0.3 TBR-53-04 | Wire encoding of `AnalysisGrantUnconfirmed`, consumers, old-client fallback; reuse of `StoreBusy` (TBC) | SA/interface and frontend owners | Before protocol baseline |
| v0.3 TBC-53-07 | SA confirmations: shorter database wait for this save only; moves not held up between retries; A-53-01. Failure of either of the first two returns to Brian | SA | Before build relies on them |

### v0.3 Measurement plan — on a branch, before merge; protocol to approve before execution

1. **Owner/configuration:** App performance owner and SA identify release-candidate revision, supported frontend/transport list, supported OS/device/storage configurations, workload, clock source/resolution and instrument calibration/uncertainty. PM confirms baseline. All are TBC before the measurement protocol is approved; no facility or platform qualification is assumed.
2. **Measure stages:** instrument monotonic timestamps for command dispatch, grant start, enqueue accepted/failed, actor dequeue, Store read begin/end, writer queue/transaction begin/commit or failure, reply send/receive, timeout, transport response and frontend display. Record queue occupancy, concurrent games/requests, Store contention, warm/cold state and injected fault conditions. Correlate by opaque request ID without exposing paths or sensitive marker bytes.
3. **Scenarios:** normal and high supported load, full mailbox, delayed actor, Store read delay, SQLite busy/write delay, cancellation/disconnect, late commit, and stalled Store. Define representative load envelopes, sample size, repetitions, percentile/maximum decision rule and uncertainty **before running**. Owner: performance/verification owner with SA and SE; due before G2 budget approval. Unknown envelope or missing frontend means no validated bound for that case.
4. **Sequence (item 15):** the mechanism is built on a branch with adjustable parameters (`chess-a0r.3.108.10`, subject to its dependencies). First measure in-process, without transport; transport and CR53-R10 stay open until each frontend exists. Also record attempts per operation, per-attempt wait, gap, move latency during gaps and engine time from acknowledgment (cold start and kill point included). Nothing merges until the figures are measured and a human decision confirms or changes them.
5. **Budget construction:** confirm or revise `D_grant`, `A_wait`, `G_retry`, `E_max`, `D_screen` and component allocations from observed distributions plus justified queue, Store read/write, scheduler and measurement margins. Establish supported conditions and a deterministic timeout behavior even when a stage stalls indefinitely. Check the CR53-R10 inequality for each frontend when it can be measured and report overruns/outliers. Observed sample maxima are **not** proof of a hard worst-case bound; analytical assumptions or bounded mechanism evidence must be stated separately.
6. **Decision and configuration:** App/SA/SE propose the value and rationale; obtain the human decision, then baseline values and procedures before verification. A failed inequality, unsupported client or unexplained tail is an open finding, not permission to silently lengthen a client timeout or accept a risk. `chess-19w.7` also needs code, executed tests and independent review before it can close.

## Appendix D: v0.4 text replaced in v0.5 (history only, not in force)

Verbatim v0.4 lines, quoted, in the order replaced.

> **Artifact:** CR53-SE-REQ-01 · **Version:** 0.4 · **Date:** 2026-12-03 · **Owner:** Systems Engineer · **Stance:** Engineer  
> **Scope / status:** bounded correction round for CR53-SA-REV-02 (`.pm/CR-53-rereview-2026-12-03.md`; findings `chess-a0r.3.142`, requirements side, and `chess-a0r.3.141`). v0.3 was task `chess-a0r.3.108.4` (B17). **Draft.** Not re-checked, registered or baselined. The CR-53 contract passed G2 (`chess-a0r.3.126`, relayed) and that pass covers the new `chess-store` method (`chess-a0r.3.138`, relayed); this requirement text has no approval of its own. The G2 line permits building on a branch and measuring; no merge, no closure of `chess-19w.7`, no risk acceptance. Local IDs are provisional until the verification/requirements owner registers them. All time and count figures are **untested estimates**. **The approved 25 s screen limit cannot be shown to cover the engine on several paths (see "Engine time against the approved screen limit"; decision U-1).** Superseded text is kept in the appendices. The architecture draft (`.pm/CR-53-timeout-architecture.md`) is being revised in parallel; statements about it here refer to its v0.3.
> **Condition on the pass:** the architect had to confirm that this one save can use a shorter database wait and that moves are not held up between retries. CR53-SA-ARCH-01 section 1 confirms both by inspection `[INF]`, and CR53-SA-REV-02 section 2 upheld them. The shorter wait needs a new `chess-store` method, which Brian's G2 covers (answer 6). A move that arrives during an attempt still waits for that attempt. Nothing has been built or tested.
> - **Unconfirmed (unknown) outcome:** the App cannot determine whether the latch committed; no rollback is implied. **`AnalysisGrantUnconfirmed`:** the new public error code for it.
> | `E_reply,whatif` | Time from grant acknowledgment to the what-if reply (engine completion or failure) | TBD. The former basis "up to about 9 s" does not hold (see below) | SA + SE; measured before merge (protocol M7) |
> `R_auto`, `A_wait` and `G_retry` leave no slack: 6 x 1.5 s + 5 x 0.2 s = 10.0 s, before any mailbox wait, read or scheduling time `[INF]`. The design therefore shortens an attempt's lock wait to what remains after `R_reply` (R29): under a continuous lock the sixth attempt starts near 8.5 s, waits about 1.3 s and ends near 9.8 s `[INF]`. `D_grant` governs, and fewer than 5 retries may run (TBR-53-02). Some busy codes return at once, so six attempts can also end after about 1 s `[INF]`; that is expected and R17 applies. `A_wait` bounds only the save's lock wait. The preceding game read (5 s busy timeout and an unbounded wait for a free read connection), the writer-thread queue and disk I/O are not bounded by `A_wait`; `D_grant` covers them at the caller only. `C_inflight` and `H_retry` remain withdrawn; their IDs and names are not reused. `E_max` is retired in v0.4 and not reused. Timeout race arbitration and clock tolerance are set in the measurement protocol.
> ## Engine time against the approved screen limit (RR-01, `chess-a0r.3.141`)
>
> The 25 s limit was shown to Brian as 10 s save + "up to about 9 s engine worst case" + margin. **That 9 s is not a worst case.** Engine start restarts once after a handshake timeout, the 5 s handshake limit applies to each of two waits (`uciok`, then `readyok`) in a start, and a further `readyok` wait of up to 5 s can precede the search `[OBS chess-engine driver.rs start, handshake, expect, prepare; config.rs: handshake 5 s, hard kill grace 2 s, kill reap up to 1 s]`.
>
> Sums of configured limits `[INF]`. Nothing was measured, and these are not proven worst cases: pipe writes (each also limited to 5 s), the up to 1 s reap of a killed process, disk, scheduling, transport and display are left out. What-if search limit 2 s, so failed at 4 s after `go`; live cap 10 s, so failed at 12 s after `go`. The design owns the per-path restatement (ARCH 6.1).
>
> | Path | What-if, engine: one 5 s per start / every wait at its limit | With the 10 s save | Live, engine silent after `go`: same two readings | With the 10 s save |
> |---|---|---|---|---|
> | Warm, no restart | 4 s / 9 s | 14 s / 19 s | 12 s / 17 s | 22 s / 27 s |
> | Cold, one start | 9 s / 19 s | 19 s / 29 s | 17 s / 27 s | 27 s / 37 s |
> | Cold, one restart | 14 s / 29 s | 24 s / 39 s | 22 s / 37 s | 32 s / 47 s |
> | Interactive analysis lane held by another search | Add the time that search still holds the lane; no separate limit applies (the interactive lane preempts only background work) `[OBS arbiter.rs]` | | Same | |
>
> A healthy live search is expected to give a first result about 1 s after it starts (ANA-1, TBD-19, `EST`). The live columns show how late a **failure** before the first result can be declared.
>
> **What cannot hold:** with the approved figures, it cannot be shown that 25 s covers the 10 s save plus the engine on the cold, restart, lane-held or silent-engine paths. On those paths the screen can give up on a request that is still working, with the game already marked. R10 is kept as written and stays open; no approved figure is changed. This is **decision U-1** (see "Decisions for Brian").
>
> | CR53-R23 | When a move command for a game is sent during a gap between grant attempts, the session actor shall process that move before it processes the next grant attempt of that game. | Condition on the G2 pass (moves not held up between retries); RR-11 (order of processing, not completion time). Session actor/gateway (suggested). | T / integration: record actor processing order for a move sent in a gap; if it ends the game, R07 applies. | Draft; confirmed by inspection (ARCH 1.2); Not Run. |
> | CR53-R24 | When `D_grant` ends while a delivered grant attempt is unanswered, or before any attempt of the grant operation has returned a result, the App shall return `AnalysisGrantUnconfirmed`. | Item 12 contract; B12 §§2.1-2.3; replaces R02; RR-10 (design rows 95 and 97). In the second case this request may have written nothing; the code says the game's mark is not shown, and another request may set it. App result mapping (suggested). | T / component and integration: expiry while waiting to send with no earlier result, during enqueue, before submission, before commit, after commit/before reply, and reply withheld to the deadline; rollback never asserted. | Draft; encoding TBR; `Closed` and other Store errors TBC-53-08; Not Run. |
> | CR53-R27 | When a live analysis engine fails after the reply has been sent, the App shall report the failure to the subscribed front-end. | NFR-9; RR-04; answer 5. App/protocol owner; the message shown is governed by NFR-9. | T / integration, then D per frontend: fail the engine after the first result; one failure report reaches the subscriber and a message states what failed and any next step; the latch stays set. | Draft; event shape TBD (U-4); Not Run. |
> R13 limits retries per user command; it does **not** limit separate user commands. R31 limits what each game has in the mailbox; the number of callers waiting to send for a game is not limited by any record `[INF]` (availability trace, TBR-53-03). DAT-7 lists the store-changing user actions that must be all-or-nothing; analysis is not in that list. **SE reading, not in Brian's relayed words and not approved:** the list is the scope of DAT-7, so an unconfirmed grant, or an engine failure after acknowledgment, can leave the game marked although no analysis was shown.
> **Assumption A-53-01:** a busy result from the analysis-mark save means nothing was written (CR53R-11). Supported by inspection `[INF]` (ARCH 4; mapping and call order upheld by CR53-SA-REV-02). Commit-failure rollback and the commit hook were not re-read by that reviewer `[UNV]`, and the injected commit-time failure test is Not Run. If it fails, R17 must not be read as "not marked", and busy-after-doubt falls under R24.
> | Never delivered because the mailbox is full | Analysis did not start; try again. Not worded as an internal fault | TBR; the general `Internal` mapping words this badly |
> | Session actor gone without a reply | Analysis did not start. Not worded as "game not found" for a game that exists; no claim that nothing was saved | TBR; the general `NotFound` mapping words this badly. See TBC-53-08 |
> | Other Store error | Analysis did not start; no claim that nothing was saved | existing code; wording TBR |
> | NFR-8 | Related only. It applies while an engine search or background analysis runs, not during the up to about 10 s save. **SE disposition (RR-13):** no record extends the 100 ms feedback to the save wait, so the design's claim that input feedback "stays within NFR-8" there should be removed (SA). R21 requires an indication, not an input response time. Extending it would be a new requirement for Brian (U-5) |
> | NFR-9 | R08, R11, R12, R18, R27 and the outcome table above |
> This is intended as the **one** protocol for CR-53. SA agreement is required before the first run (TBR-53-01); once agreed, design section 8 refers to it and keeps only its cases. Sample counts and rules are protocol choices, not measured facts. All cases are Not Run.
> | M1 | `D_grant`, `R_auto`, `A_wait`, `G_retry` as **mechanism**; R29 | Second connection holds the write lock throughout | 30 operations | Every operation ends `StoreBusy` by `D_grant` + `J`; at most 1 + `R_auto` attempts; each lock wait at most its permitted wait + `J`; each gap at least `G_retry` less clock resolution; latch false. Attempts run are reported; if 5 retries do not fit, Brian is given the numbers (TBR-53-02) | Yes |
> | M6 | Moves are held for at most one attempt | Baseline: 200 idle non-ending moves, maximum `B`. Then lock held, **at least two concurrent requests** for one game and a **second game** with its own grant; non-ending moves in gaps and during attempts | 30 operations per placement | Gap move: processed before the next attempt, latency at most `B` + `J`. Move during an attempt: at most the rest of that attempt + `B` + `J`. Second-game move: at most `A_wait` + `B` + `J` | Yes; game-ending moves, resign and abort are recorded without a pass limit |
> | M7 | `E_reply,whatif`, `E_reply,live` | Real engine in process: warm; cold; forced handshake restart; lane held by another interactive search. Time to first update and to completion | 30 per path and kind | Report distribution and maximum; every sample above `D_screen` less `D_grant` (15 s with the estimates) is listed for U-1. No sample set proves a bound. A forced restart needs a way to delay the real engine's first handshake (TBC-53-10); without it that path is Not Run | Yes for engine time; excludes transport and display |
> **Test seams (to be decided before `chess-a0r.3.108.12` starts).** S1: a `test-support` failpoint that holds the analysis-mark write in `chess-store`, enabled for `chess-app` tests. A second connection's lock only produces busy, no such failpoint was found, and `chess-app`'s `test-support` enables only the engine's `[OBS chess-app/Cargo.toml]`. S2: tokio `test-util` for paused time, as a development dependency only; it is not enabled today `[OBS]`. SE proposes admitting both, classified by SA and the software engineer under the SWE gate. Without S1, V53-03 (barrier parts), V53-06, design cases A5 and A9b are **Not Run: no seam**. Without S2, the at-deadline instant of V53-02 and design case A3, and controlled-clock cases, are **Not Run: no seam**, unless an injected clock replaces it.
> **Exit of the branch measurement:** M1, M2, M4, M5, M6, M7 and the buildable parts of M8 reported with raw samples; M3 tested as a rule; M9 and M10 stated as open. Observed maxima are **not** a worst-case proof and are estimates for other machines. A failed pass rule is an open finding, not permission to lengthen a limit or accept a risk. Values are then proposed by App, SA and SE, decided by Brian, and baselined before verification. `chess-19w.7` also needs code, executed tests and independent review before it can close.
> | V53-05 | T / component + integration | Inject busy on 0 to 6 attempts, immediate and slow busy, each other error and an unanswered attempt, so that count or time ends the operation; concurrent commands and cancellation; dispatcher and transport replay once they exist; one other Store write under lock. | At most 1 + `R_auto` attempts; retry only after busy; each save lock wait within `A_wait`; gap at least `G_retry`; operation within `D_grant`; all busy gives `StoreBusy`; unanswered gives `AnalysisGrantUnconfirmed`; at most one grant write active; no search before acknowledgment; other writes unchanged. CR53-R06, R13 to R17, R22, R24. |
> | V53-07 | I+A+T/D / system | Each supported frontend: unconfirmed, busy, mailbox-full, actor-gone and terminal requests; a client of a different protocol version. | Messages match the outcome table: unconfirmed states analysis did not start, next step where one exists, possible mark and possible delay, no rollback claim; busy states busy and manual retry; the mismatched client is refused at `hello`; CR53-R10 inequality evaluated with recorded uncertainty. CR53-R08, R10 to R12, R18. |
> | V53-08 | T / integration | Lock held for part of the operation; send a move during a gap; one run where the move ends the game. | The actor processes the move before the next attempt (completion time is not the oracle); terminal case gives non-success, no later latch write or search. CR53-R07, R23. |
> Verification owner must allocate permanent IDs, finalize test configuration and artifact locations, and apply CR53-MP-01 and its seams before execution. The parameter estimates may be used as declared branch fixtures; they are not verified values. No case is allocated for process exit during the grant write (design case S12): no CR-53 record traces to it, and existing Store coverage was not checked. No case covers shutdown with grants in two or more games (RR-12, not in this round). No test or runtime measurement has been run. Verification supports specified behavior, not a power-loss, universal scheduling or full-availability claim.
> Approving the CR-53 contract does not accept the actor stall, and neither does the 2026-12-03 answers. Current source inspection reported by the reviews shows the actor awaits Store, and an accepted writer closure can continue after the caller stops waiting. Retries are started only after a busy result, so a stalled write is not retried. A caller response deadline is therefore not proof of bounded actor or Store recovery. No CR-47-specific recovery time or supported restart policy was found in the reviewed artifacts; NFR-8 addresses feedback during analysis and is not evidence of an actor-recovery bound. **TBR-53-03:** SA and SE trace the full applicable availability requirements (`chess-a0r.3.118`, incomplete). CR53-SA-REV-02 (RR-07) judges PLY-7 / TBD-30, the 2 s stop of a voided game, **exposed**: the 2 s equals the lease heartbeat period, so an attempt in progress can push the stop to about 3.5 s or more `[INF, reviewer; tick not built]`. Define an observable diagnostic/support route before the stall is put to Brian (U-2); if a bounded actor recovery is required, route the added behavior/contract through change control. Do not classify this open issue as an accepted risk.
> | Coverage | 29 live records (R01, R03, R04, R06 to R31); each has a proposed method. Cases V53-01 to -13. 0/29 verified. R11, R12 via V53-07. Project-wide orphan, duplicate and consumer coverage not analyzed |
> | Verifiability | Timing oracles wait on measured values and on CR53-MP-01 agreement; several cases need seams S1/S2; "about" must become a number with tolerance before baseline. R10 cannot currently be shown to hold (U-1) |
> | Singular/overlap | R01 and R09 overlap; R15 and R29 are two upper limits on one wait; R08 and R18 each join two message contents; R17 and R24 join conditions. For the targeted re-check |
> | Gaps | Stop or stale request: `chess-a0r.3.13` acceptance now carries "starts no search" `[OBS bd show]`; no record or acceptance says no further **attempt** is started (RR-06, U-3). No record or design says what a stop or preemption before the first live result replies (RR-04 design gap, SA). Shutdown during a grant (RR-12). App SDD SEQ-APP-04 order (CR53R-12) belongs to SA |
> | TBR-53-01 | (a) SA agreement to CR53-MP-01 and decision on seams S1, S2; confirm `D_grant`, `A_wait`, `G_retry`, `R_reply`, `D_screen`; measure `E_reply,k`. (b) Per-frontend `P_f`, transport, `M_f` (TBD) | (a) App performance owner + SA + SE; Brian confirms values. (b) Frontend/interface owner + SA | (a) Agreement before the first run and seams before `chess-a0r.3.108.12`; values before merge. (b) Before each frontend is accepted |
> | TBR-53-03 | Actor-availability obligations (including PLY-7 / TBD-30), diagnostic/support route, whether bounded recovery needs a separate decision (`chess-a0r.3.118`) | SA + SE | Before merge |
> | TBC-53-08 | Design rows 99 to 100 return `Closed` and other Store errors as they are, although their commit state is not claimed. Confirm this agrees with item 12 ("outcome unknown gives `AnalysisGrantUnconfirmed`"); if not, extend R24 or return to Brian | SA + SE | Before controlled edits |
> | TBC-53-09 | Older-client position: refusal at `hello` (D-16) makes a separate fallback for the new code unnecessary | SA | Before controlled edits |
> | TBC-53-10 | A way to force one handshake restart with the real engine for M7 | SA + software engineer | Before the first M7 run |
> ## Decisions for Brian
>
> | ID | Question | Options | SE recommendation | When |
> |---|---|---|---|---|
> | U-1 | You approved about 25 s on "up to about 9 s engine worst case". That figure does not hold: with one engine restart the what-if engine time is 14 s on the simplest reading and 29 s with every wait at its limit, and a silent live engine may be declared failed only 32 to 47 s after the request, the 10 s save included (table above; sums of configured limits, nothing measured). The screen may then give up on a request that is still working, with the game already marked. What do you want? | (a) keep 25 s and accept that on cold, restart, busy-lane or silent-engine paths; (b) raise the limit; (c) change engine start for analysis (warm in advance, or no restart), a wider design change | (a) for the branch only; decide the figure after M7. Confidence Low | Inform now; decide before merge |
> | U-2 | While analysis retries, a move can wait up to about 1.5 s, and stopping a game voided by a reset elsewhere can exceed the 2 s target; a hung save still blocks the game. Accept, or change the design? | After the `chess-a0r.3.118` trace, with costs | None yet | Before merge |
> | U-3 | If you stop analysis, ask again, or move while the app is still retrying, should it stop retrying so that a later attempt does not mark the game? | (a) yes, no further attempts and no search; (b) finish retries, only suppress the search | (a); a save already in progress may still mark the game | Before merge |
> | U-4 | Later gate items: CLI exit class of the new error (possibly G3) and the wire shape of the live reply and later failure (G2) | Decide when `chess-a0r.3.17` and `.3.14` design them | Bring them then | Before those tasks |
> | U-5 | Optional (RR-13): should input feedback within 100 ms also be required during the up to about 10 s save? | (a) leave NFR-8 as it is; (b) add a requirement | (a) for now | No deadline from CR-53 |
>
> | RR-06 | **Not in this round** | Open, before merge; U-3 |
> | RR-07 | **Not in this round** beyond restating the exposure | Open (`chess-a0r.3.118`); U-2 |
> | RR-12 | **Not in this round** | Open, before merge |
> **Assumption A-53-02:** the design stays as CR53-SA-ARCH-01 v0.3 describes except where this round names a change. Validate: SE at the targeted re-check, against the revised design.
> **Next step:** SA finishes the design revision and answers CR53-MP-01, S1/S2 and TBC-53-08 to -10; targeted re-check of RR-01 to RR-05, RR-08 and RR-09 at `chess-a0r.3.108.9`; PM puts U-1 to Brian.
> | RR-08 | Applied as a proposal | CR53-MP-01; SA agreement and seams S1, S2 pending |


## Appendix D: v0.5 text replaced in v0.6 (history only, not in force)

Verbatim v0.5 lines, in the order replaced. Each line is quoted.

> **Artifact:** CR53-SE-REQ-01 · **Version:** 0.5 · **Date:** 2026-12-03 · **Owner:** Systems Engineer · **Stance:** Engineer  
>
> **Scope / status:** reconciliation with design CR53-SA-ARCH-01 **v0.4** (read at sha256 prefix `8c8fa114`), the last editing pass before a fresh re-check. v0.4 was the correction round for CR53-SA-REV-02 (`.pm/CR-53-rereview-2026-12-03.md`; findings `chess-a0r.3.142` and `chess-a0r.3.141`, both open). **Draft.** Not re-checked, registered or baselined. The CR-53 contract passed G2 (`chess-a0r.3.126`, relayed) and that pass covers the new `chess-store` method (`chess-a0r.3.138`, relayed); this requirement text has no approval of its own. Build on a branch and measure; no merge, no closure of `chess-19w.7`, no risk acceptance. Local IDs are provisional. All time and count figures are **untested estimates**. **Two things need Brian:** the 25 s screen limit cannot be shown to cover the engine on several paths (U-1), and "moves are not held up between retries" holds only while one game has a grant in progress (U-2). Superseded text is kept in the appendices.
>
> ## Relayed decisions (2026-12-02 and 2026-12-03)
>
> | 14 | Reply | Reply waits for the engine; for live analysis the about 25 s limit runs until the first engine result (2026-12-03). Screen limit applies to live analysis and what-if only. As shown to Brian on 2026-12-02: 10 s save + up to about 9 s engine worst case + margin; screen shows it is still working | R19 to R21, R25 to R28; R10 uses the former 14-W2 form. The engine figure does not hold (U-1) |
>
> **Condition on the pass:** the architect had to confirm that this one save can use a shorter database wait and that moves are not held up between retries; the 2026-12-02 record says that if either fails the matter returns to Brian. The first is confirmed by inspection `[INF]` (ARCH 1.1) and needs a new `chess-store` method, which his G2 covers (answer 6). **The second is confirmed only in part** (ARCH v0.4 section 1, OI-8): the game's own actor is free in a gap, but all games in a process share one writer thread, so with grants in progress in `k` games a move can wait behind them, about `k` x 1.5 s, during an attempt or in a gap `[INF]`. A move that arrives during an attempt of its own game waits for that attempt. **SE reading:** this limits a condition of the pass, so it should be put to Brian now, before the build is relied on (U-2); whether the condition is met is his judgement. This finding is later than the re-review, which upheld the single-game claim only. Nothing has been built or tested.
>
> **What the passes do not cover (RR-15):** `R_reply`, `A_min`, the one-attempt-per-game permit, the shortened last attempt and the live first-result records are later design. The re-review found the first four inside the approved words `[INF]`; they are checked by independent review, not by the G2 pass.
>
> | CR53-R08 | When an analysis grant ends unconfirmed, each supported frontend shall show a message that states that analysis did not start and gives the user's next step where one exists. | NFR-9. Frontend/transport owners jointly; encoding TBR by SA. | T/D / system per supported frontend: reviewed message shown. Older client: a different protocol version is refused at `hello` (architecture §5.6, D-16), so no separate fallback for the new code is proposed (TBC-53-09). No next step is yet verified for a persistent stall. | Draft; frontend inventory and message TBD; Not Run. |
>
> | CR53-R17 | When at least one grant attempt has returned a busy result, every delivered attempt of the operation has returned a busy result, and R13 or `D_grant` permits no further attempt, the App shall return `StoreBusy`. | Item 13 contract ("database busy"); reuse of the existing code; includes `D_grant` ending while waiting to send a later attempt (RR-10). App result mapping (suggested). | T / component and integration: lock held throughout, for the limit by count and by time; early exhaustion by immediate busy codes; `StoreBusy`, zero searches. | Draft; A-53-01 supported by inspection; Not Run. |
>
> | CR53-R24 | When a delivered grant attempt ends without a reply or without the Store writer's reply to the save, when `D_grant` ends while a delivered attempt is unanswered, or when `D_grant` ends before any attempt of the grant operation has returned a result, the App shall return `AnalysisGrantUnconfirmed`. | Item 12 contract ("outcome unknown"); B12 §§2.1-2.3; replaces R02; RR-10; TBC-53-08 (design rows 101, 103, 107). A lost writer reply surfaces from the save call as `StoreError::Internal` `[OBS thread.rs run]`; a typed Store error that the attempt answers keeps its code. In the third case this request may have written nothing. App result mapping (suggested). | T / component and integration: session actor ends after delivery without replying; writer reply lost; expiry while waiting to send with no earlier result, during enqueue, before submission, before commit, after commit/before reply, and reply withheld to the deadline; rollback never asserted. | Draft; encoding TBR; Not Run. |
>
> | CR53-R30 | When the database lock wait available to a grant attempt is less than `A_min`, the session actor shall make no Store latch write for that attempt. | ARCH 2 and 3; RR-05. Session actor (suggested). | T / component: remaining time just below and at `A_min` plus `R_reply`; below gives zero writes and a busy result. | Draft; `A_min` TBR; Not Run. |
>
> | CR53-R32 | When a live analysis or what-if request is stopped or made stale while the analysis-mark save is being performed, the App shall start no search for that request. | `chess-a0r.3.13` acceptance (added by Brian item 16) `[OBS]`; design 6.4. App gateway / analysis service (suggested). | T / component and integration (design case A12): stop, newer request, move, takeback, game leaving `InProgress`, last subscriber gone; zero searches. | Draft; Not Run. |
>
> | CR53-R33 | **Pending U-3 (DEC-2), not in force:** when a live analysis or what-if request is stopped or made stale during its grant operation, the App shall start no further grant attempt. | Proposed design 6.4 option (a); in no approved words. A save already started may still mark the game. | T / component and integration (A12), including A18: cancelling a queued request does not stop another request's search. | **Proposed; needs Brian's decision**; Not Run. |
>
> | CR53-R34 | When core shutdown begins, the App shall start no further grant attempt. | RR-12; design section 8 (shutdown order). App core / session handle (suggested). | T / integration (A13): two or more games mid-grant; every loop ends and no new attempt starts; total time recorded against the 5 s server stop budget, with no pass limit (residual, `chess-a0r.3.118`). | Draft; Not Run. |
>
> | CR53-R35 | When a live analysis or what-if request is stopped or superseded before its reply, the App shall send one non-success reply stating that the request stopped before a result. | Design 6.3, 6.4; RR-04 design gap. For a Training grant the text says the game may be marked. Shape TBR (U-4). | T / integration (A15): stop and newer request during the save and before the first result; exactly one reply. | Draft; design passed no gate; Not Run. |
>
> | CR53-R36 | When a live analysis search ends after a reply that did not carry its final result, the App shall send exactly one end indication to the subscribed front-end. | Design 6.3 (completed, failed, stopped or superseded). Shape TBR (U-4). | T / integration (A15): each of the four ends; nothing follows the end. R27 gives the failed case. | Draft; design passed no gate; Not Run. |
>
> R13 limits retries per user command; it does **not** limit separate user commands. R31 limits what each game has in the mailbox, not what several games queue on the one writer thread (OI-8); the number of callers waiting to send for a game is not limited by any record `[INF]` (availability trace, TBR-53-03). DAT-7 lists the store-changing user actions that must be all-or-nothing; analysis is not in that list. **SE reading, not in Brian's relayed words and not approved:** the list is the scope of DAT-7, so an unconfirmed grant, or an engine failure after acknowledgment, can leave the game marked although no analysis was shown.
>
> | Unconfirmed | R08, R11, R12 | `AnalysisGrantUnconfirmed`; body TBR |
>
> | Delivered, then the reply lost | As unconfirmed (R24) | `AnalysisGrantUnconfirmed` |
>
> | Typed Store error answered by the attempt | Analysis did not start; no claim that nothing was saved | existing store code |
>
> | Engine failure before the first result | Analysis stopped: the engine failed; for a Training grant the game is marked; start analysis again | existing `EngineUnavailable{cause}` |
>
> | Stopped or superseded before the reply (R35) | Stopped before a result; the game may have been marked | not defined (`chess-a0r.3.14`) |
>
> | §2.3 interface card IF-CR47-01 (single grant request; no public Store signature change) | **Amended:** one message per attempt carrying action, deadline and permit (and the design's position epoch if U-3 (a) is taken); retry loop outside the actor | Retry design `chess-a0r.3.126`; message detail is later design |
>
> | NFR-9 | R08, R11, R12, R18, R27, R35 and the outcome table above |
>
> This is the **one** protocol for CR-53. The SA agrees to it as the single protocol (ARCH 8.1) with changes to M6, M7 and the missing shutdown and stop cases; those are answered below. Agreement between authors is not approval, and the M6 rule as revised here has not been seen by the SA. The design keeps its own cases A1 to A18. Sample counts and rules are protocol choices, not measured facts. All cases are Not Run.
>
> | M3 | `A_min` = 0.1 s | Controlled remaining time either side of the threshold | Component test | R30 branch behaves as stated | Branch rule only; **the value is not measured** |
>
> | M6 | How long moves are held | Baseline: 200 idle non-ending moves, maximum `B`. `W` = the 100 ms lock wait of a move's store apply `[OBS repo/apply.rs APPLY_BUSY_TIMEOUT]`, which a held lock adds. Then lock held: (i) one game with **at least two concurrent requests**; (ii) `k` = 2 and more games, each with its own grant; non-ending moves in gaps and during attempts | 30 operations per placement and `k` | Order: a gap move is processed by its actor before that game's next attempt. (i) gap move at most `B` + `W` + `J`; during an attempt at most the rest of that attempt + `B` + `W` + `J`. (ii) gap or attempt: at most `k` x `A_wait` + `B` + `W` + `J` (SA change, accepted); record writer-queue time | Yes; game-ending moves, resign and abort are recorded without a pass limit |
>
> | M10 | PLY-7 / TBD-30 (2 s) while retries run | None until the lease tick is built | | | **Not confirmable on this branch** (`chess-a0r.3.118`) |
>
> | M11 | Shutdown with grants in progress (R34) | Core shutdown with two or more games mid-grant, lock held (A13) | 30 | No new attempt after shutdown begins and every loop ends; total time reported against the 5 s server stop budget. The budget is **not** a pass rule: the design expects it can be exceeded `[INF]` | Yes for the core; server stop path only when built |
>
> | M12 | Stop or stale request during the grant (R32; R33 if U-3 (a)) | Stop, newer request, move, takeback in a gap and during an attempt (A12) | Component and integration cases | R32: zero searches. R33: zero further attempts; a started write is recorded | When the cancel signal is built; until then **Not Run** (the `.108.10` build has the loop input only) |
>
> | M13 | R24 lost reply; `R_reply` offsets | Actor ends after delivery; writer reply lost; lock released at several offsets near the end of attempt 6 (A16, A17) | Component and integration cases | R24 results; A16 times reported under M2 | Yes with seam S1 where a held or failed write is needed |
>
> **Test seams (Brian's decision U-7 = DEC-7, before `chess-a0r.3.108.12` starts).** S1: a `test-support` failpoint on the new Store method in `chess-store`, with `chess-app`'s `test-support` enabling `chess-store/test-support`. S2: tokio `test-util` for paused time, as a development dependency only. SA and SE both propose admitting both, test-only; the software engineer classifies the change under the SWE gate. S2 reverses an earlier "not admitted" note `[OBS docs/engineering/step2-engine-evidence.md, EF-09 row]`, which is why it goes to Brian. Without S1, V53-03 (barrier parts), V53-06, design cases A5 and A9b are **Not Run: no seam**; without S2, the at-deadline instant of V53-02 and A3, and controlled-clock cases, are **Not Run: no seam** unless an injected clock replaces it.
>
> | V53-01 | T / component | Inject clock and barrier: (a) mailbox full before the deadline; (b) `D_grant` ends while waiting to send, or during enqueue, with no earlier attempt result; (c) `D_grant` ends while waiting to send a later attempt after a busy result. | (a) `MailboxFull`, non-success. (b) `AnalysisGrantUnconfirmed`. (c) `StoreBusy`. All: operation ends by `D_grant` plus tolerance; nothing further delivered; zero searches. CR53-R01, R03, R17, R24. |
>
> | V53-05 | T / component + integration | Inject busy on 0 to 6 attempts, immediate and slow busy, each other error and an unanswered attempt, so that count or time ends the operation; concurrent commands and cancellation; dispatcher and transport replay once they exist; one other Store write under lock. | At most 1 + `R_auto` attempts; retry only after busy; each save lock wait within `A_wait`; gap at least `G_retry`; operation within `D_grant`; all busy gives `StoreBusy`; unanswered or reply lost gives `AnalysisGrantUnconfirmed`; at most one grant write active; no search before acknowledgment; other writes unchanged. CR53-R06, R13 to R17, R22, R24. |
>
> | V53-11 | T / component + integration | Concurrent requests for one game with a held write; abandoned caller; send failure; actor exit; remaining time either side of `A_min` + `R_reply`; late attempts. | Never two attempts outstanding; slot released in each case; shortened wait applied; no write below `A_min`. CR53-R29 to R31. |
>
> | V53-14 | T / component + integration | End the session actor after delivery without a reply; lose the Store writer's reply; answer the attempt with a typed Store error. | First two give `AnalysisGrantUnconfirmed`; the typed error keeps its code; zero searches in all. CR53-R24. |
>
> | V53-15 | T / integration | Design cases A12, A15, A18: stop and stale events during the save and before the first result; each end of a live stream. | Zero searches after a stop during the save; one stopped reply; exactly one end; another request's search keeps running. With U-3 (a), zero further attempts. CR53-R32, R33, R35, R36. |
>
> | V53-16 | T / integration | Design case A13: core shutdown with two or more games mid-grant. | No new attempt; every loop ends; total time recorded. CR53-R34. |
>
> ## Actor stall and explicit residual
>
> Approving the CR-53 contract does not accept the actor stall, and neither does the 2026-12-03 answers. Current source inspection reported by the reviews shows the actor awaits Store, and an accepted writer closure can continue after the caller stops waiting. Retries are started only after a busy result, so a stalled write is not retried. A caller response deadline is therefore not proof of bounded actor or Store recovery. No CR-47-specific recovery time or supported restart policy was found in the reviewed artifacts; NFR-8 addresses feedback during analysis and is not evidence of an actor-recovery bound. **TBR-53-03:** SA and SE trace the full applicable availability requirements (`chess-a0r.3.118`, incomplete). CR53-SA-REV-02 (RR-07) judges PLY-7 / TBD-30, the 2 s stop of a voided game, **exposed**: the 2 s equals the lease heartbeat period, so an attempt in progress can push the stop to about 3.5 s or more `[INF, reviewer; tick not built]`. The shared writer thread adds to it (OI-8), and the design records that server stop with several games mid-grant can pass its 5 s budget. Define an observable diagnostic/support route before the stall is put to Brian (U-2); if a bounded actor recovery is required, route the added behavior/contract through change control. Do not classify this open issue as an accepted risk.
>
> | B17 acceptance | 5 retries within 10 s, save only (R13, R01, R22); about 1.5 s and 0.2 s (R15, R16); busy and manual retry (R17, R18); unconfirmed (R24); reply waits (R19, R26); about 25 s screen limit (R20, R25, R28); estimates marked untested; positions text dispositioned; retired IDs not reused |
>
> | Coverage | 34 live records (R01, R03, R04, R06 to R36), of which R33 is pending U-3 and not in force; each has a proposed method. Cases V53-01 to -16. 0/34 verified. Project-wide orphan, duplicate and consumer coverage not analyzed |
>
> | Verifiability | Timing oracles wait on measured values and on CR53-MP-01 agreement; several cases need seams S1/S2; "about" must become a number with tolerance before baseline. R10 cannot currently be shown to hold (U-1); the moves condition holds only for one game (U-2) |
>
> | Singular/overlap | R01 and R09 overlap; R15 and R29 are two upper limits on one wait; R08 and R18 each join two message contents; R17 and R24 join conditions (R24 now three); R27 overlaps the failed case of R36. For the targeted re-check |
>
> | Gaps | No record for what happens when the screen limit expires (U-6 = DEC-3). Progress validity and the client-known analysis ID of design 6.3 have no record here (protocol work, `chess-a0r.3.14`). Finding records for OI-7 (cancel can stop another request's search) and OI-8 are the PM's to raise. R30 case: see TBC-53-11. App SDD SEQ-APP-04 order (CR53R-12) belongs to SA |
>
> | Authorization | Only this file edited, plus tracker comments. No code, builds, tests, git writes, baselined-document edits, gate action or risk acceptance. Author's own check, **not independent** |
>
> | TBR-53-01 | (a) SA to see the revised M6; U-7 decision on seams S1, S2; confirm `D_grant`, `A_wait`, `G_retry`, `R_reply`, `D_screen`; measure `E_reply,k`. (b) Per-frontend `P_f`, transport, `M_f` (TBD) | (a) App performance owner + SA + SE; Brian confirms values. (b) Frontend/interface owner + SA | (a) Agreement before the first run and seams before `chess-a0r.3.108.12`; values before merge. (b) Before each frontend is accepted |
>
> | TBR-53-03 | Actor-availability obligations (including PLY-7 / TBD-30), diagnostic/support route, whether bounded recovery needs a separate decision (`chess-a0r.3.118`, now including OI-8 and server stop) | SA + SE | Before merge |
>
> | TBC-53-11 | R30 with design pseudocode: a very late first delivery with less than `A_min` left is answered busy although no attempt met a busy database, so R17 can say "database busy" wrongly. SE view: with no earlier busy attempt, unconfirmed (as design row 103) is more accurate; R30 is unchanged and states only that nothing is written | SA, re-check | Before controlled edits |
>
> ## Decisions for Brian
>
> One list shared with design section 9.2, which gives the fuller options. None is taken here.
>
> | ID (design) | Question | Options | SE recommendation | When |
>
> |---|---|---|---|---|
>
> | U-1 (DEC-1) | You approved about 25 s on "up to about 9 s engine worst case". That figure was wrong. With a full 10 s save, the live first result can take up to 23 s warm, 28 s with the pre-search wait, 38 s cold and 49 s with one restart (what-if success 14, 19, 29, 40 s), and a busy engine adds more. These are timer sums, not measurements. The screen may give up on a request that is still working, with the game already marked. What do you want? | (a) keep 25 s, no engine change, accept that on slow paths; (b) raise it (about 55 s would cover every bounded engine path, and a stuck request then takes that long to report); (c) change analysis engine start (for example start and prepare it in advance for a live Training game); (d) the App replies "failed" before the screen limit | (a) for the branch only; measure (M7) before fixing a figure; prefer (c) to raising the limit if start or pre-search time proves material. Confidence Low | Inform now; decide before merge |
>
> | U-2 (DEC-4) | Your G2 assumed moves are not held up between retries. That holds only while one game is saving. With analysis being started in several games at once, a move can wait about 1.5 s for each, even between retries. A move can also wait about 1.5 s during its own game's attempt, and stopping a game voided by a reset elsewhere can take about 3.5 s or more against the 2 s target. A hung save blocks the game. Does the G2 still stand for building on a branch, and do you accept these or want a design change? | (a) continue the branch build and measure (M6, M11), decide acceptance later; (b) stop and redesign (for example move the lease tick or the save off the shared path, or shorter attempts) | Tell Brian now. (a), with nothing accepted until the `chess-a0r.3.118` trace gives costs | The limit now; acceptance before merge |
>
> | U-3 (DEC-2) | If you stop analysis, ask again, or move while the app is still retrying, should it stop retrying? | (a) yes: no further attempt and no search (R33); (b) finish retries, only suppress the search (R32 alone) | (a); a save already in progress may still mark the game | Before merge |
>
> | U-4 (DEC-5, DEC-6) | Later gate items: wire shape of the live reply, progress, end and stop (G2); CLI exit class of the new error (possibly G3) | Decide when `chess-a0r.3.14` and `.3.17` design them | Bring them then | Before those tasks |
>
> | U-6 (DEC-3) | When the screen limit does expire on live analysis or what-if, what happens? | (a) send stop and say analysis did not answer in time and the game may be marked; ignore late answers; (b) today's "core not responding", work left running | (a). A requirement record follows the answer | Before UI and CLI front-ends are built |
>
> | U-7 (DEC-7) | Admit the two test-only seams (one Store failpoint; tokio `test-util`)? | (a) both; (b) failpoint only; (c) neither, with the listed cases Not Run | (a) | Before `chess-a0r.3.108.12` starts |
>
> | U-5 (listed last) | Optional: should input feedback within 100 ms also be required during the up to about 10 s save? | (a) leave NFR-8 as it is; (b) add a requirement | (a) for now | No CR-53 deadline |
>
> **Assumption A-53-02:** this draft matches CR53-SA-ARCH-01 v0.4 as read at sha256 prefix `8c8fa114`; a later design change is not reflected. Validate: fresh re-check.
>
> **Next step:** fresh re-check of RR-01 to RR-05, RR-08 and RR-09, extended to the new design (ARCH 6.3, 6.4) and R32 to R36, suggested at `chess-a0r.3.108.9`; PM puts U-1, U-2 and U-7 to Brian and raises OI-7 and OI-8.
>
> | M7 | `E_reply,whatif`, `E_reply,live` | Real engine in process, measured from grant acknowledgment: warm; warm with a MultiPV change (P2); cold; one forced handshake restart; lane held by another interactive search; lane held by background work. Time to first update and to completion | 30 per path and kind | Report distribution and maximum per path against the design table; every sample above `D_screen` less `D_grant` (15 s with the estimates) is listed for U-1. No sample set proves a bound. Forced restart by the method of ARCH 8.1 (a script named by `CHESS_STOCKFISH`; not tried `[UNV]`); it exercises the `uciok` wait only. The `readyok`-late and silent paths use a scripted spawner (design case A14) | Yes for engine time; excludes transport and display |

## Appendix E: v0.6 text replaced in v0.7 (history only, not in force)

Verbatim v0.6 lines, quoted.

> **Artifact:** CR53-SE-REQ-01 · **Version:** 0.6 · **Date:** 2026-12-04 · **Owner:** Systems Engineer · **Stance:** Engineer  
>
> **Scope / status:** applies the requirement-side changes of design CR53-SA-ARCH-01 **v0.5** section 13 (Q-1 to Q-16; read at sha256 prefix `468bf53b`) and the targeted re-check `.pm/REVIEW-2026-12-03-CR53-CR56-REV01.md` section 1 (RC-01 to RC-08), and completes the availability trace of `chess-a0r.3.118`. **Draft. Not checked** (`chess-a0r.3.108.9` or a fresh checker), registered or baselined; this text has no approval of its own. The CR-53 contract passed G2 and the two stop and end reply rules (R35, R36 behaviour) passed G2; every message format and wire shape is TBR. Build on a branch and measure; no merge, no closure of `chess-19w.7`, no stall or risk accepted. Local IDs are provisional. All time and count figures are **untested estimates**. **For Brian:** the actor-stall options and the open questions in "Availability trace and options" below. Replaced v0.5 text is in Appendix D.
>
> **Scope / status:** applies the requirement-side changes of design CR53-SA-ARCH-01 **v0.5** section 13 (Q-1 to Q-16; read at sha256 prefix `468bf53b`) and the targeted re-check `.pm/REVIEW-2026-12-03-CR53-CR56-REV01.md` section 1 (RC-01 to RC-08), and completes the availability trace of `chess-a0r.3.118`. **Draft. Not checked** (`chess-a0r.3.108.9` or a fresh checker), registered or baselined; this text has no approval of its own. The CR-53 contract passed G2 and the two stop and end reply rules (R35, R36 behaviour) passed G2; every message format and wire shape is TBR. Build on a branch and measure; no merge, no closure of `chess-19w.7`, no stall or risk accepted. Local IDs are provisional. All time and count figures are **untested estimates**. **v0.7** applies Brian's timeout answers 1 to 5 of 2026-12-04 (`chess-a0r.3.108`). The design file is being updated in parallel by the architect and is not re-read for v0.7. Replaced v0.5 text is in Appendix D.
>
> **What the passes do not cover:** `R_reply`, `A_min`, the one-attempt-per-game permit, the shortened last attempt and the live first-result records are later design (the re-review found the first four inside the approved words `[INF]`). Also outside them: message formats and wire shapes, the mechanisms of design 6.3 and 6.4.2, the shutdown rules R34 and R38, the end rule and `Internal` rule of v0.5 until checked, the OI-9 rule, any CLI exit class, any stall or PLY-7 breach, and any merge.
>
> | CR53-R33 | When the user stops a live analysis or what-if request, asks for analysis again, or makes a move in the game while the App is retrying the analysis-mark save for that request, the App shall start no further grant attempt for that request. | Decision 5 (reply "A" to U-3); Q-8. A save already in progress may still mark the game. **TBR, open user question Q-B3:** whether the same rule covers takeback, the game leaving `InProgress` and the last subscriber leaving (not in the recorded words; not decided here). App gateway / analysis service (suggested). | T / component and integration (A12, A18): each of the three triggers in a gap and during an attempt; zero further attempts; a started write recorded; cancelling a queued request does not stop another request's search. Triggers without a built source: Not Run until `chess-a0r.3.13`. | Behaviour decided; draft text; mechanism TBR; Not Run. |
>
> | CR53-R34 | When core shutdown begins, the App shall start no further grant attempt. | RR-12; design section 8 and 8.2 B-2; Q-9. Authority: reviewed design only. Never part of U-3; **no recorded user words** (Q-B2). Results: R38, or `Closed` when nothing of the request is unanswered (design O1, O2). App core / session registry (suggested). | T / integration (A13) with the shutdown signal wired as design 8.2 B-2, two or more games mid-grant: no attempt sent and no save started once the signal has been seen; every loop ends; total time recorded against the 5 s server stop estimate, with no pass limit (`chess-a0r.3.118`). | **TBR** (owner Brian; close before `chess-a0r.3.108.7` edits are final, else carried TBR); Not Run. |
>
> | CR53-R35 | When a live analysis or what-if request is stopped or superseded before its reply, the App shall send one non-success reply stating that the request stopped before a result. | Decision 4: "I pass G2 for the two stop and end reply rules; formats later"; RR-04; Q-10. **TBR:** applying it to a request "made stale" (move, takeback, game leaving `InProgress`, last subscriber gone) is design, not in the passed words (RC-07; Q-B3). | T / integration (A15): stop and newer request during the save and before the first result; exactly one reply. | Behaviour passed G2; format and wire shape TBR (`chess-a0r.3.14`); Not Run. |
>
> | CR53-R38 | When core shutdown begins while a delivered grant attempt is unanswered, the App shall return `AnalysisGrantUnconfirmed`. | Item 12 applied to design O1 `[INF]`; Q-3 (split from R24). Returning early at shutdown is reviewed design only. | T / integration (A13): shutdown while an attempt is held (seam S1). | **TBR** with R34 (Q-B2); Not Run. |
>
> | Core shutdown with a delivered attempt unanswered (R38, TBR) | As unconfirmed | `AnalysisGrantUnconfirmed` |
>
> | Stopped or superseded before the reply (R35, R39); "made stale" TBR | Stopped before a result; for a Training grant the game may be marked | format TBR (`chess-a0r.3.14`) |
>
> | §2.3 interface card IF-CR47-01 (single grant request; no public Store signature change) | **Amended:** one message per attempt carrying action, deadline, permit and the position epoch (taken, since U-3 is answered; mechanism TBR); a private attempt result including not attempted; `Internal` from the save becomes unconfirmed; retry loop outside the actor | Retry design `chess-a0r.3.126`; decision 5; message detail is later design |
>
> | NFR-9 | R08, R11, R12, R18, R27, R35, R39 and the outcome table above |
>
> | NFR-8 | Related only. It applies while an engine search or background analysis runs, not during the up to about 10 s save. **SE disposition (RR-13):** no record extends the 100 ms feedback to the save wait, and design v0.4 has removed its claim that input feedback stays within NFR-8 there. R21 requires an indication, not an input response time. Extending it would be a new requirement for Brian (U-5) |
>
> | M11 | Shutdown with grants in progress (R34, R38; both TBR) | Core shutdown with two or more games mid-grant, lock held (A13), with the shutdown signal wired as design 8.2 B-2 | 30 | No attempt sent and no save started once the signal has been seen; every loop ends; total time reported against the 5 s server stop estimate, which is **not** a pass rule: the design expects it can be exceeded `[INF]` | Yes for the core; server stop path only when built |
>
> | M12 | Stop or stale request during the grant (R32, R33) | Stop, newer request, move, takeback in a gap and during an attempt (A12, A21) | Component and integration cases | R32: zero searches. R33: zero further attempts; a started write is recorded | Built part: cancel input and moves. Stop, newer-request and subscriber sources: **Not Run** until `chess-a0r.3.13` |
>
> | M12 | Stop or stale request during the grant (R32, R33) | Stop, newer request, move, takeback, game end and last screen closing, in a gap and during an attempt (A12, A21) | Component and integration cases | R32: zero searches. R33: zero further attempts; a started write is recorded | Built part: cancel input and moves. Stop, newer-request and subscriber sources: **Not Run** until `chess-a0r.3.13` |
>
> | V53-10 | T+D+I / system per frontend | Delay save and engine near and past `D_screen`; live: fail before the first result, and send results and a failure after it, past `D_screen`; check another command's limit. | Indication shown while the reply is awaited; limit applies to the reply of live analysis and what-if only, and to no later live result; a failure before or after the first result is shown. CR53-R20, R21, R25, R27, R28. |
>
> | V53-15 | T / integration | Design cases A12, A15, A18: stop, ask again and move during the retries; stop and stale events during the save and before the first result; each end of a live stream. | Zero searches after a stop during the save; zero further attempts for the three R33 triggers; one stopped reply, saying for a Training grant that the game may be marked; exactly one end; another request's search keeps running. CR53-R32, R33, R35, R36, R39. |
>
> | V53-16 | T / integration | Design case A13: core shutdown with two or more games mid-grant, signal wired as 8.2 B-2; also a new request afterwards. | No attempt sent and no save started once the signal is seen; unanswered attempt gives unconfirmed, otherwise `Closed`; every loop ends; total time recorded. CR53-R34, R38 (both TBR). |
>
> | B17 acceptance | 5 retries within 10 s, save only (R13, R01, R22); about 1.5 s and 0.2 s (R15, R16); busy and manual retry (R17, R18); unconfirmed (R24, R37, R38); reply waits (R19, R26); about 25 s screen limit (R20, R25, R28); estimates marked untested; retired IDs not reused |
>
> | Coverage | 37 live records (R01, R03, R04, R06 to R39). R33 decided. R34 and R38 TBR (no recorded user words). R35, R36, R39 behaviour passed G2, formats TBR. Each has a proposed method. Cases V53-01 to -19. 0/37 verified. Project-wide orphan, duplicate and consumer coverage not analyzed |
>
> | Singular/overlap | R01 and R09 overlap; R15 and R29 are two upper limits on one wait; R08 and R18 each join two message contents; R17 and R37 join three conditions and R24 three triggers (the shutdown trigger is now split out as R38); R27 overlaps the failed case of R36. For the check |
>
> | Gaps | No record for what happens when the screen limit expires (U-6). No record for a diagnostic or user route when a save never returns (Q-B1, option E). Progress validity and the client-known analysis ID of design 6.3 have no record (`chess-a0r.3.14`). OI-7 is `chess-a0r.3.145`; OI-8 is `chess-a0r.3.146`. TBC-53-11 answered by R17, R30, R37 (for check). App SDD SEQ-APP-04 order (CR53R-12) belongs to SA |
>
> | TBR-53-03 | Availability trace now written (below, for check). Open: Brian's choice (Q-B1), diagnostic route, whether bounded recovery needs a new requirement; includes OI-8 and server stop (`chess-a0r.3.118`) | SA + SE; decision Brian | Before merge |
>
> | TBR-53-08 | R34 and R38: shutdown behaviour has no recorded user words | SE; Brian | Q-B2; carried TBR until answered |
>
> | TBR-53-09 | Whether R33 and R35 also cover takeback, the game leaving `InProgress` and the last subscriber leaving | SE; Brian | Q-B3; with `chess-a0r.3.14` |
>
> | U-5 | Open. Recommendation: leave NFR-8 as it is | No CR-53 deadline |
>
> | U-6 (DEC-3) | Open. Recommendation: front-end sends stop, says analysis did not answer in time and the game may be marked, ignores late answers. A record follows the answer | Before UI and CLI front-ends are built |
>
> | U-2 (DEC-4, `chess-a0r.3.146`) | Answered for the branch build: "My CR-53 G2 still stands for the brand build with the shared-writer limit." | Acceptance or design change before merge: Q-B1 |
>
> | U-3 (DEC-2) | Answered "A": R33 | Extension to other triggers: Q-B3 |
>
> | In force | Recorded decisions; parameters as untested estimates; R01, R03, R04, R06 to R31; R32 (cite `.13`); R33 (three triggers); R35, R36, R39 behaviour. R17, R24, R30, R37 only once `chess-a0r.3.108.9` accepts the corrections |
>
> | Marked TBR | Every format and wire shape (design 6.3, 6.4, section 5 bodies); the 6.3 and 6.4.2 mechanisms; the R33 extension; "made stale" under R35 and R36; R34 and R38 unless Brian passes them; the queued-move rule (OI-9) |
>
> | RC-02 (`.108.14`) | R32, R33, R34, R38 separated with their authority; M11, V53-16 wired as 8.2 B-2 (Q-7 to Q-9) | `.108.10` work order to carry B-2 (PM); Q-B2 |
>
> | RC-03 (`.108.14`) | Carry list; R35, R36, R39 behaviour passed G2, formats TBR (Q-10, Q-16) | `.108.8` acceptance wording (PM) |
>
> | RC-07 (`.108.15`) | "Made stale" TBR on R35, R36; epoch in the CR-47 trace, mechanism TBR; V53-17, -18 (Q-11) | Design check (`.108.9`) |
>
> **Next step:** fresh independent check of this version and the trace below; then `chess-a0r.3.108.7`. PM puts Q-B1 to Q-B3 to Brian.
>
> **SE recommendation (confidence Low to Medium; nothing measured):** keep building on the branch (A) and, before any merge, have the architect design **D and E**, alongside **B**, which you have already asked for. Decide on **C** only if measurements show the same-game wait matters after B. Do not take F yet. Even with B, D and E, a stuck disk can still freeze a game: that remainder would come back to you, and is not accepted here.
>
> ### Open questions for Brian
>
> | ID | Question | SE recommendation |
>
> | Q-B1 | Which options above should be designed before merge? | A now; design D and E with B; C after measurement; not F |
>
> | Q-B2 | When the app is shutting down, should it stop starting new tries of the mark save, and report a try still unanswered as "unconfirmed" (R34, R38)? | Yes |
>
> | Q-B3 | Should the "stop retrying" and "stopped before a result" rules also apply when you take back a move, when the game ends, and when the last screen watching leaves? | Yes. Open: not decided here |
>
> | Decision 5 (`chess-a0r.3.108`, `.108.14`) | reply "A" to U-3. As recorded: if the user stops, asks again or makes a move while the app is still retrying the analysis-mark save, retrying stops for that request: no further attempt and no search; a save already in progress may still mark the game | CR53-R33 | Takeback, game end, last subscriber leaving (open question Q-B3); mechanism |

## Appendix F: v0.7 text replaced in v0.8 (history only, not in force)

Verbatim v0.7 lines, quoted.

> **Artifact:** CR53-SE-REQ-01 · **Version:** 0.7 · **Date:** 2026-12-04 · **Owner:** Systems Engineer · **Stance:** Engineer  
>
> **Scope / status:** applies the requirement-side changes of design CR53-SA-ARCH-01 **v0.5** section 13 (Q-1 to Q-16; read at sha256 prefix `468bf53b`) and the targeted re-check `.pm/REVIEW-2026-12-03-CR53-CR56-REV01.md` section 1 (RC-01 to RC-08), and completes the availability trace of `chess-a0r.3.118`. **Draft. Not checked** (`chess-a0r.3.108.9` or a fresh checker), registered or baselined; this text has no approval of its own. The CR-53 contract passed G2 and the two stop and end reply rules (R35, R36 behaviour) passed G2; every message format and wire shape is TBR. Build on a branch and measure; no merge, no closure of `chess-19w.7`, no stall or risk accepted. Local IDs are provisional. All time and count figures are **untested estimates**. **v0.7** applies Brian's timeout answers 1 to 5 of 2026-12-04 (`chess-a0r.3.108`). The design file is being updated in parallel by the architect and is not re-read for v0.7. Replaced v0.5 text is in Appendix D and replaced v0.6 text in Appendix E.
>
> **Scope / status:** applies the requirement-side changes of design CR53-SA-ARCH-01 **v0.5** section 13 (Q-1 to Q-16; read at sha256 prefix `468bf53b`) and the targeted re-check `.pm/REVIEW-2026-12-03-CR53-CR56-REV01.md` section 1 (RC-01 to RC-08), and completes the availability trace of `chess-a0r.3.118`. **Draft. Not checked** (`chess-a0r.3.108.9` or a fresh checker), registered or baselined; this text has no approval of its own. The CR-53 contract passed G2 and the two stop and end reply rules (R35, R36 behaviour) passed G2; every message format and wire shape is TBR. Build on a branch and measure; no merge, no closure of `chess-19w.7`, no stall or risk accepted. Local IDs are provisional. All time and count figures are **untested estimates**. **v0.7** applies Brian's timeout answers 1 to 5 of 2026-12-04 (`chess-a0r.3.108`). **v0.8** applies section 13.1 (Q-17 to Q-23) of design v0.6 (read at sha256 prefix `331b7090`; not checked). Replaced v0.5 text is in Appendix D and replaced v0.6 text in Appendix E.
>
> | CR53-R32 | When a live analysis or what-if request is stopped or made stale while the analysis-mark save is being performed, the App shall start no search for that request. | `chess-a0r.3.13` acceptance (added by Brian item 16, B16) `[OBS]`; design 6.4.1; Q-7. "During" is defined above. App gateway / analysis service (suggested). | T / component and integration (A12, A21): stop, newer request, move, takeback, game leaving `InProgress`, last subscriber gone; a move queued behind a successful save; zero searches. | Draft text; behaviour on `.13` acceptance (not a G2 pass of its own); queued-move case TBR; Not Run. |
>
> | CR53-R33 | When the user stops a live analysis or what-if request, asks for analysis again, makes a move or takes back a move in the game, the game ends, or the last screen watching the game closes while the App is retrying the analysis-mark save for that request, the App shall start no further grant attempt for that request. | Decision 5; answer 2 of 2026-12-04. A save already under way may still mark the game. **TBC:** a game voided by a reset counts as "game end" `[INF]`. App gateway / analysis service (suggested). | T / component and integration (A12, A18): each of the six triggers in a gap and during an attempt; zero further attempts; zero searches; a started write recorded; cancelling a queued request does not stop another request's search. Triggers without a built source: Not Run until built (`chess-a0r.3.13` and later). | Behaviour decided; draft text; mechanism TBR; Not Run. |
>
> | CR53-R40 | When `D_screen` expires on a live analysis command with no first engine result, or on a what-if command with no reply, the front-end shall send a stop for that request. | Answer 3 of 2026-12-04; U-6. Applying "no first result" to the what-if reply is `[INF]`, TBC. Frontend owners (suggested). | T / system per frontend: hold the reply past `D_screen`; exactly one stop sent for that request; during the retries it has the effect of R33. | Behaviour decided; draft text; stop message format TBR; Not Run. |
>
> | CR53-R41 | When the front-end sends the stop of R40 for a request that needed a Training analysis grant, the front-end shall tell the user that the game may be marked as having used analysis. | Answer 3 of 2026-12-04; NFR-9. Limiting the sentence to a request that needed the mark is `[INF]`. **TBR:** the rest of the wording (for example "analysis did not answer in time") and ignoring a late answer were in the SE recommendation, not in the recorded answer. Frontend owners (suggested). | I + D / each supported frontend: statement shown; no claim of rollback. | Behaviour decided; wording TBR; Not Run. |
>
> | M12 | Stop or stale request during the grant (R32, R33) | Stop, newer request, move, takeback, game end and last screen closing, in a gap and during an attempt (A12, A21) | Component and integration cases | R32: zero searches. R33: zero further attempts; a started write is recorded | Built part: cancel input and moves. Stop, newer-request, takeback and last-screen sources: **Not Run** until built (`chess-a0r.3.13` and later) |
>
> | V53-10 | T+D+I / system per frontend | Delay save and engine near and past `D_screen`; live: fail before the first result, and send results and a failure after it, past `D_screen`; check another command's limit. | Indication shown while the reply is awaited; limit applies to the reply of live analysis and what-if only, and to no later live result; a failure before or after the first result is shown. At the limit with no first result: one stop sent and the possible mark stated. CR53-R20, R21, R25, R27, R28, R40, R41. |
>
> | V53-15 | T / integration | Design cases A12, A15, A18: stop, ask again and move during the retries; stop and stale events during the save and before the first result; each end of a live stream. | Zero searches after a stop during the save; zero further attempts and the stopped reply for each of the six R33 triggers; one stopped reply, saying for a Training grant that the game may be marked; exactly one end; another request's search keeps running. CR53-R32, R33, R35, R36, R39. |
>
> | In force | Recorded decisions; parameters as untested estimates; R01, R03, R04, R06 to R31; R32 (cite `.13`); R33, R34, R38, R40, R41 behaviour; R35, R36, R39 behaviour. R17, R24, R30, R37 only once `chess-a0r.3.108.9` accepts the corrections |
>
> | Marked TBR | Every format and wire shape (design 6.3, 6.4, section 5 bodies); the 6.3 and 6.4.2 mechanisms; replies for "made stale" after the mark is saved (R35) and its end report (R36); the queued-move rule (OI-9); TBR-53-11 items |
>
> | Not carried | Engine-start design (`.163`); design 6.1 per-path times as a target |
>
> The `chess-a0r.3.108.8` acceptance "equals G2-approved design" cannot cover the TBR rows (wording is the PM's).
>
> **Assumption A-53-03 (replaces A-53-02):** this draft matches CR53-SA-ARCH-01 v0.5 as read at sha256 prefix `468bf53b`; a later design change is not reflected. Validate: fresh check. The reconciliation table above records the v0.5 round against design v0.4.
