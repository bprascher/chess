# CR-53 timeout architecture: analysis-mark save with bounded retry, reply after the engine

**Artifact:** CR53-SA-ARCH-01 **v0.3** (history in section 12; v0.2 verbatim in Appendix A) · **Date:** 2026-12-02 · **Owner:** system-architect · **Stance:** Architect · **Bead:** `chess-a0r.3.108.5` (B17) · **Finding addressed:** `chess-19w.7` (stays open)
**Status:** Draft redesign. Not reviewed. The CR-53 contract (items 12 to 15, retry design) passed G2 per `chess-a0r.3.126` (relayed); this design text has no approval of its own. Build on a branch and measure; no merge, no risk accepted, no closure of `chess-19w.7`.
**Skills:** none reloaded for v0.3 (usage limit); `Not skill-guided`. No Mermaid.
**Evidence:** source read at `b01458c` plus working tree. sha256 prefixes: `session.rs` `d608727a`, `gateway.rs` `2e15829d`, `repo/apply.rs` `52d8ce30`, `repo/game.rs` `43b6af27`, `store.rs` `90507cc3`, `thread.rs` `726d77ac`. `chess-store` was being edited in parallel (other files at the time of reading). Tags: `[OBS]` read, `[INF]` inferred, `[UNV]` unverified. Nothing built, run or measured.

## 1. Result of the two confirmations

| # | Question | Answer | Condition |
|---|---|---|---|
| 1 | Can this one save use a shorter database wait? | **Yes** `[INF]` | Needs a small `chess-store` change (`chess-a0r.3.108.12` is **needed**) |
| 2 | Are moves not held up between retries? | **Yes, if the retry loop is outside the session actor** `[INF]`. Today's actor handles the grant inline, so a loop placed there would fail | A move that arrives **during** an attempt still waits for that attempt |

Neither failed, so the redesign proceeds. A separate problem with the 25 s screen limit for **live** analysis goes back to Brian (section 6.2).

### 1.1 Evidence for confirmation 1

- Every write connection gets `busy_timeout` 5 s `[OBS open.rs:32, 54]`. `Store::set_analysis_used` offers no other value `[OBS store.rs:339-342]`, so `chess-app` alone cannot shorten it.
- `chess-store` already shortens it for one call: `repo::apply::with_busy` (crate-private) sets a value, runs, and restores the old one, also after an error `[OBS repo/apply.rs:63-76]`. The startup scan uses it `[OBS store/d4.rs:38-61]`; the apply path uses 100 ms.
- The save runs on the single writer thread as one job `[OBS thread.rs]`, so a temporary value affects no other write. It takes its lock with `BEGIN IMMEDIATE` `[OBS repo/game.rs:191-206]`. An existing test holds that lock from a second connection and expects the shortened apply to give up quickly `[OBS repo/apply.rs:815-850; not run by me]`.

**What the shorter wait does not bound:** time queued behind other writer-thread jobs; the preceding `get_game` read (read pool, 5 s busy timeout, unbounded wait for a free connection `[OBS open.rs:83, readpool.rs]`); disk I/O including full sync and the automatic checkpoint inside commit; scheduling.

### 1.2 Evidence for confirmation 2

- One actor task per game takes messages one at a time from a FIFO mailbox and awaits the grant inline `[OBS session.rs:436-466]`.
- If each message is **one attempt** and the caller sleeps the gap, the actor is idle in the gap. A move queued during attempt `n` is ahead of attempt `n+1` in the mailbox `[INF]`.
- A non-ending move does not wait for the database lock of this save: it appends to the journal and calls `apply_records`, which waits at most 100 ms and queues the batch when the database is busy `[OBS session.rs:635-708; thread.rs apply; repo/apply.rs:51]`.
- **Not covered:** a move that ends the game, resign and abort have their own reads and 5 s Store waits and can fail `Busy` under the same lock. That is existing behaviour. A writer thread occupied by another long job holds the attempt, and the actor, past 1.5 s; also existing.

## 2. Contract

| Value | Setting (all `ESTIMATE`, untested) | Source |
|---|---|---|
| `D_grant`, whole grant operation | 10 s, monotonic, from before the first step | Approved starting value |
| `R_auto` | 5 retries after the first try (6 attempts at most) | Approved |
| `A_wait`, database lock wait per attempt | 1.5 s, shortened to what remains | Approved "about 1.5 s" |
| `G_retry` | 0.2 s after a busy result | Approved |
| `R_reply`, held back to return the last result | 0.2 s | **New design value** |
| `A_min`, shortest wait worth starting | 0.1 s | **New design value** |
| Screen limit, live analysis and what-if only | about 25 s | Approved; see section 6.2 |

**The last attempt must be shorter.** 6 x 1.5 s + 5 x 0.2 s is exactly 10.0 s, leaving nothing for the mailbox, the read or scheduling. With a full sixth attempt, a continuously locked database would end as "unconfirmed" instead of "database busy". Each attempt therefore waits `min(A_wait, remaining - R_reply)`. Under continuous contention attempt 6 starts near 8.5 s, waits about 1.3 s and ends near 9.8 s `[INF]`. If overheads leave less than `A_min`, fewer than 5 retries run.

Retry applies to the analysis-mark save only. No other `StoreBusy` rule changes.

## 3. Mechanism

Design sketch, not compiled `[UNV]`.

