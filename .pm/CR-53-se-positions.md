# CR-53 Systems Engineer positions: ESC-3, ESC-4, OI-2 and a recast ESC-2

**Artifact:** CR53-SE-POS-01 v1.0 · **Date:** 2026-12-02 · **Owner:** systems-engineer · **Stance:** Engineer · **Bead:** `chess-a0r.3.108` (CR-53, B15)
**Inputs:** `.pm/CR-53-independent-review.md` (pass 2), `.pm/CR-53-timeout-architecture.md` v0.2, `.pm/CR-53-timeout-requirements.md` v0.1, `.pm/CR-47-analysis-used-design-condition-B12.md`, targeted reads of `docs/architecture.md`, `docs/requirements.md`, the App SDD and `session.rs` / `gateway.rs`.
**Status:** Positions on SE-owned items and proposed text. I also wrote the requirements draft, so these positions are not an independent review. No gate passed, no risk accepted, no finding closed, no controlled document edited, nothing built or measured.
**Evidence:** `[OBS]` read, `[INF]` inferred, `[UNV]` unverified.

## 1. Summary

| Item | SE position |
|---|---|
| ESC-3 precondition (no automatic retry) | **Met, with conditions.** `R_auto` = 0 is compatible with B12 §2.3. It departs from architecture §5.5 and the App SDD, so Brian must approve the exception at G2 |
| ESC-4 (`C_inflight`) | **Option (1).** Require at most one grant write active per game. Withdraw the bound on outstanding attempts. Not a decision for Brian |
| OI-2 (CR53-R07) | **Confirmed defect in my draft.** Reworded below to cover grant requests only |
| ESC-2 | **Split into two decisions** (reply shape, deadline value), section 5 |
| OI-3 / ESC-5 | **Not complete.** The G2 package must say that approval accepts no actor stall |

## 2. ESC-3 precondition: B12 §2.3

| Source | Text (paraphrased unless quoted) | Effect |
|---|---|---|
| B12 §2.3 Retry | "Caller may retry after transient Busy/Unavailable". "Bound retries by existing App request policy; do not invent an unbounded loop." `[OBS]` | Retry is permitted, not required. Zero automatic retries is inside the existing bound of one and creates no loop `[INF]` |
| B12 §2.1, §3 | Unknown outcome: the caller may retry idempotently `[OBS]` | Kept. The user can issue the command again |
| B12 §2.2, lost-reply row | Under "Required result": "Retry the same operation; Store set is idempotent." `[OBS]` | **This can be read as requiring a retry.** I read it as stating what a retry must do, consistent with "may" in §2.1 and §2.3. The G2 text must show this reading to Brian |
| Architecture §5.5 `StoreBusy`; App SDD §6 | "Transparent retry once in the core", then show `[OBS]` | **Not compatible** without a recorded exception for the analysis grant |

**Conditions on the ruling**

1. The exception covers the analysis grant only. Other `StoreBusy` handling is unchanged.
2. No layer replays the grant automatically: gateway, dispatcher, transport or front-end.
3. A `StoreBusy` that reaches the caller before the deadline is shown at once with a next step (NFR-9). With a deadline close to or below the 5 s lock wait, it will instead end as "unconfirmed" `[INF]`.
4. The user may retry as a new command. A retry never clears the latch.
5. The exception and the B12 §2.2 reading go in the G2 decision log entry, with matching edits to §5.5 and the App SDD.

**User consequence:** when the store is busy, analysis does not start and the user must try again. A lock that would have cleared during a second attempt is no longer hidden.

**Related point to confirm.** DAT-7 requires listed store-changing user actions to be all-or-nothing. Analysis is not in its list `[OBS]`, and I read the list as its scope `[INF]`. An unconfirmed grant can leave the game marked although no analysis ran. The G2 text should state this reading so that approval does not rest on silence.

## 3. ESC-4: meaning of `C_inflight`

**Ruling: option (1).**

- B12 §2.3 requires grants to be serialized with terminal work in the session actor `[OBS]`. I found no source that limits how many callers may be waiting. My CR53-R06 introduced `C_inflight` without one.
- One active write per actor follows from the actor awaiting each write in its message loop `[OBS session.rs; INF]`. Verification is Not Run.
- A one-attempt permit would add a message field and a new refusal result to meet a need that no requirement states.

**Not resolved by this ruling:** the number of senders waiting up to 2 s is unbounded, the mailbox holds 64, and repeated attempts during a stall could cause `MailboxFull` for moves `[INF]`. This belongs to the OI-3 availability trace. A7 records occupancy. If the trace shows a requirement is breached, reopen ESC-4.

It stays with SE: the changed record is a draft, not a controlled requirement.

## 4. OI-2: CR53-R07 against post-game `WhatIf`