```rust
// chess-store: new public method; set_analysis_used stays unchanged.
pub async fn set_analysis_used_within(&self, id: GameId, lock_wait: Duration)
    -> Result<(), StoreError> {
    self.write(move |conn| apply::with_busy(conn, lock_wait,
        |conn| game::set_analysis_used(conn, id))).await
}

// chess-app, SessionHandle::mark_analysis_used (caller side, outside the actor)
deadline = now + D_grant
loop (attempt 1..=1 + R_auto):
    permit = grant_gate.lock_owned()            // one per game; bounded by deadline
    send MarkAnalysisUsed{action, deadline, permit, reply}   // 2 s mailbox limit and deadline
    result = timeout_at(deadline, reply)
    if result is not StoreBusy: return it
    if no further attempt can start (count, or remaining - G_retry < A_min + R_reply):
        return StoreBusy
    sleep(G_retry)                              // permit released; actor free

// actor, one message = one attempt
Policy check; get_game (already marked => Ok(false))
if reply.is_closed(): write nothing
wait = min(A_wait, deadline - now - R_reply)
if wait < A_min: reply StoreBusy, write nothing
result = store.set_analysis_used_within(id, wait).await   // always awaited to the end
reply result; drop permit
```

| Point | Rule | Reason |
|---|---|---|
| One outstanding grant message per game | The permit travels in the message and is dropped by the actor when the attempt ends, even if the caller has gone | Without it, concurrent analysis requests stack attempts and a move could wait several of them. With it, a move waits at most one |
| Policy rechecked every attempt | The game may change in a gap; `Denied` ends the loop | Moves flow between attempts |
| A started write is never cancelled | The actor keeps awaiting it. No timeout around the Store call inside the actor | A terminal command could otherwise write `GameEnd(false)` ahead of a pending write |
| Wait computed in the actor | Mailbox delay is subtracted. Writer-queue delay is not; the caller deadline covers it | Keeps the Store interface to one duration |
| `get_game` busy | Counts as a busy attempt: nothing written | Same user meaning |

## 4. Outcomes

| Situation | Result to caller | Latch | Retry |
|---|---|---|---|
| Save committed, or already marked | Success; then `Allowed` audit and search | true | |
| Attempt returns `StoreBusy` | Next attempt | not written by that attempt | automatic |
| All attempts busy, or no room for another | Existing `StoreBusy`, shown as "database busy"; manual retry | not written by this request | user |
| Deadline passes with an attempt delivered and unanswered | `AnalysisGrantUnconfirmed` (private `GatewayError::GrantUnconfirmed`) | unknown | user |
| Deadline passes with nothing outstanding, after at least one busy result | `StoreBusy` | not written by this request | user |
| Deadline passes before anything was delivered or answered | `AnalysisGrantUnconfirmed` | not written by this request; not claimed | user |
| `MailboxFull` (never delivered) | `MailboxFull`; not a database busy signal | not written by this attempt | none |
| `Denied` | `Denied` | not written | none |
| Other `Store(_)`, `Closed` | Returned as is; "not acknowledged" | commit state not claimed | none |

No non-success starts a search or records `Allowed` `[OBS gateway.rs:327-340 returns before `Allowed`]`.

**Is `StoreBusy` from the save a definite non-commit?** Yes `[INF]` (CR53R-11). It comes from taking the lock, a statement or the commit; a failed commit leaves the transaction to roll back when dropped. `StoreBusy` also covers out-of-memory, interrupt, lock-protocol and schema-change codes `[OBS error.rs:220-229]`; the same reasoning applies. The checkpoint after commit cannot turn a committed write into an error, because the default hook returns success `[OBS bundled sqlite3.c, sqlite3WalDefaultHook]`. A test with an injected commit-time failure has not been run.

## 5. Wire and user outcome

`AnalysisGrantUnconfirmed` is the approved new code. Proposed body: `{"code":"AnalysisGrantUnconfirmed","message":"<below>","details":{}}`.

| Case | Message (proposed) |
|---|---|
| Unconfirmed | "Analysis did not start: saving the analysis-used mark was not confirmed. This game may still be marked as having used analysis. Moves and other actions in this game may be delayed until saving finishes. Wait before trying again." |
| Busy | "Analysis did not start: the database is busy. Try again." |

While the request runs, the screen shows that it is still working, and input feedback stays within NFR-8. No next step is verified for a Store call that never returns.

## 6. Reply waits for the engine

The gateway already awaits `engine.search` after the grant and returns its result `[OBS gateway.rs:341-375]`. The App adds **no** timeout around the engine; the engine's own limits apply. The screen limit is a front-end rule for `LiveAnalysis` and `WhatIf` only; other commands keep 10 s. No protocol or front-end exists yet.

### 6.1 Engine time after the save (CR53R-10: bounded parts only, not a worst case)

| Part | What-if | Live |
|---|---|---|
| Engine start (handshake), if not running | 5 s | 5 s |
| Search budget | 2 s | up to 10 s cap |
| Kill if no answer by budget + 2 s | 2 s | 2 s |
| **Sum** | **9 s** | **17 s** |
| With the 10 s save | 19 s | 27 s |
| Left inside 25 s | about 6 s | **none: 2 s over** |
| Not included | wait for the shared analysis lane, drain or restart after preemption, front-end work before the save, transport, display | same |

Sources: DD-APP-10 timeout table and DD-APP-11/12 `[OBS SDD-chess-app.md]`; `config.rs:39-41` `[OBS]`.

### 6.2 Return to Brian: the 25 s limit and live analysis

The approved sum used "up to about 9 s" for the engine. That fits what-if. Live analysis streams progress and may run to a 10 s cap, so "reply waits for the engine" needs a meaning for it.

| Option | Meaning for live analysis | Consequence |
|---|---|---|
| **A (recommended)** | The 25 s limit runs until the **first** engine result (or failure). Later results arrive as progress events and the screen limit no longer applies | Keeps 25 s. First result expected about 1 s after the search starts (ANA-1, `EST`). A silent engine is declared failed only at 17 s, so after a save slower than about 8 s the screen can give up first. The protocol must say what the reply carries |
| B | Reply waits for the final live result; limit about 30 s for live | Simplest meaning; changes an approved number; same exclusions |
| C | Reply waits for the final result; limit stays 25 s | Not recommended: a slow save plus a long live search shows "core not responding" on a working request, with the game marked |

Confidence in A: **Low to Medium**; no front-end, protocol or measurement. Until decided, the live path of the screen limit is open. The save and retry mechanism does not depend on it.

## 7. Change impact and gate

| Item | Content |
|---|---|
| `chess-store` change needed | **Yes:** one public method and its tests; no schema, journal or stored-format change. `.108.12` |
| `chess-app` change | Retry loop, permit, message fields, private `GrantUnconfirmed`, error mapping, tests |
| Gate | New cross-crate method and the contract: **G2, Brian**. `chess-a0r.3.126` passed the contract with the condition that this confirmation be made; PM to confirm that the pass covers the new Store method, otherwise list it for him. G3 not indicated `[INF]` |
| Controlled text, not edited here | architecture §4.8 (GUI timeout exception, grant values) and §5.5 (new code; five retries for this save, replacing "retry once"); App SDD §4.12, §6, DD-APP-11 step 4, DD-APP-12, and **SEQ-APP-04** (CR53R-12: it records `Allowed` before an asynchronous `set analysis_used`; it must show a completed save, its failure branches, then `Allowed` and search); Store SDD 3.7.2 and 3.12 (new method); UI SDD error handling and screen limit; CLI SDD exit-class table (propose class 3); SE requirements and RVTM |

Rollback: before merge, drop the branch. Nothing stored depends on it.

## 8. Verification and measurement (all Not Run)

| Case | Setup | Pass |
|---|---|---|
| A1 | Mailbox owner never replies; short injected values | `GrantUnconfirmed` at deadline; no search, no `Allowed` |
| A2 | Full mailbox | `MailboxFull`; nothing delivered; no retry |
| A3 | Reply before, at and after the deadline (paused time) | Ready reply wins at the instant; no later success `[UNV: tokio test-util not in any manifest]` |
| A4 | Caller leaves before the write | No Store write |
| A5 | Hold the write past the deadline, release to commit and to fail, `Resign` queued | Journal and row agree: true/true, false/false |
| A6 | Second connection holds the write lock throughout | 6 attempts or fewer, each lock wait at most `A_wait`, ends `StoreBusy` before `D_grant`; latch false; connection back at 5 s |
| A6b | Lock released during the sequence | Success on a later attempt; one search |
| A7 | Concurrent requests for one game, write held | Never two grant messages outstanding |
| A8 | Terminal command during a gap | Next attempt is non-success; no write, no search |
| A9 | Lock held; send non-ending moves during attempts and gaps | In a gap: no wait attributable to the grant. During an attempt: wait at most that attempt. Record times |
| A9b | Hold the Store indefinitely | Caller gets unconfirmed; move shown still blocked |
| A10 | `chess-store`: new method against a held lock, then success, then panic or error | Gives up near `lock_wait`; busy timeout restored |
| A11 | Cold engine, what-if and live; protocol and front-ends present | Section 6 sums; screen limit not reached on a working request |

Measure on the branch before merge (`.108.10`), baseline M4, release build, monotonic clock, protocol agreed with SE first: idle save (200 samples, warm and first); largest writer-thread job queued ahead (30; the job is still to be identified); lock held throughout (30: share ending `StoreBusy` against unconfirmed, total time, attempts run); move latency during contention. Transport and display time cannot be measured until a front-end exists. Observed maxima are not a worst-case proof.

## 9. Residuals and open items

| ID | Item | Owner |
|---|---|---|
| OI-1 (wider) | Moves now flow during a grant of up to 10 s, and no search is registered until after it. A stop, newer request, move or takeback in that window can be followed by a search on the old position. Needed on `chess-a0r.3.13`: "a live or what-if request stopped or made stale during the grant starts no search" | PM to record; App owner |
| OI-3 | A move waits up to one attempt (about 1.5 s of lock wait, inside the PLY-7 / TBD-30 2 s figure but with little margin once queue and I/O are added). An indefinitely stalled Store call still blocks the game; no stall is accepted here | SE, SA; any acceptance is Brian's |
| OI-5 | Live screen limit, section 6.2 | **Brian** |
| OI-6 | SE draft: `E_max` "up to about 9 s" holds for what-if bounded parts only; align with section 6.1. Two new design values (`R_reply`, `A_min`) need entry | SE |

## 10. Disposition of review items