The draft says any retry processed after the game is terminal returns non-success. But a new `WhatIf` on a finished game is post-game analysis: it needs no grant and is allowed (ANA-2 to ANA-4; B12 §2.4; `gateway.rs` skips the grant for a finished game) `[OBS]`. A user cannot tell the difference between "retry" and "new request", so R07 must be about the grant, not the user's command. The replacement is in section 6.

## 5. ESC-2 recast

No server, desktop or protocol code exists, so transport time cannot be measured before G2. The deadline `D_grant` is defined at the App boundary, so I propose that **choosing it need not wait for transport**. The check against each front-end's own timeout (CR53-R10) stays open until that front-end exists.

### 5.1 Decision 2a: does the `Analyze` reply wait for the search?

| Option | Consequence |
|---|---|
| **W1. Reply once the grant is confirmed; results follow as events (recommended)** | The 10 s GUI timeout has to cover only work before the grant, the grant, transport and display. Architecture §5.1 calls `Analyze` a query and the App SDD makes what-if single-shot, so this may need a change to that text; SA and the protocol owner (`chess-a0r.3.14`) must confirm `[INF]` |
| W2. Reply carries the what-if result | The search shares the 10 s. With the design's figures the deadline must be under about 8 s (warm engine) or 3 s (engine start included), before overheads. Allowing the search to run to its kill point (limit plus 2 s, CR53R-10) leaves about 6 s or 1 s `[INF]`. A deadline under 5 s means a busy store is reported as "unconfirmed" |

### 5.2 Decision 2b: the deadline value

**What the sources give:** limits, not a value. The GUI client timeout is 10 s, the SQLite lock wait is 5 s and the mailbox wait is 2 s; all three are estimates. Nothing has been measured. The 8 s figure remains unapproved and is not offered.

| Option | Consequence |
|---|---|
| **V1. Provisional 7 s, marked `ESTIMATE` (recommended; needs W1)** | Basis: the sum of the two waits already built into the grant path (2 s mailbox plus 5 s lock wait). This is arithmetic, **not** a measurement or a worst case: queue time, the read and scheduling are extra. If both waits run to their full length, the result is "unconfirmed". It leaves under 3 s for earlier work, transport and display on the GUI `[INF]`. Code can be tested and, after its reviews, merged. How well the value serves users stays unverified. Brian may name another figure above 5 s and below 10 s; no source picks a point in that range |
| V2. No value now; measure first | Brian approves the contract without a value and separately authorizes building the mechanism on a branch with an adjustable deadline (CR-53 authorizes no implementation). In-process measurements follow the design §5.1 protocol, without the transport term, then a second decision sets the value. Better evidence; no merge and `chess-19w.7` stays open until then |

Leaving the wait unbounded is not offered: `chess-19w.7` requires it to be bounded, and keeping it would need a separate risk decision.

**V1 revisit triggers:** the first measurement run, which must happen before the first front-end integration is accepted; any "unconfirmed" or grant `StoreBusy` seen in test or use; any change to the 10 s, 5 s or 2 s figures or to decision 2a. Under W2, V1 is invalid.

**Neither option closes `chess-19w.7`.** Closure also needs code, executed tests and independent review. V1 differs from the SA recommendation to measure first (route (a)); I prefer V1 because, in the design as reviewed, safety does not depend on the value, only usability and client timing do.

## 6. Proposed corrections to CR53-SE-REQ-01 (text only; draft not edited)

Proposed as v0.2. IDs stay provisional; none is renumbered or reused.

### 6.1 Definitions

Replace the `R_auto` and `C_inflight` bullet with:

> **`R_auto` [count]:** automatic retries of an analysis grant per user command. Proposed value 0, subject to the G2 exception to architecture §5.5 (TBR). A separately issued user command is a new attempt and is not counted. `C_inflight` and `H_retry` are withdrawn: one attempt per command makes the per-command horizon equal to `D_grant`, and no source requires a limit on waiting attempts.

Add to the `D_grant` bullet:

> Proposed value: TBR (Brian, at G2; see CR53-SE-POS-01 §5.2). Choosing `D_grant` does not depend on transport measurement; CR53-R10 does.

### 6.2 Requirement records