| Finding | State in v0.3 |
|---|---|
| CR53R-01 | Reopened by the approved retry; answered by the 1.5 s wait and shortened last attempt (sections 2, 3; A6) |
| CR53R-02 | Held: waiting actions stated (sections 1.2, 5, OI-3) |
| CR53R-03, 09 | Starting values approved; confirmed or not by measurement before merge. Open |
| CR53R-04 | Held (section 4) |
| CR53R-05 | One outstanding grant message per game (section 3; A7) |
| CR53R-06 | New code approved; body and message proposed (section 5) |
| CR53R-07 | OI-1; open |
| CR53R-08 | Cases revised (section 8) |
| CR53R-10 | **Applied:** sums relabelled as bounded parts, kill grace included, exclusions listed; live shortfall found (section 6) |
| CR53R-11 | **Applied:** `StoreBusy` from the save is a definite non-commit `[INF]` (section 4) |
| CR53R-12 | **Applied** to the controlled-text list (section 7) |

v0.2 escalations: ESC-1 settled (new code); ESC-2 superseded (starting values, measure); ESC-3 superseded (retry approved); ESC-4 proposed as one outstanding message per game, SE to confirm; ESC-5 narrowed to OI-3.

## 11. Not analyzed and next step

Not analyzed or not run: builds, tests, timing, fault injection; commit-time I/O errors; lane queue time; machine sleep; Store thread restart; any front-end; interaction with CR-54 drafts. Confidence: **Medium** for the mechanism, **Low** for timing.

Next: independent re-check (`.108.6`); Brian rules on section 6.2; PM records OI-1 and the gate question in section 7.

## 12. Change history

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-12-02 | First proposal (Appendix A, section 12). Reviewed: REWORK |
| 0.2 | 2026-12-02 | Correction round: no retry, new code recommended (Appendix A) |
| 0.3 | 2026-12-02 | Redesign for the approved contract: both confirmations recorded; per-attempt actor messages with a per-game permit; new Store method; shortened last attempt; outcome table; engine-wait reply and live shortfall; CR53R-10 to 12 applied. Case numbers replace v0.2's |

---

# Appendix A: v0.2 verbatim (superseded; do not implement from this)

## CR-53 timeout architecture: bounded analysis grant with unknown outcome

**Artifact:** CR53-SA-ARCH-01 **v0.2** (history in section 12) · **Date:** 2026-12-02 · **Owner:** system-architect · **Stance:** Architect · **Bead:** `chess-a0r.3.108.2` (B15) · **Finding addressed:** `chess-19w.7` (stays open)
**Status:** Corrected proposal after the REWORK verdict of `.pm/CR-53-independent-review.md` (CR53-SA-REV-01). Not re-reviewed, not approved. No gate passed, no risk accepted, no code or controlled edit.
**Skills:** architecture-governance, interface-contracts. architecture-styles-patterns not loaded. No Mermaid.
**Evidence:** source read at commit `b01458c`; `session.rs` sha256 `d608727a…`, `gateway.rs` sha256 `2e15829d…`. Tags: `[OBS]` read, `[INF]` inferred, `[UNV]` unverified. Nothing was built, run or measured.

### 1. Recommendation

1. One deadline, `D_grant`, around the grant's send and reply in `SessionHandle::mark_analysis_used`.
2. **No automatic retry** of the grant, including after `StoreBusy`. This departs from architecture §5.5 and needs G2 (ESC-3).
3. On expiry return a new crate-private `GatewayError::GrantUnconfirmed`. No search, no `Allowed` audit.
4. The actor checks once, immediately before `set_analysis_used`, whether the caller has gone, and then skips the write. A started write is left to finish.
5. On the wire use a **new code, `AnalysisGrantUnconfirmed`** (G2, ESC-1).
6. Say plainly that further actions on that game may wait until a pending write ends. The deadline bounds the analysis caller only.
7. `D_grant` has **no value**. Eight seconds stays unapproved. Until a value is approved, `chess-19w.7` cannot close.

Confidence: **Medium** for the mechanism (it follows from the source), **Low** for timing (no measurement, no value).

### 2. What the source shows

| Fact | Evidence |
|---|---|
| Only the send is bounded (2 s, `MailboxFull`). The reply wait is unbounded | `[OBS]` `session.rs:24-25, 160-178` |
| The actor awaits `get_game`, then `set_analysis_used`, inside its message loop | `[OBS]` `session.rs:441-466` |
| The write queue is an unbounded FIFO to one shared writer thread; a queued job runs even if the waiter is gone. A lost job reply returns `StoreError::Internal` | `[OBS]` `chess-store/src/thread.rs:133, 166-182` |
| Reads use a separate path (`spawn_blocking`, reader pool) | `[OBS]` `chess-store/src/store.rs:213-222` |
| `busy_timeout` is 5 s per lock wait. Queue wait and disk I/O have no bound | `[OBS]` `open.rs:32`; `[INF]` |
| Live and replayed `GameEnd` read the latch from the Store immediately before assembly | `[OBS]` `session.rs:655, 766` |
| `GatewayError` is `pub(crate)`. No `ProtocolError`, dispatcher or front-end code exists | `[OBS]` `gateway.rs:50-51`; `lib.rs`; CLI and server are scaffolds; `ui/` holds only package and compiler configuration |

No finite `D_grant` can be derived as a worst case. It is a **cut-off**, not a latency prediction. Safety does not depend on its value: expiry claims neither commit nor rollback, and the latch is idempotent and one-way (D-138). Usability and the client timeouts do depend on it (section 5).

### 3. Interface (IF-CR47-01, amended proposal)

Design sketch, not compiled `[UNV]`.

```rust
// SessionHandle (a field, so tests can shorten it). D_grant: value not set, section 5.
pub(crate) async fn mark_analysis_used(&self, action: Action) -> Result<bool, GatewayError> {
    tokio::time::timeout(self.grant_deadline, self.grant_once(action)) // today's send + receive
        .await
        .unwrap_or(Err(GatewayError::GrantUnconfirmed))
}

// actor, Message::MarkAnalysisUsed: after the Policy check and get_game,
// immediately before set_analysis_used:
//     if reply.is_closed() { /* write nothing */ }
```

| Aspect | Contract |
|---|---|
| Success `Ok(_)` | Latch committed. Only now may the gateway audit `Allowed` and search |
| Every other result | **Not acknowledged.** No search, no `Allowed` |
| Shown not committed by this attempt | Only `Denied` from the actor's check, and `MailboxFull` (never delivered) |
| Commit state not claimed | `GrantUnconfirmed`; `Store(_)` (including `Internal` for a lost writer reply; behaviour of an I/O error at commit `[UNV]`); `Closed` (an actor task that panics or is dropped during the write leaves the queued job running `[INF]`) |
| `GrantUnconfirmed` | `D_grant` elapsed, at any stage. "Not confirmed" is true even if the send never completed |
| Retry | Automatic: **zero** (`R_auto` = 0). The future dispatcher must not retry `Analyze` either. User: a new command with a new deadline, no lifetime limit. `H_retry` = `D_grant` |
| Concurrency | At most one grant write is active per actor. **Outstanding attempts are not bounded**: the mailbox holds 64 (`ESTIMATE`), the number of senders waiting up to 2 s has no bound, and abandoned grants hold slots until dequeued, so repeated attempts during a stall can give `MailboxFull` to moves `[INF]` (ESC-4) |
| Cancellation | Dropping the caller never cancels a started write. The one check narrows the late-commit window; it does not close it |
| Arbitration | `tokio::time::timeout` polls the reply before the timer, so a reply ready at that poll wins `[OBS tokio 1.54.1 time/timeout.rs]`. After expiry the receiver is dropped, so a later reply cannot become success. A send cut off by the timer is not delivered `[OBS tokio 1.54.1 mpsc send]` |
| Clock | tokio monotonic time from before the send. Behaviour across machine sleep `[UNV]` |
| Storage | No journal, schema or Store API change |

The gateway's non-`Denied` arm already audits `analysis_latch_unavailable` and returns the error `[OBS gateway.rs:327-340]`.

#### 3.1 Why there is no retry

With 5 s per lock wait, a first `Busy` arrives at about 5 s and a second at about 10 s `[INF]`. No `D_grant` under the 10 s GUI timeout can deliver the second result. Under persistent contention the retry would therefore turn a definite "busy, not written" into "unconfirmed", queue a second write that may commit late and mark a game that showed no analysis, and hold the actor and writer thread about twice as long. Without it, a single `Busy` can reach the caller when queue wait, read and lock wait together stay under `D_grant`. A retry conditional on remaining time would run only when the first `Busy` came back quickly; it adds a branch and a timing test for little value. Rejected.

**Also rejected: a timeout inside the actor around the Store call.** A terminal command could then read `false` while the grant is still queued on the writer, append `GameEnd(false)`, and the row would later become `true` `[INF]`. The actor must keep awaiting a started write.

### 4. Public encoding and user outcome

#### 4.1 Encoding

| Option | Wire literal (body of the `error` frame, §5.6 envelope) | Assessment |
|---|---|---|
| **B (recommended)** | `{"code":"AnalysisGrantUnconfirmed","message":"<template below>","details":{}}` | Own code, own client behaviour, cannot be handled as a disk fault. Cost: one §5.5 row, one `ErrorCode` variant, one UI message entry, one CLI exit-class row (UT-CLI-08 requires a row per code) |
| A | `{"code":"StoreUnavailable","message":"<template below>","details":{"cause":"unconfirmed"}}` | Reuses a code, but "unconfirmed" is an outcome, not a cause; no `cause` spelling is fixed anywhere I searched; the §5.5 row ("all-or-nothing", "a live game keeps playing from the journal") is false here and would need an exception inside the row; every client must branch on `cause`, and one that does not shows disk-fault behaviour |
| `Internal{id}` | | Means "bug"; names no failed action or next step |
| `StoreBusy`, `MailboxFull` | | Would misstate the outcome |

v0.1 recommended A. With the A row's client rule shown to be wrong (CR53R-02), A no longer saves much and carries the larger risk of client mistakes; no client exists yet, so B costs little. The warning against `StoreUnavailable{cause}` came from the options paper; the independent SA review of CR-47 warned against `StoreBusy` and `MailboxFull`. B12 §2.3 allows an existing code only if it is accurate, and otherwise requires a separate public-error change; B takes that route.

Message template: "Analysis did not start: saving the analysis-used mark was not confirmed. This game may still be marked as having used analysis. Moves and other actions in this game may be delayed until saving finishes. Wait before trying again."

#### 4.2 Client behaviour