| ID | Replacement statement | Verification change |
|---|---|---|
| CR53-R02 | When `D_grant` expires before the App has a grant result, the App shall report the Store commit state of that attempt as unconfirmed. | Covers expiry at every stage, including during enqueue |
| CR53-R04 | When the App processes a repeated grant request for an eligible game, the App shall preserve the monotonic latch semantics of D-138. | "Retry" means a user-issued repeat |
| CR53-R05 | For one user command that needs an analysis grant, the App shall make exactly one grant attempt. | One attempt for every error and timeout; slow `Busy` case with the deadline above and below the lock wait (A6) |
| CR53-R06 | The session actor shall have at most one analysis-grant Store write awaiting completion. | A7: never two active; record queued and waiting attempts as evidence, with no pass limit |
| CR53-R07 | When the session actor receives a grant request after terminal processing of that game has begun, the App shall return a non-success result for that request. | Zero search and zero latch write for that request; a true latch stays true; journal and row recorded (A8) |
| CR53-R08 | When an analysis grant ends unconfirmed, each supported front-end shall show a message that states that analysis did not start and gives the user's next step where one exists (NFR-9). | Reviewed message per front-end. The draft's "actionable next step" went beyond NFR-9; no step is verified for a persistent stall |
| CR53-R11 (new, split from R08) | The unconfirmed-grant message shall state that the game may be marked as having used analysis. | Inspection of the wire template and each front-end; no claim of rollback |
| CR53-R12 (new) | The unconfirmed-grant message shall state that other actions in the game may be delayed until saving finishes. | Inspection; A9 shows a blocked move. Remove only if the actor stall is removed |
| CR53-R10 | For each supported front-end with a command deadline, the time from command dispatch to display of the latest grant result shall fit within that deadline with a stated margin. | Include work before the grant (`P`), `D_grant`, transport and margin; add search and engine start if the reply waits for them (decision 2a) |

**Note to add under R07:** "A new analysis command issued after the game has finished is judged by the post-game rules (ANA-2 to ANA-4), needs no grant and may succeed. R07 does not apply to it."

CR53-R01, R03 and R09 are unchanged. R01 and R09 become testable once `D_grant` has a value.

### 6.3 Verification matrix and open items

| Item | Replacement |
|---|---|
| V53-04 | Replace "terminal then retry" with "terminal, then a grant request". Add a control: a new `WhatIf` on the finished game follows post-game rules and writes no latch |
| V53-05 | "Inject each error and a timeout, and check dispatcher and transport replay once they exist. Exactly one grant attempt per command; at most one grant write active per actor; no search before acknowledgment. CR53-R05, R06" |
| V53-07 | Add CR53-R11 and R12 to the trace |
| Design case S12 | No CR-53 requirement traces to process exit during the write; no case added. Existing Store coverage was not checked `[UNV]` |
| TBR-53-02 | Proposed resolution: `R_auto` = 0 and R06 as above; remains open until G2 |
| TBR-53-01 | Split: `D_grant` (G2) and per-front-end `D_client,f`, `M_f`, transport (before each front-end is accepted) |

## 7. Self-check and open items

| Check | Result |
|---|---|
| Controlled text, code, tracker, gates, risks | None changed |
| Verification status | All CR53 cases Not Run |
| Requirement quality | R08 split into R08, R11, R12. R10 still depends on per-front-end values (TBD) |
| Traceability | R11 and R12 trace to NFR-9, B12 §2.1 and the design §4; they need cases registered with permanent IDs (TBR-53-05) |
| Not analyzed | Full availability trace (OI-3); whether `StoreBusy` from a grant proves nothing was written (CR53R-11, SA); I/O error at commit; engine handle timing before the grant; interaction with the CR-54 draft |

| Open item | Owner | By |
|---|---|---|
| OI-3 availability trace. At least PLY-7 / TBD-30 (2 s stop of a voided game) must be considered | SE and SA | Before ESC-5 is put to Brian; the G2 package states it is incomplete |
| OI-1 acceptance text on `chess-a0r.3.13` | PM | Before G2 package |
| CR53R-10 to 12 corrections; confirm W1 against architecture §5.1 | SA | Before G2 package |

## 8. Decisions for Brian

| # | Question in plain words | Options | Recommendation |
|---|---|---|---|
| ESC-1 | What error does the app report when it cannot tell whether the analysis mark was saved? | **B:** a new error code, `AnalysisGrantUnconfirmed`. More catalogue entries, hard to mistake. **A:** reuse `StoreUnavailable` with an extra cause field. Fewer entries, but front-ends may treat it as a disk fault | **B** |
| ESC-3 | If the store is busy, should the app silently try once more? | **1:** no; tell the user at once and let them retry. Needs a recorded exception to architecture §5.5 and accepts the B12 reading in section 2. **2:** keep the silent retry; then the screen timeout or the database lock wait must also change, a larger redesign | **1** |
| 2a | Should the reply to an analysis request wait for the engine's answer? | **W1:** no, send results afterwards. **W2:** yes; leaves much less time for saving | **W1** |
| 2b | How long may the app wait for the save to be confirmed? | **V1:** 7 seconds for now, labelled an estimate, checked later (needs W1). **V2:** decide after measuring; also authorize building it first, and the finding stays open longer | **V1** |

ESC-4 and OI-2 are settled above by SE. The actor stall (ESC-5) is **not yet a decision**: while a save is stuck, moves and other actions in that game can also be stuck. Approving the items above accepts none of that.

## Change log

| Version | Date | Change |
|---|---|---|
| 1.0 | 2026-12-02 | SE rulings for review conditions C1 and the recast of ESC-2 (C2 input); proposed corrections to CR53-SE-REQ-01 |