| Topic | Rule |
|---|---|
| Show | The message above. Do not say that nothing was saved, or that play continues normally |
| Retry | User-initiated only. A retry during a stall queues behind the pending write |
| **Waiting actions** | While the write is pending the actor handles nothing else for that game: moves, resign, abort, snapshot and shutdown wait. These calls have no reply deadline in the current source `[OBS session.rs]`. A GUI is expected to reach its 10 s "core not responding" path `[INF]` |
| Next step if it persists | **None verified.** "Quit and reopen" is withdrawn: shutdown uses the same mailbox. What ends a persistent stall is unknown `[UNV]` (OI-3). NFR-9 asks for a next step "where one exists" |
| Older client | Cannot receive the new code: front-end and core are one build, and a different `protocol_version` is refused at `hello` (D-16, §5.6) `[OBS]` |
| CLI | Interactive analysis only; I found no headless analyze command `[INF]`. Exit class for the new row: propose 3, beside the store errors; owner to confirm |
| Retry after the game ended | `LiveAnalysis` gets `Denied`. A new `WhatIf` on the finished game is post-game analysis, needs no grant and may succeed (CR-47 condition §2.4; `gateway.rs:329`). See OI-2 |

Other existing codes returned by a failed grant (`StoreBusy`, `StoreUnavailable`, `Internal`, `NotFound`) must not be worded for this command as "nothing was changed" where section 3 claims no commit state.

### 5. Timing basis

| Value | Basis | Status |
|---|---|---|
| 2 s mailbox send | `MAILBOX_SEND_TIMEOUT` | `ESTIMATE`, built |
| 5 s SQLite busy, per lock wait | `BUSY_TIMEOUT` | `ESTIMATE`, built |
| 10 s GUI command timeout | architecture §4.8 | `ESTIMATE`, GUI only; none found for the CLI |
| 2 s what-if search; engine handshake up to 5 s | App SDD DD-APP-12, §4.12 | `EST` |
| 1 s first live result | ANA-1, TBD-19 | `EST`; bounds the successful live path, not a failure cut-off |
| `D_grant` | none | **TBD** |

Symbols: `P` work before the grant, `T` transport, `M` display margin, `S` any search or engine start that the same reply waits for. All `P`, `T`, `M` values are unmeasured.

| Path | Inequality for a GUI client |
|---|---|
| Failure (no search starts) | `P + D_grant + T + M < 10 s` |
| Success, reply sent without waiting for a search | Same as failure |
| Success, `Analyze` reply carries the what-if result, warm engine | `P + D_grant + 2 s + T + M < 10 s`, so `D_grant` is under 8 s less overheads |
| Same, engine not yet started (worst case) | `P + D_grant + 5 s + 2 s + T + M < 10 s`, so `D_grant` is under 3 s less overheads |

Whether the `Analyze` reply carries the result is `[UNV]` (no protocol code; I found no text that settles it). If a granted request outlives the client timeout, the game is marked and the user sees "core not responding".

A lower limit above 5 s is a **preference**: it gives one lock wait a chance to end as `StoreBusy`. It does not guarantee it, and it is incompatible with the cold-engine row. No row selects a number.

#### 5.1 Getting a value (ESC-2)

No value is proposed. Two routes:

| Route | Content |
|---|---|
| **(a) Measure first (recommended)** | The protocol below, agreed by SE before any run. It is a proposal to narrow the SE plan, not a replacement until SE agrees |
| (b) Provisional literal | Brian sets an `ESTIMATE` at G2, with a revisit trigger: replaced after the first run of the protocol, and reopened on any `GrantUnconfirmed` or grant `StoreBusy` seen in test or use. R01 and R09 can then be verified against it; its adequacy cannot |

Proposed protocol for (a). The counts and rules are protocol choices for SE to accept or change, not measured facts.

- **Before running:** list every job that runs on the shared writer thread (import apply, player reset, backlog passes and any other found) and choose the largest that can overlap a live game in one process. It is not yet identified.
- **Measured:** time from before the send to the caller's result, on the baseline M4, release build, monotonic clock. Record clock resolution and the observed scheduling jitter of an idle timer first; that jitter is the stated clock tolerance.
- **Conditions and counts:** (1) idle Store, warm and first-after-start, 200 samples; (2) the chosen large job queued ahead, 30 samples; (3) a second connection holding the write lock beyond 5 s, 30 samples.
- **Decision rule:** a candidate `D_grant` must satisfy the applicable inequality with measured `T` and a stated `M`, and every sample of conditions 1 and 2 must finish below it by more than the tolerance. For condition 3 report how many samples ended `StoreBusy` and how many unconfirmed. If no candidate satisfies the rule, report that and choose no value.
- Observed maxima are not a worst-case proof.

The mechanism can be written and tested with an injected duration beforehand. It should not merge without an approved literal.

### 6. Actor and terminal schedules

Design analysis `[INF]`, not executed. "Latch" is the Store row.

| # | Schedule | Caller | Latch and `GameEnd` |
|---|---|---|---|
| S1 | Reply before deadline | Success, then search | true; later `GameEnd(true)` |
| S2 | Mailbox full for 2 s | `MailboxFull` | not written by this attempt |
| S3 | Accepted, expiry before or during dequeue or read | Unconfirmed | the check before the write sees the closed reply; nothing written |
| S5 | Terminal command handled first | `Denied` or `Closed` | grant writes nothing |
| S6 | Actor gone with no reply (terminal, shutdown, journal failure with the grant still queued; or panic or drop during the write) | `Closed`, not acknowledged | unwritten in the queued case; **unknown** in the panic or drop case |
| S7 | Expiry during the write, commit succeeds, terminal queued | Unconfirmed | actor finishes the write before the terminal message; `GameEnd(true)`, row true |
| S8 | Expiry during the write, write fails, terminal queued | Unconfirmed | false and `GameEnd(false)` |
| S9 | Retry after S7, game live | New attempt; reads true; success | stays true |
| S10 | Retry after the game ended | See section 4.2 and OI-2 | never cleared |
| S11 | Store call stalled indefinitely | Unconfirmed at `D_grant`; later attempts unconfirmed or `MailboxFull`. **All other actions on the game stay blocked** | no `GameEnd` can be appended ahead of the pending write |
| S12 | Process exits during the write | No reply | relies on SQLite transaction atomicity, not checked here `[UNV]` |

(S4 of v0.1 is merged into S3; numbers are not reused.)

**Actor stall.** The wait itself exists today for every grant, and removing the retry means this design adds no further write. It does not remove the stall. One requirement is already exposed: PLY-7 has a front-end stop a reset-voided game within 2 s (EST, TBD-30), and the designed 2 s lease tick shares the actor's `select!` loop (App SDD DD-APP-10) `[OBS]`. A single 5 s lock wait can exceed that. The tick is not built. See OI-3.

### 7. Gate classification

`GATE-CR53-ARCH` (review effort, local label): blast 1, reversibility 1, novelty 0, regulatory 0, cost 0, data 1, coupling 1 = **4, R1**. No ADR: no one-way door. The encoding and the §5.5 exception need a decision-log entry if approved.

| Change | Class |
|---|---|
| New public code (or `cause`), §5.5 catalogue, §4.8 grant timeout row, client behaviour | **G2, Brian** |
| No grant retry: exception to §5.5 `StoreBusy` "transparent retry once in the core" and to the App SDD §6 row | **G2, Brian** |
| Private deadline, variant, check and tests inside `chess-app` | Part of the same G2; not a standalone G1, because without the retry it departs from §5.5 |
| G3 | Not indicated `[INF]`: no stored format, command or exit-code change; latch meaning unchanged. Confirm if `.3.13` or `.3.17` adds a headless analysis path |

Controlled text affected, to be written only after approval: architecture §4.8 and §5.5; App SDD §4.12, §6 and DD-APP-11 step 4 (which still says a latch failure "does not block the analysis" `[OBS]`); UI SDD error handling; CLI SDD exit-class table; SE requirements and RVTM.

Rollback: before release, revert. Nothing stored depends on it.

### 8. Verification (proposed, Not Run)

| Case | Setup | Pass | SE trace |
|---|---|---|---|
| A1 | Test owns the mailbox receiver; never replies; short injected deadline | `GrantUnconfirmed`; zero searches, progress, `Allowed` | R01, R03; V53-01/02 |
| A2 | Full mailbox, deadline above 2 s | `MailboxFull` at 2 s; nothing delivered | V53-01 |
| A3 | Reply before and after expiry; reply and expiry at the same instant under paused time | Success; unconfirmed with no later success; ready reply wins at the instant | R01, R02; V53-02 |
| A4 | Caller leaves before the check | No `set_analysis_used` call | S3 |
| A5 | Hold the write past expiry; release to commit and to fail; queue `Resign` behind it | S7, S8 values in journal and row | R02, R04; V53-03/04 |
| A6 | Second connection holds the write lock past 5 s: once with deadline well above, once below | Above: one attempt, `StoreBusy`, no second write. Below: unconfirmed; record the final latch | R05; V53-05 |
| A7 | Two attempts while a write is held | Never two writes active; record queued and waiting attempts | R06 (only as read in ESC-4) |
| A8 | Terminal command, then a retried grant | Non-success, no search; journal and row recorded | R07 (pending OI-2); V53-04 |
| A9 | Hold the Store indefinitely; send a move | Analysis caller gets unconfirmed; move shown still blocked; release to clean up | R09; V53-06 |
| A10 | Protocol and front-ends exist | Wire literal, message and client rules; section 5 inequality | R08, R10; V53-07 |

S12 has no case here: it tests Store transaction atomicity across process exit, and I have not checked what the Store tests already cover. SE to allocate or justify. Paused tokio time needs the `test-util` feature, which I found in no manifest `[UNV whether admissible]`; without it the same-instant part of A3 cannot be made deterministic. Whether Store `test-support` hooks can hold a write for A5, A7 and A9 is `[UNV]`.

### 9. Disposition of the independent review (CR53-SA-REV-01)

| Finding | Disposition | Where / what remains |
|---|---|---|
| CR53R-01 Major, retry cannot fit | **Accepted.** Retry dropped; the false §5 claim removed; slow-`Busy` case A6 | §§3, 3.1, 5, 7. SE agreement and G2: ESC-3 |
| CR53R-02 Major, live-play claim false | **Accepted.** Claim withdrawn; waiting actions stated; message and client rule rewritten; "quit and reopen" withdrawn | §§4, 6. OI-3 open |
| CR53R-03 Major, no value, success path | **Accepted; remains open.** Success-path inequalities added; protocol with counts, rule and tolerance proposed; writer job to be identified | §5, ESC-2. Closes only with a value |
| CR53R-04 "Known not granted" overstated | **Accepted** | §3, S6, §4.2 |
| CR53R-05 `C_inflight` not shown | **Accepted.** v0.1 claim retracted | §3, ESC-4, A7 |
| CR53R-06 Encoding incomplete; attribution | **Accepted.** Wire literals shown; recommendation changed to B; attribution corrected | §4.1, ESC-1 |
| CR53R-07 OI-1 too narrow, no owner | **Accepted** | OI-1; PM must record the acceptance text |
| CR53R-08 Missing cases | **Accepted.** A3 extended, A7 to A9 added; S12 reason stated | §8 |
| Observation: one `is_closed` check suffices | Adopted | §3 |
| Observation: `Policy::check` analysis arms avoid the c-c `RespondDraw` check | Noted; reviewer's inspection, not rechecked by me | ASM-CR53-1 |

#### Prior findings (proposed; the reviewer decides)

| Prior item | State |
|---|---|
| TREV-01, SE-TIME-02, TBR-53-04 | Encoding, literal, consumers and old client proposed; G2 and SE confirmation pending |
| TREV-02, SE-TIME-01, TBR-53-01 | **Open:** no value |
| TREV-03 | Designed, not executed |
| TREV-04, SE-TIME-04, TBR-53-03 | **Open** (OI-3) |
| TREV-05, SE-TIME-03, TBR-53-02 | `R_auto` = 0 proposed (ESC-3); concurrency meaning open (ESC-4) |
| TBR-53-05 | **Open:** IDs and configuration |

Requirement draft changes for SE to consider: R02 covers every expiry; R05 with `R_auto` = 0; R06 reworded (ESC-4); R07 scoped to grant requests (OI-2); R10 split into failure and success paths, GUI only unless the CLI gains a timeout.

### 10. Escalations (G2 package; none is decided here)

| ID | Question | Options | Recommendation | Needs |
|---|---|---|---|---|
| ESC-1 | Public encoding | B new code; A `StoreUnavailable` + `cause` (with a row exception) | **B** | Brian |
| ESC-2 | `D_grant` value, and whether the `Analyze` reply may wait for a search | Route (a) or (b) of §5.1. Reply: return before search with results as events; or wait, and take the tighter inequality | **(a)**; **do not make the reply wait for the search**, to be confirmed by the protocol owner (`.3.14`) | SE, then Brian |
| ESC-3 | No automatic grant retry, against §5.5 and the App SDD §6 | (1) record the exception, `R_auto` = 0; (2) keep one retry and raise the client timeout or shorten the grant's lock wait (a larger contract or Store change) | **(1)** | SE on B12 §2.3 ("bound retries by existing App request policy"; caller "may retry after transient Busy/Unavailable"), then Brian |
| ESC-4 | Meaning of `C_inflight` | (1) one active write per game, met; residual mailbox use recorded with OI-3; (2) one outstanding attempt per game, adding a permit carried in the message and a defined refusal result | **(1)**: during a stall other actions are blocked anyway, and skipped grants clear quickly afterwards `[INF]` | SE |
| ESC-5 | Actor stall (OI-3) | (1) finish the availability trace before G2, then decide; (2) move grant persistence off the actor loop, which needs a new ordering design; (3) accept the stall as a residual | **(1)**. Option 3 is a risk decision only Brian can make; it is not made here | SE and SA, then Brian |

If these are not decided, `chess-19w.7` stays open.

### 11. Open items

| ID | Item | Owner | By |
|---|---|---|---|
| OI-1 | No search is registered during the grant wait (registration follows the audit, `gateway.rs:341-344` `[OBS]`), so **any** stop in that window finds nothing: explicit `StopAnalysis`, a newer request, a move or takeback, the game leaving `InProgress`, the last subscriber detaching. A move queued behind the grant can be applied before a search on the old position starts `[INF]`. Pre-existing; the deadline bounds the window for the caller | Proposed owner `chess-a0r.3.13` (App Part B). Its acceptance does not cover this; PM to add: "a live or what-if request stopped or made stale during the grant wait starts no search" | PM before G2 package |
| OI-2 | CR53-R07 as worded conflicts with allowed post-game `WhatIf` | SE | before G2 |
| OI-3 | Actor availability under a pending Store write: moves, resign, abort, snapshot, shutdown, and the PLY-7 / TBD-30 2 s stop through the lease tick. Training is untimed (RULE-4), so flag and clock ticks should not apply `[INF]`. This list is not a complete requirements trace | SE and SA (ESC-5) | before G2 |
| OI-4 | The wire literal for this result is in §4.1. Dispatcher mapping and the spelling of other error details follow with the protocol work | App owner | `.3.13`, `.3.14` |

**Assumption ASM-CR53-1:** `b01458c` is the integration candidate. It contains unaccepted GATE-115 code. The reviewer found by inspection that the analysis arms of `Policy::check` do not pass through that change; tests were not run. Validate: PM, before implementation.

**Not analyzed or not run:** builds, tests, timing, fault injection; SQLite commit-time errors; Store thread restart and backlog effects; machine sleep; any front-end; released binaries; interaction with the CR-54 drafts.

**Next step:** re-check of this correction; SE rules on ESC-3, ESC-4, OI-2 and the OI-3 trace; then the G2 package.

### 12. Change history

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-12-02 | First proposal: deadline over send, reply and one `StoreBusy` retry; two `is_closed` checks; recommended `StoreUnavailable` with `cause: "unconfirmed"`; claimed a live game keeps playing, `C_inflight` met by actor and mailbox, a >5 s limit surfaces `StoreBusy`; timing inequality for failure only; "quit and reopen" in the message; cases A1 to A7. Reviewed: REWORK (3 Major, 5 Minor) |
| 0.2 | 2026-12-02 | Correction round for CR53-SA-REV-01: retry removed; one check; new code recommended with wire literals; live-play, `C_inflight`, certainty and attribution claims corrected; success-path timing and value protocol added; OI-1 widened; schedules and cases revised; escalations ESC-1 to ESC-5. v0.1 case numbers A4 onward are replaced by this table |
