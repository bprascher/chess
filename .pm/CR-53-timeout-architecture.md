# CR-53 timeout architecture: analysis-mark save with bounded retry, reply from the engine

**Artifact:** CR53-SA-ARCH-01 **v0.7** (history in section 12; v0.2 verbatim in Appendix A, replaced v0.4 text in Appendix B) · **Date:** 2026-12-04 · **Owner:** system-architect · **Stance:** Architect · **Beads:** `chess-a0r.3.108.13`, `.108.14`, `.108.15` (RC-01 to RC-08); `.118`, `.141`, `.146` stay open · **Finding addressed:** `chess-19w.7` (stays open)
**Status:** Draft. v0.5 corrected v0.4 for the re-check of 2026-12-03 (`.pm/REVIEW-2026-12-03-CR53-CR56-REV01.md` section 1, PASS WITH CONDITIONS). v0.6 records timeout answers 1 to 5, and v0.7 records two subsequent behaviour decisions from `chess-a0r.3.108`. Independent review of the draft is pending. Gate state: section 7. Recorded decisions: section 0. The existing CR-53 G2 permits branch construction and measurement. Merge and disposition of the availability findings are pending.
**Skills:** architecture-governance (loaded for v0.4; not reloaded for v0.5). Others not loaded; those parts are `Not skill-guided`. No Mermaid.
**Evidence:** source read at `d2a1def` plus working tree. sha256 prefixes: `error.rs` `9630728d`, `store/d3.rs` (read, not hashed), `session.rs` `d608727a`, `gateway.rs` `2e15829d`, `driver.rs` `e6a39f03`, `config.rs` `9c40f2e9`, `arbiter.rs` `babeb981`, `pool.rs` `0b1eac7b`, `plan.rs` `9e97062b`, `repo/apply.rs` `52d8ce30`, `repo/game.rs` `43b6af27`, `store.rs` `90507cc3`, `thread.rs` `726d77ac`, `open.rs` `8dd9a83f` (uncommitted change elsewhere in the file; the cited lines are unchanged). Tags: `[OBS]` read, `[INF]` inferred, `[UNV]` unverified. **Nothing was built, run or measured. No time in this document is a measurement.** **2026-12-04:** other work is changing `chess-app` (`session.rs` now `3c44a4cd`, `gateway.rs` `a28c2369`, new `analysis` module; uncommitted). I read the diff only far enough to see that it adds `ContextError::Transient`, an engine-factory `version` call, a stored-context helper and the module; no change to the grant arm or session shutdown appeared in it `[OBS diff, first part]`. Line numbers cited below have moved.

## 0. Recorded user decisions (2026-12-03 and 2026-12-04)

Quotes are Brian Prascher's words or replies as recorded in bead comments (second-hand to this author). A direct quote governs over the gloss.

| Ref | Recorded words | Covers | Does not cover |
|---|---|---|---|
| G2 contract (`.126`; `.138` answers 5, 6) | "I pass G2 for the CR-53 contract, items 12 to 15, with the retry design above (build on a branch and measure; no merge yet): yes"; "5. A"; "6. Yes, my CR-53 G2 covers the new chess-store method" | Items 12 to 15 and the retry design; the live limit ends at the first engine result; `set_analysis_used_within` | Later design detail |
| Branch build (`.146`, `.108.10`) | "My CR-53 G2 still stands for the brand build with the shared-writer limit." Reply to option A, worded "branch build" ("brand" read as a typo) | The G2 stands for building and measuring on a branch | The shared-writer limit is **not** accepted for release; decide again before merge. The retry behaviour of `.3.154` is not approved |
| Seams (`.108`, decision 3) | Reply "A": admit both test-only seams (a `chess-store` failpoint and tokio `test-util`) | DEC-7 / U-7 | Any non-test use |
| Reply rules (`.108`, `.108.14`, decision 4) | "I pass G2 for the two stop and end reply rules; formats later" | CR53-R35 and CR53-R36 behaviour; the R35 text for a Training grant says the game may be marked | Message formats and wire shapes (6.3, 6.4, U-4), TBR until `.3.14`; R33 |
| Stop retrying (`.108`, `.108.10`, `.108.14`, decision 5) | Reply "A" to U-3/DEC-2: if the user stops, asks again or makes a move while the app is still retrying the analysis-mark save, retrying stops for that request: no further attempt and no search; a save already in progress may still mark the game | CR53-R33 is decided | Mechanism; triggers other than those three (6.4) |
| Engine start (`.163`, `.3.141`) | DEC-1: reply "C" (change how the engine starts for analysis). Later, "I pass G2 for the engine start design, items 1 to 7." | Separate engine-start design v0.2 with ES2-01 to ES2-08. See 6.5 | Merge or acceptance of the 25 s limit for release |
| Closing (`.108`, 2026-12-04, answer 1, Q-B2) | Reply "A": once the app is closing, start no new analysis-mark save attempt and report an unanswered attempt as unconfirmed; an attempt already under way may still succeed | CR53-R34, R38 behaviour (O1, O2) | Mechanism; a gate pass |
| More stop triggers (`.108`, answer 2, Q-B3) | Reply "A": takeback, game end and the last screen watching the game closing also stop the analysis-mark retries, with the same "stopped before a result" behaviour and no analysis search; a save already under way may still mark the game | The former R33 extension; R35 for those triggers | Mechanism; formats; how an end indication after an earlier reply is named (R36) |
| Screen limit expiry (`.108`, answer 3, DEC-3 / U-6) | Reply "A": when the screen's 25 s limit expires with no first result, the front-end sends stop and tells the user the game may be marked | Front-end behaviour (5, 6.2) | Wording and wire formats; a gate pass |
| Input feedback (`.108`, answer 4, U-5) | Reply "A": leave NFR-8 as it is; no 100 ms input-feedback requirement for the save wait | U-5 closed | |
| Availability (`.108`, answer 5, Q-B1, `.118`) | Reply "A": measure; design D (separate read-only reset check) and E (show a stuck game, log it, limit shutdown) alongside "moves never wait"; decide C (take the mark save out of the game handler) after measurement; not F. A stuck disk freezing a game remains and comes back to him. **No stall accepted** | Which options are designed | D, E and "moves never wait" are **not designed here** (planned in B19); no design, requirement or gate |
| Stale after the mark is saved (`.108`, later decision 1) | "A. Yes (Recommended)" | If a move, takeback, game end or the last watching screen closing makes a request stale after the mark is saved and before its first result, the App replies once with "stopped before a result" | Gate passage, wire and message formats, post-result end indication and its name |
| Screen timeout (`.108`, later decision 2) | "A. Yes (Recommended)" | At 25 s without a first result, the front-end says analysis did not answer and ignores any late result for that request. The existing stop action and warning that the game may be marked still apply | Gate passage, exact wording and wire formats, handling a late non-result reply |

The 2026-12-04 replies are decisions on behaviour and direction. None is worded as a G2 or G3 pass.

## 1. Result of the two confirmations

| # | Question | Answer | Condition |
|---|---|---|---|
| 1 | Can this one save use a shorter database wait? | **Yes** `[INF]` | Needs a small `chess-store` change (`chess-a0r.3.108.12` is **needed**) |
| 2 | Are moves not held up between retries? | **Yes for the game's own actor, if the retry loop is outside it** `[INF]`. Today's actor handles the grant inline, so a loop placed there would fail | A move that arrives **during** an attempt still waits for that attempt. **With grants in more than one game, a move can also wait in a gap**, behind other games' attempts on the shared writer thread (1.2, OI-8). Brian has heard this limit and ruled for the branch build only (section 0) |

Neither failed. Brian has since ruled that the G2 stands for the branch build with the shared-writer limit, which he has not accepted for release (section 0). The separate problem with the 25 s screen limit for live analysis was decided on 2026-12-03: option A (section 6.2). The engine figures behind the 25 s limit were wrong and are restated in section 6.1; Brian chose to change how the engine starts for analysis (DEC-1, reply "C"; section 6.5).

### 1.1 Evidence for confirmation 1

- Every write connection gets `busy_timeout` 5 s `[OBS open.rs:32, 54]`. `Store::set_analysis_used` offers no other value `[OBS store.rs:339-342]`, so `chess-app` alone cannot shorten it.
- `chess-store` already shortens it for one call: `repo::apply::with_busy` (crate-private) sets a value, runs, and restores the old one, also after an error return `[OBS repo/apply.rs:63-76]`. The startup scan uses it `[OBS store/d4.rs:38-61]`; the apply path uses 100 ms.
- The save runs on the single writer thread as one job `[OBS thread.rs]`, so a temporary value affects no other write. It takes its lock with `BEGIN IMMEDIATE` `[OBS repo/game.rs:191-206]`. An existing test holds that lock from a second connection and expects the shortened apply to give up quickly `[OBS repo/apply.rs:815-850; not run]`.

**What the shorter wait does not bound:** time queued behind other writer-thread jobs; the preceding `get_game` read (read pool, 5 s busy timeout, unbounded wait for a free connection `[OBS open.rs:83, readpool.rs:43-58]`); disk I/O including full sync and the automatic checkpoint inside commit; scheduling. `A_wait` is therefore a limit on **the save's database lock wait only**. The read and queue time are not limited by `A_wait`; `D_grant` bounds them for the caller. No shorter read wait is designed: that would be a second Store change, which answer 6 does not cover (RR-03).

### 1.2 Evidence for confirmation 2

- One actor task per game takes messages one at a time from a FIFO mailbox and awaits the grant inline `[OBS session.rs:436-471]`.
- If each message is **one attempt** and the caller sleeps the gap, the actor is idle in the gap. A move queued during attempt `n` is ahead of attempt `n+1` in the mailbox `[INF]`.
- A non-ending move does not wait for the database lock of this save: it appends to the journal and calls `apply_records`, which waits at most 100 ms for the lock and queues the batch when the database is busy `[OBS session.rs:635-708; repo/apply.rs:51]`. The actor awaits that call, and it runs on the single writer thread `[OBS session.rs:707; thread.rs]`. So it also waits behind any job queued there, **including other games' grant attempts**: with `k` games each having an attempt queued, up to about `k` x 1.5 s `[INF]`. This was not stated as a limit in v0.3.
- **Not covered:** a move that ends the game, resign and abort have their own reads and 5 s Store waits and can fail `Busy` under the same lock. That is existing behaviour. A writer thread occupied by another long job holds the attempt, and the actor, past 1.5 s; also existing.

## 2. Contract

| Value | Setting (all `ESTIMATE`, untested) | Source |
|---|---|---|
| `D_grant`, whole grant operation (all attempts and gaps) | 10 s, monotonic, from before the first step | Approved starting value |
| `R_auto` | 5 retries after the first try (6 attempts at most) | Approved |
| `A_wait`, **save's database lock wait** per attempt | 1.5 s, shortened to what remains | Approved "about 1.5 s" |
| `G_retry` | **No less than** 0.2 s after a busy result | Approved "about 0.2 s" |
| `R_reply`, held back to return the last result | 0.2 s | Design value (v0.3); SE to enter |
| `A_min`, shortest wait worth starting | 0.1 s | Design value (v0.3); SE to enter |
| Screen limit, live analysis and what-if only | about 25 s; for live analysis it ends at the first engine result | Approved; live meaning decided 2026-12-03 (answer 5). Adequacy: section 6.1, DEC-1 |

**The last attempt must be shorter.** 6 x 1.5 s + 5 x 0.2 s is exactly 10.0 s, leaving nothing for the mailbox, the read or scheduling. With a full sixth attempt, a continuously locked database would end as "unconfirmed" instead of "database busy". Each attempt therefore waits `min(A_wait, remaining - R_reply)`. Under continuous contention attempt 6 starts near 8.5 s, waits about 1.3 s and ends near 9.8 s `[INF]`. If overheads leave less than `A_min`, fewer than 5 retries run. Some busy codes return at once instead of after the wait `[OBS error.rs:220-229]`; six attempts can then be used up in about 1 s. That is expected behaviour, not a defect.

Retry applies to the analysis-mark save only. No other `StoreBusy` rule changes.

## 3. Mechanism

Design sketch, not compiled `[UNV]`. v0.4 text: Appendix B.

```rust
// chess-store: new public method; set_analysis_used stays unchanged.
pub async fn set_analysis_used_within(&self, id: GameId, lock_wait: Duration)
    -> Result<(), StoreError> {
    self.write(move |conn| apply::with_busy(conn, lock_wait,
        |conn| game::set_analysis_used(conn, id))).await
}

// chess-app, private. What the actor answers for one attempt:
//   Ok(Marked(newly))   committed, or already marked
//   Ok(Busy)            the read or the save reported StoreError::Busy: nothing written
//   Ok(NotAttempted)    no Store write was started: too little time left, or shutdown, or caller gone
//   Err(Stale | Denied | GrantUnconfirmed | Session(Store(e)))

// caller side, outside the actor (SessionHandle::mark_analysis_used)
// `cancel` is set once, with a reason: Stopped (request) or Shutdown (core). Checked first.
no_further()  = if busy_seen { StoreBusy } else { GrantUnconfirmed }        // the end rule
cancelled(delivered_unanswered) = match reason:
    Stopped  => Stopped                                                     // R35
    Shutdown => if delivered_unanswered { GrantUnconfirmed } else { Closed }

deadline = now + D_grant; busy_seen = false
if cancel set: return cancelled(false)
loop (attempt 1..=1 + R_auto):
    permit = grant_gate.lock_owned()
        on cancel: return cancelled(false)
        on deadline: return no_further()
    if deadline - now < A_min + R_reply: return no_further()
    send MarkAnalysisUsed{action, epoch, deadline, permit, reply}           // 2 s mailbox limit
        on cancel: return cancelled(false)
        on deadline: return no_further()                                    // not delivered
        on mailbox limit: return MailboxFull;  closed: return Closed
    wait for reply, cancel, deadline    // order when several are ready: cancel, reply, deadline
        on cancel: return cancelled(true)
        on deadline, or reply channel closed: return GrantUnconfirmed
    if cancel set: return cancelled(false)
    match reply:
        Ok(Marked(n))     => return success
        Ok(NotAttempted)  => return no_further()
        Ok(Busy)          => busy_seen = true
        Err(e)            => return e                                       // no retry
    if attempt == 1 + R_auto or deadline - now - G_retry < A_min + R_reply: return StoreBusy
    sleep(G_retry) or cancel => return cancelled(false)                     // permit released

// actor, one message = one attempt
if shutdown set or reply.is_closed():  write nothing; Ok(NotAttempted)
if message epoch != current epoch:     Err(Stale)
Policy check                           => Err(Denied)
get_game: Busy => Ok(Busy); other error e => Err(Store(e)); already marked => Marked(false)
if shutdown set or reply.is_closed():  write nothing; Ok(NotAttempted)
wait = min(A_wait, (deadline - now) saturating_sub R_reply)
if wait < A_min:                       write nothing; Ok(NotAttempted)
match set_analysis_used_within(id, wait).await:                             // always awaited
    Ok          => Marked(true)
    Busy        => Busy
    Internal    => log at error; Err(GrantUnconfirmed)                      // RC-04
    other e     => Err(Store(e))
// before replying Marked(_): handle the messages already queued (count taken when the save
// returned); if the epoch then differs from the message epoch, reply Err(Stale)     (OI-9)
drop permit
```

| Point | Rule | Reason |
|---|---|---|
| **End rule (RC-01)** | `StoreBusy` only if at least one attempt of **this operation** got a real busy answer and every delivered attempt was answered busy or not attempted. When no further attempt is possible and none was busy: `AnalysisGrantUnconfirmed`. `NotAttempted` never counts as busy | "Database busy" is said only when a busy database was met. Covers the late first attempt (actor side) and the case where no attempt fits before `D_grant` ends (caller side) |
| **Lost writer reply (RC-04)** | Every `StoreError::Internal` returned by the **save call** is `AnalysisGrantUnconfirmed`. `Internal` from the preceding read, and every other error from either call, keeps its code | A lost writer reply and other faults are the same value `[OBS thread.rs StoreThread::run; error.rs map_sqlite]`. The App knows which call returned it, so the rule is testable without a Store change. Some faults that wrote nothing are then reported as unconfirmed, which claims nothing false. The error is logged |
| One outstanding grant message per game | The gate lives on `SessionHandle` and is shared by its clones. The permit travels in the message and is dropped with it: after the attempt, when a send fails, or when the actor exits | Without it, concurrent analysis requests stack attempts and a move could wait several of them. With it, a move waits at most one attempt of that game |
| Permit expiry | The end rule. If this request has seen no busy answer, another request's save for the game may be outstanding, so the game may be marked (RR-10) | The unconfirmed message speaks about the game, which stays true |
| Policy rechecked every attempt | The game may change in a gap; `Denied` ends the loop | Moves flow between attempts |
| A started write is never cancelled | The actor keeps awaiting it. No timeout around the Store call inside the actor | A terminal command could otherwise write `GameEnd(false)` ahead of a pending write |
| Wait computed in the actor | Mailbox delay is subtracted. Writer-queue delay is not; the caller deadline covers it | Keeps the Store interface to one duration |
| `get_game` busy | Counts as a busy answer: nothing written. It can take longer than `A_wait` | Same user meaning |

## 4. Outcomes

First matching row from the top decides. v0.4 table: Appendix B.

| # | Situation | Result to caller | Latch | Retry |
|---|---|---|---|---|
| O1 | Core shutdown seen, a delivered attempt unanswered (decided, 2026-12-04; the attempt may still succeed) | `AnalysisGrantUnconfirmed` | unknown | none |
| O2 | Core shutdown seen, nothing of this request unanswered (before delivery, in a gap, or after an answer) | `Closed` (design choice; not in the recorded words); no further attempt (R34, decided) | this request may already have written | none |
| O3 | Request stopped, superseded or made stale (section 6.4) | Stopped before a result (R35); no further attempt (R33), no search (R32) | a write already started may still commit | user |
| O4 | Save committed, or already marked | Success; then `Allowed` audit and search | true | |
| O5 | `MailboxFull`; actor gone before delivery (`Closed`) | `MailboxFull` / `Closed`; not a database busy signal | not written by this attempt | none |
| O6 | `Denied` | `Denied` | not written by this attempt | none |
| O7 | A typed Store error answered by the attempt, **other than `Internal` from the save call** | Returned as is (B12 section 3); "not acknowledged" | commit state not claimed | none |
| O8 | Delivered attempt: reply channel closed, `D_grant` passes unanswered, or the save call returns `StoreError::Internal` | `AnalysisGrantUnconfirmed` | unknown | user |
| O9 | Attempt answered busy and another still fits | Next attempt | not written by that attempt | automatic |
| O10 | No further attempt possible (retry count, no room for `A_min` + `R_reply`, `D_grant` while waiting for the permit or to send, or attempt not made) and **at least one busy answer** | `StoreBusy`, "database busy"; manual retry | not written by this request; another request may have marked it | user |
| O11 | The same, with **no busy answer** | `AnalysisGrantUnconfirmed` | not written by this request; state for the game not claimed | user |

No non-success starts a search or records `Allowed` `[OBS gateway.rs:327-340 returns before `Allowed`]`.

**Is `StoreBusy` from the save a definite non-commit?** Yes `[INF]` (CR53R-11). It comes from taking the lock, a statement or the commit; a failed commit leaves the transaction to roll back when dropped. `StoreBusy` also covers out-of-memory, interrupt, lock-protocol and schema-change codes `[OBS error.rs:220-229]`; the same reasoning applies. The checkpoint after commit cannot turn a committed write into an error, because the default hook returns success `[OBS bundled sqlite3.c, sqlite3WalDefaultHook, read for v0.3]`. A test with an injected commit-time failure has not been run.

## 5. Wire and user outcome

`AnalysisGrantUnconfirmed` is the approved new code. Proposed body: `{"code":"AnalysisGrantUnconfirmed","message":"<below>","details":{}}`.

| App result for an `Analyze` request | Wire code | Message (proposed) |
|---|---|---|
| Grant unconfirmed | `AnalysisGrantUnconfirmed` (new, item 12) | "Analysis did not start: saving the analysis-used mark was not confirmed. This game may still be marked as having used analysis. Moves and other actions in this game may be delayed until saving finishes. Wait before trying again." |
| All busy | `StoreBusy` (existing) | "Analysis did not start: the database is busy. Try again." |
| `MailboxFull` | `Internal{id}`, as App SDD §4.12/DD-APP-02 map a full mailbox today `[OBS SDD-chess-app.md:930, 987]` | "Analysis did not start: the game is not responding. Wait, then try again." (command-specific text; code unchanged) |
| `Closed`: actor gone before delivery, or shutdown with nothing unanswered (O2, O5) | `NotFound{entity: game}` (existing, same source; code unchanged) | "Analysis did not start: this game is not open for analysis now." Not worded as "game not found"; no claim that nothing was saved by earlier requests |
| `Denied` | `Denied{reason}` (existing) | existing |
| Other Store errors | existing store codes | Must not say "nothing was changed" for this command |
| Engine cannot be obtained **before the save** (the gateway asks for the engine handle first `[OBS gateway.rs request_with_id: engines.analysis before mark_analysis_used]`) (RC-06) | `EngineUnavailable{cause}` (existing) | "Analysis did not start: the engine is not available. Try again." No statement that the game is marked, or that it is not |
| Engine failure **after an acknowledged grant**, before the first result | `EngineUnavailable{cause}` (existing) | "Analysis stopped: the engine failed. This game is marked as having used analysis. Start analysis again." The "marked" sentence only when this request needed and got the mark (Training, unfinished) |
| Stopped, superseded or made stale before a result; end of a live stream (behaviour decided, R35, R36) | wire code and body **TBR**, `chess-a0r.3.14` (DEC-5) | For a Training grant the stopped text says the game may be marked |
| Screen limit (about 25 s) expires with no first result (front-end rule; answer 3 and later decision 2) | none: the front-end sends stop | Tells the user that analysis did not answer in time and that the game may be marked. Ignores any late result for that request. Exact wording TBR. The "marked" statement applies to a Training grant `[INF]` |

**Older client:** it cannot receive the new code. Front-end and core are one build, and a different `protocol_version` is refused at `hello` (D-16, §5.6) `[OBS architecture.md §5.6]`.

**Dispatcher:** the general "one transparent retry in the core" for `StoreBusy` `[OBS SDD-chess-app.md:1265; architecture.md:1050]` must exclude `Analyze`. Otherwise a second 10 s operation stacks on the first.

While the request runs, the screen shows that it is still working. **No NFR-8 claim is made for the save:** NFR-8 applies "while an engine search or background analysis runs" `[OBS requirements.md:1134]`. A 100 ms feedback rule during the save would be a new requirement for the SE to raise (RR-13). No next step is verified for a Store call that never returns.

## 6. Reply from the engine

The App adds **no** timeout around the engine; the engine's own timers apply. The screen limit is a front-end rule for `LiveAnalysis` and `WhatIf` only; other commands keep 10 s. No protocol or front-end exists yet.

### 6.1 Engine time after the grant, from the engine source (replaces the v0.3 table; RR-01)

These figures describe the engine **as built today**. The engine-start design (`.163`) would change several paths; it is not redone here (6.5).

**v0.3 was wrong.** It counted engine start as one 5 s wait and called 9 s (what-if) and 17 s (live) sums of the bounded parts. The "up to about 9 s engine worst case" shown to Brian (`.126`) is **not a bound on any path that starts the engine**.

#### 6.1.1 The timers and the order of steps (`[OBS]`)

| Fact | Source |
|---|---|
| Handshake timeout `H` = 5 s applies to **each** wait for a reply (`uciok`, `readyok`) and, separately, to **each** line written to the engine | `config.rs:39`; `driver.rs:463-484, 494-520, 573-629` |
| Start: spawn, `uci`, wait `uciok`, check name, send options, `isready`, wait `readyok` | `driver.rs:552-644` |
| A **start** that ends in a reply-wait timeout is killed and **restarted once**. Other failures, including a write timeout, are not restarted | `driver.rs:537-550` |
| Kill and reap wait: up to `shutdown_grace` = 1 s | `driver.rs:424-434`; `config.rs:43` |
| Before each search, `prepare` sends `MultiPV` if it differs from what is set and `ucinewgame` if asked; if anything was sent it waits for `readyok` (up to `H`). A timeout here kills the engine and fails the request; **no restart** | `driver.rs:646-692, 696-715` |
| The analysis option plan does not set `MultiPV`, so after any start the first search with MultiPV 3 (ANA-1 default) goes through that extra wait | `plan.rs:55-80`; `driver.rs:611-627, 649-678` |
| The search timers start after `go` is written. Soft `stop` at limit + 0.5 s; kill at limit + 2 s | `driver.rs:712-714, 751-762, 787-799`; `config.rs:40-41` |
| An engine found exited is restarted at the next request (same start rules) | `driver.rs:522-535` |
| Start and `prepare` read no commands. A stop sent then is applied after `go`; a dropped request is noticed after `prepare`; only shutdown interrupts | `driver.rs:696-715, 730-749` |
| A dropped running search is stopped and drained: up to 2 s, then kill | `driver.rs:779-786, 847-872` |
| One shared analysis engine. Waiting interactive requests (live, what-if, on-demand post-game) are served in turn; they preempt **background** work only, never each other | `arbiter.rs:111-117, 153-164`; `pool.rs:101-114` |
| Progress is sent from the first `info` line that has a depth and a score; the final result is sent at `bestmove` | `driver.rs:826-834, 875-899, 923-955` |
| `warm()` exists on the engine handle; `chess-app` does not call it | `pool.rs:187-191`; search of `chess-app/src` |

Search limits used: what-if 2 s; live 10 s (ANA-1, depth 20 or 10 s) `[OBS requirements.md ANA-1; architecture.md §4.8]`. The App code that builds analysis requests is not written, so these limits, MultiPV and `new_game` for analysis are design intent `[UNV in code]`.

#### 6.1.2 Time per path, from grant acknowledgment (`[INF]`: sums of the timers above; no value is measured)

Each figure is the **latest** time the timers allow, rounded up to whole seconds; a reply wait that succeeds takes less than 5 s. "Live" is to the **first result or failure**: with a silent engine nothing arrives until the kill at 12 s after `go`, plus up to 1 s to reap.

| Path | Engine steps (latest) | What-if, success (final result) | What-if, failure reported | Live, first result or failure |
|---|---|---|---|---|
| **P1 warm, nothing to prepare** | search | 4 s | 5 s | 13 s |
| **P2 warm, MultiPV or new game to prepare** | prepare 5 + search | 9 s | 10 s (6 s if prepare itself times out) | 18 s |
| **P3 cold, first start succeeds** | start (5 + 5) + prepare 5 + search | 19 s | 20 s | 28 s |
| **P4 cold with one restart** | failed start (6 if `uciok` is late; 11 if `readyok` is late) + start 10 + prepare 5 + search | 30 s | 31 s; **22 s** if both starts time out (no search) | 39 s |
| **P5 lane held** | wait `L` + one of P1 to P4 | `L` + the row | `L` + the row | `L` + the row |

The shortest possible time on P4 is just over 5 s (the first timed-out wait). The re-review's "at least 14 s" is one combination inside that range, not its floor.

**Lane wait `L`** (P5):

| What holds the engine | `L` |
|---|---|
| Background evaluation, engine answers `stop` | short `[UNV]` |
| Background evaluation that ignores `stop` | up to about 3.2 s from its `go` (0.2 s limit + 2 s, + 1 s reap) `[INF]` |
| Background evaluation still starting or preparing | the rest of its start (not interruptible): up to the P4 start and prepare time |
| **One other interactive search** (another game's live analysis, a what-if, on-demand post-game) | until it ends. **This is a healthy path:** a live search is meant to run to its 10 s cap, so `L` can be about 10 s with nothing wrong; up to 13 s from its `go` if it goes silent `[INF]` |
| A dropped (superseded) search | drain up to 2 s + 1 s reap; if dropped during start or prepare, the rest of those |
| Several interactive requests ahead | the sum. **No bound exists** |

The requirements draft (from v0.5, sha256 `af15d9b8`) carries these figures, with the reap allowances, in its engine-time table. Neither document holds a proven worst case. This section is the source for per-path values of the engine as built.

**Excluded from every row:** the gateway's context lookup before the grant (for a live session a read of the actor's published snapshot, otherwise Store reads with their own waits `[OBS session.rs SessionRegistry::context, stored_game_context]`; v0.4 wrongly said it used the actor mailbox); the process spawn call; any wait on a write to an engine that has stopped reading (each up to 5 s more; such a write inside the search loop also delays the kill timer `[OBS driver.rs:787-799]`); scheduling and result checks; front-end work before dispatch; transport; display; machine sleep.

#### 6.1.3 Against the 25 s limit

A full 10 s save leaves 15 s for lane wait, engine, front-end and transport.

| Path | What-if: 10 + engine (latest success) | Live: 10 + engine (latest first result or failure) |
|---|---|---|
| P1 | 14 s (fits) | 23 s (fits, 2 s left) |
| P2 | 19 s (fits) | **28 s (exceeds)** |
| P3 | **29 s (exceeds)** | **38 s (exceeds)** |
| P4 | **40 s (exceeds)** | **49 s (exceeds)** |
| P5 | `L` more. The P1 case has 11 s of margin | `L` more. The P1 case has 2 s of margin, so any lane wait above 2 s can take it past 25 s. A healthy live search ahead can be 10 s `[INF]` |

What-if failure reports are 1 s later than the success figures (15, 20, 30, 41 s).

With an instant save, live P3 (28 s) and P4 (39 s) and what-if P4 (30 s) still exceed 25 s. A healthy engine is **expected** to start well under 1 s (architecture §4.7/4.8 expectation) and to show a first result within 1 s (ANA-1, `EST`); both are unmeasured. So the expected case is far inside 25 s, and the exceeding cases need slow or silent engine waits or a busy lane. On an exceeding path the screen can give up on a request that is still working, with the game already marked. This returned to Brian as DEC-1; he chose to change how the engine starts (section 6.5). `chess-a0r.3.141` stays open.

### 6.2 Decided 2026-12-03: the live limit runs to the first result (option A)

Brian, `chess-a0r.3.138` answer 5 (relayed): "A", to the question put as "CR-53 live analysis: the 25 s limit runs until the engine's first result". Options as put in v0.3, kept as history:

| Option | Meaning for live analysis | Result |
|---|---|---|
| **A** | The 25 s limit runs until the first engine result (or failure). Later results arrive as progress and the screen limit no longer applies | **Chosen** |
| B | Reply waits for the final live result; limit about 30 s for live | not chosen |
| C | Reply waits for the final result; limit stays 25 s | not chosen |

v0.3 said a silent engine is declared failed "at 17 s". That was wrong; use section 6.1. **What-if is unchanged:** its reply waits for the final result or a failure.

**When the limit expires (decided 2026-12-04, answer 3 and later decision 2):** with no first result at 25 s, the front-end sends stop, says analysis did not answer, warns that the game may be marked, and ignores any late result for that request. During the save, the stop ends retries (R33, section 6.4). A save already under way may still mark the game. After the save, the stop ends the search (section 6.3). The draft proposes keeping the timeout visible even if a late non-result reply acknowledges the stop or reports failure. Treatment of those replies, the exact timer and delivery ordering, wording and protocol formats are TBR. For what-if, "no first result" is read as no reply, since its reply is the result `[INF]`. The protocol must let the front-end send stop while its original command awaits a reply (`.3.14`, UI and CLI tasks).

### 6.3 Design of option A (sketch; not compiled)

Gate state: the behaviour of one "stopped before a result" reply (R35) and exactly one end indication (R36) passed G2 in the original ruling. The subsequent behaviour decisions cover takeback, game end and the last screen closing while retries run, and all four named stale triggers after the mark is saved and before the first result (section 0). The task, gateway streaming form, progress check, ordering, cancel by drop, failure after the reply, formats and wire shapes remain TBR (RC-03).

| Part | Responsibility |
|---|---|
| `AnalysisService` | Registers a cancel signal for the request **before** calling the gateway. Starts the analysis as its own task, owned by `Core`, and awaits a one-shot "first answer" from it. The task **outlives the reply** |
| `EngineGateway` (a streaming form of `request_with_id`) | Stays the only path to the engine: policy, grant, `Allowed` audit, search registration, engine call. Puts its own channel in `SearchRequest.updates`, so every progress line is checked before it leaves. The registration and audit entry live as long as the task, because the task owns the whole call `[OBS today both are scoped to that future: gateway.rs:341-365]` |
| Progress check | Same as a final result: the line must be legal for the searched position and its score is turned to White's view (DD-APP-11 steps 6, 7). An invalid line is dropped and logged; it is never shown and does not count as the first result. The final result check stays the judge of engine failure |
| Ordering | Progress, then exactly one end. Updates still queued when the search returns are forwarded or discarded **before** the end; nothing follows the end |

What completes the reply, and what follows:

| First thing that happens | Reply to the `Analyze` request | Afterwards |
|---|---|---|
| A valid progress line | Success, carrying that line | Progress events, then one end: completed (with the final result), failed (with cause), stopped, or superseded |
| Final result with no earlier progress | Success, carrying the final result, marked complete | Nothing more |
| Engine failure (any path of 6.1) | `EngineUnavailable{cause}` | Nothing more. Latch stays set. Audit marks engine failure |
| Stopped or superseded (`StopAnalysis`, newer request); made stale (move, takeback, game end, last watching screen closing) | One non-success reply, "stopped before a result"; the Training text says the game may be marked. R35 as passed covers stop or supersession. Later decision 1 covers the named stale triggers after the mark is saved and before its first result | Nothing more. If the first result was already sent, the design proposes "superseded" for a newer request and "stopped" otherwise. Naming the end indication for staleness remains TBR |
| Core shutdown | During the grant: O1 or O2 (decided for the unanswered attempt). After the grant: "stopped before a result" or end "stopped" (design, TBR; not in R35's words) | Nothing more |
| Grant does not succeed | Section 4 | Nothing more |

| Topic | Rule |
|---|---|
| **Failure after the reply** (NFR-9) | The task sends the failed end event on the game's event stream. The front-end shows "Analysis stopped: the engine failed. Start analysis again." The lines already shown stay visible, marked as incomplete. The audit entry is marked engine failure; the latch stays set. Not reuse of the computer-move `EngineUnavailable` game event by assumption: the shape is protocol work |
| **Stop or supersede before the first result** | **During the grant:** the task does not drop the gateway call. It sets the request's cancel input; the call returns O3 and appends one `Denied("analysis_request_stopped")` audit entry, as every other failed grant does (RC-07). **After the grant:** the task drops its search future. The driver stops and drains `[OBS driver.rs:779-786]`; during start or prepare it finishes those first. There is no partial result to return |
| **Stop after the first result** | Same drop; the end is "stopped"; shown lines stay |
| **Preemption** | Live analysis and what-if are interactive and are never preempted by the arbiter `[OBS arbiter.rs:153-208]`. For them "preempted" means superseded by a newer request. `Preempted` stays a background-only result |
| **Why cancel by drop, not `engine.stop()`** | Today a search is registered **before** it reaches the head of the lane, and `cancel` calls `engine.stop()`, which stops whichever interactive search is **running**, not the registered one `[OBS gateway.rs:341-365, 372-386; arbiter.rs:121-126]`. Cancelling a queued request would stop another request's search `[INF]`. A stop sent to an idle engine is also lost `[OBS arbiter.rs:42-45]`. Dropping the request's own future has neither fault. This applies to analysis; computer-move `PlayBest` is not changed |
| **After the reply** | No screen limit. The engine's kill timer bounds the rest of the search, and the task always produces an end while the process lives. A lost connection follows the existing resubscribe path |
| **Needed from the protocol (`chess-a0r.3.14`, DEC-5)** | (1) Reply shape and "complete" mark. (2) Progress and end events and the "stopped before a result" outcome. (3) An analysis ID known to the client **before** progress can arrive (for example chosen by the client), because the reply and events can travel in either order; late events of an old ID are ignored. (4) A way to learn the end after a lagged subscriber gets a snapshot, which holds no analysis state. (5) Live progress goes on the game's stream (DD-APP-12) |
| Interface effect | No `chess-engine` change. `chess-app` internal task and gateway form; new wire shapes are a G2 matter at `.14`. Not needed for the `.108.10` grant build |

### 6.4 Stop, stale requests and shutdown during the grant (RC-02; RR-06, RR-12)

Today nothing is registered until after the grant, so a stop finds nothing. The server runs queries concurrently with commands `[OBS SDD-chess-server.md:339]`, so a stop can arrive in the middle of a grant. v0.4 text: Appendix B.

#### 6.4.1 Three separate rules

| Record | Rule | Authority | In controlled edits | In the `.108.10` build |
|---|---|---|---|---|
| **R32** | A request stopped or made stale while the mark is being saved starts **no search** | `chess-a0r.3.13` acceptance (Brian item 16, B16); for takeback, game end and last screen also answer 2 | Carry | Yes |
| **R33** | If the user stops, asks again or moves, **or** on takeback, game end or the last screen watching closing, while the app is retrying, there is **no further attempt** and no search; a save under way may still mark the game | Brian, decision 5 and 2026-12-04 answer 2 | Carry in force for all six triggers | Yes for the input, move and game end; takeback and subscriber sources do not exist yet |
| **R34** | Once the app is closing, **no new attempt** | Brian, 2026-12-04 answer 1 | Carry in force | **Yes, wired** (8.2) |
| **R38** | An attempt unanswered at closing is reported **unconfirmed**; it may still succeed | Brian, 2026-12-04 answer 1 (O1) | Carry in force | Yes |
| **R35** | One "stopped before a result" reply | Original G2 (decision 4). Further triggers during retries by answer 2 and after the save but before the first result by later decision 1 | Carry the behaviour with its respective authority. Formats TBR | Private `Stopped` result only during the grant; no wire |

Not covered by any recorded words: suspend, void or reset of the game as separate causes. A void or reset that ends the live game is read as "game end" `[INF]`.

#### 6.4.2 Mechanism (design; TBR in controlled edits)

| ID | Rule |
|---|---|
| C-1 Cancel input | Each grant operation takes one cancel input, set once with a reason. **Stopped:** raised by `StopAnalysis` (including the front-end's stop at screen expiry), a newer request for the game or the last screen watching closing (owner: `AnalysisService`), or by an epoch change (C-3). **Shutdown:** raised by core shutdown. If shutdown is set it is the reason reported |
| C-2 Epoch with position (RC-07) | The actor publishes the game and its **epoch** as **one** value on the existing snapshot watch channel. The request takes **one** borrow and derives context, position and epoch from it. Today `context()` and `live_game()` borrow separately `[OBS session.rs]`; planning must not combine two borrows. Without a live session there is no mark to save |
| C-3 How the actor stops another task (RC-07) | It holds no handle to any request. A move, a takeback or the game leaving `InProgress` increments the epoch in the published value **before** the actor replies to that command. The request's task watches the channel and treats a changed epoch as Stopped, during the grant and for the life of the search. The actor also refuses a grant message with an old epoch (`Stale`, reported as O3) |
| C-4 Move queued behind a successful save (**new, OI-9**) | A move sent while the save is running is still unapplied when the save returns. Without a rule the caller could see success and start a search first. So the actor handles the messages already queued at that moment, then compares the epoch, then replies. The wait counts against `D_grant`; if it runs out the result is O8 |
| C-5 Shutdown in the actor | The actor starts no save once it has seen the shutdown signal (section 3). A save already past that check runs to its end |
| C-6 After the grant | A set cancel input or a changed epoch starts no search |

Not built on this tree: the actor has no takeback message `[OBS session.rs enum Message]` and there is no subscriber tracking; both rules apply when they are added.

### 6.5 Dependencies on the engine-start design (`.163`; not redesigned here)

Brian passed G2 for items 1 to 7 of the separate engine-start design v0.2 (`chess-a0r.3.163`; review section 6 of `.pm/REVIEW-2026-12-04-CR56v2-ENGINESTART.md`, with ES2-01 to ES2-08). The 25 s allowance applies to the build. Release adequacy still needs measurements and a merge decision. This draft carries only the integration dependencies below.

| Point of contact | Effect on this document |
|---|---|
| Engine times (6.1) and the 25 s limit | 6.1 stays the account of today's engine. Do not copy its per-path figures into controlled text as the target design. R10 and `.3.141` stay open; M7 must be re-run on whatever engine design is built |
| Start alongside the save (its A-1, A-2) | The gateway order changes. The pre-save failure of section 5 (no engine handle) remains possible before both start. No search until both succeed |
| Start fails while the save runs (its A-3) | The grant ends by its own rules first. Reply: the grant's result if it failed, otherwise `EngineUnavailable` with the **after-acknowledged-grant** message. Consistent with section 5 |
| Stop during a shared start | R32, R33 and R35 are unchanged; the caller does not wait for the start |
| Shutdown order (its 2.5, E-4) | Its "raise analysis cancel signals" must raise the same shutdown signal as 8.2. Setting it twice is harmless. The engine pool's closed flag is not part of `.108.10` |
| Screen limit expiry (answer 3 and later decision 2) | The front-end's stop reaches a caller waiting on a shared start. The caller leaves without waiting for the start, and the front-end ignores late results for the expired request |
| Its note that DEC-2 is open | Out of date (decision 5). Its R3b still needs the running superseded search to be cancelled, which is 6.3 design (TBR) |

### 6.6 Availability work chosen on 2026-12-04 (answer 5; not designed here)

| Option (`.118`; requirements draft, availability section) | Decision | State |
|---|---|---|
| A: measure (M6, M11; M10 once the lease tick exists) | Yes | Planned |
| B: ordinary moves never wait for the database | Alongside D and E; direction already given on `.154` | Not designed here |
| D: separate read-only check for a reset | Design | Planned in B19; not designed here |
| E: show a stuck game, log it, limit shutdown | Design | Planned in B19; not designed here |
| C: take the mark save out of the game handler | Decide after measurement | Open |
| F: allow more than 2 s | No | PLY-7 figure unchanged |

None of this is in `.108.10`. Until D and E are designed and built, the exposures of OI-3 and OI-8 stand. D and E will touch the actor loop (DD-APP-10) and shutdown (8, 8.2 B-2), so their design must be reconciled with this document. A stuck disk can still freeze a game after them; that remainder returns to Brian. **No stall is accepted.** `[OBS store.rs lease_beat]`: the lease heartbeat is a write on the shared writer thread, which bears on D (the requirements draft raises it as SE-118-1).

## 7. Change impact and gate

| Item | Content |
|---|---|
| `chess-store` change needed | **Yes:** one public method and its tests; no schema, journal or stored-format change. `.108.12` |
| `chess-app` change | Retry loop, permit, message fields (action, epoch, deadline, permit), private attempt result, `GrantUnconfirmed`, `Stale`/`Stopped`, error mapping, cancel input, shutdown signal, epoch in the published snapshot, queued-message handling before a success reply; later, the analysis task and gateway streaming form (6.3) |
| Gate: covered | Contract items 12 to 15 with the retry design, the new Store method, the live limit to the first result, original R35 and R36 behaviour, and the branch build. Recorded behaviour decisions include all R33 triggers, R34, R38, the after-save stale reply, screen-expiry behaviour, U-5 and the availability choices. Their authority is listed in section 0. The permit, shortened last attempt, `R_reply` and `A_min` are design readings of the approved words `[INF]` (re-review §5) |
| Pending gate or decision | Formats and wire shapes (6.3, 6.4, G2 at `.14`, DEC-5), the mechanism of 6.3 and 6.4.2, designs for D, E, "moves never wait" and C, the proposed CLI exit class (possibly G3, DEC-6), any stall or PLY-7 breach, release acceptance of the shared-writer limit, and merge. The v0.5 corrections (end rule, `Internal` rule, OI-9, RC-06 message) still need independent review. Section 6.5 records the separate .163 gate |
| Controlled edits may carry (RC-03) | **Record:** section 0 decisions with their own authority, section 2 values as estimates, sections 3 and 4 end rule and outcomes subject to `.108.9`, R32 to R35 (all R33 triggers), R36, R38, the after-save stale reply, and the screen-expiry behaviour. Keep NFR-8 as recorded. **TBR:** formats, wording and wire shapes of 6.3/6.4 and section 5, the 6.3 and 6.4.2 mechanisms, exact timer and delivery ordering, handling late non-result replies, naming the stale end after a first result, and the `Closed` result of O2. The separate `.163` engine design and any D, E, B or C design are outside this action. The 6.1 timings describe the current engine and are not target figures. Use the updated Beads acceptance for `.108.8` |
| Controlled text, not edited here | architecture §4.8 (GUI timeout exception for live and what-if; live limit to first result; grant values), §5.1 (analysis reply and stream), §5.5 (new code; five retries for this save replacing "retry once"; `Analyze` excluded); App SDD §4.12, §6 (incl. line 1265), mailbox rows (lines 930, 987), events list, DD-APP-11 step 4, DD-APP-12, and **SEQ-APP-04** (records `Allowed` before an asynchronous `set analysis_used`; must show a completed save, its failure branches, then `Allowed` and search); Store SDD 3.7.2 and 3.12 (new method); UI SDD error handling, 10 s client timeout and screen limit; CLI SDD exit-class table; SE requirements and RVTM; amendment and Decision Log entry for the CR-47 trace in 7.1 |

Rollback: before merge, drop the branch. Nothing stored depends on it.

### 7.1 Trace: CR-47 design condition (B12) amended by CR-53 (RR-09)

B12 is not rewritten. Record this in the CR-53 amendment and Decision Log.

| B12 place | Effect |
|---|---|
| §1 ("no new ... Store public method is proposed") and out-of-scope "Store API" | **Amended:** one method added beside the existing one (`.138` answer 6) |
| §2.3 IF-CR47-01, operation and versioning rows ("no public Store signature ... change") | **Amended:** the message carries action, deadline and permit (and the epoch of 6.4.2); one message per attempt; private unconfirmed error and new public code (item 12) |
| §2.3 retry row ("bound retries by existing App request policy") | **Met by the new policy** of item 13: `R_auto` and `D_grant`. "No retry on terminal state" met: Policy rechecked per attempt |
| §6, row `Store::set_analysis_used` "Reuse unchanged", and the scope conclusion | **Amended:** unchanged method kept, but this path uses the new one |
| §2.1, §2.2, §3 | **Preserved:** commit before acknowledgment before search; actor ordering against terminal work; unknown outcome is not rollback |
| §4 | CT-APP-AU-01, -04 and -05 must be run against the retry loop (all Not Run) |

## 8. Verification and measurement (all Not Run)

| Case | Setup | Pass |
|---|---|---|
| A1 | Mailbox owner never replies; short injected values | `GrantUnconfirmed` at deadline; no search, no `Allowed` |
| A2 | Full mailbox | `MailboxFull`; nothing delivered; no retry |
| A3 | Reply before, at and after the deadline | Ready reply wins at the instant; no later success. The same-instant part needs paused time: uses seam S2 (admitted) |
| A4 | Caller leaves before the write | No Store write |
| A5 | Hold the write past the deadline, release to commit and to fail, `Resign` queued | Journal and row agree: true/true, false/false. Needs seam S1 (admitted) |
| A6 | Second connection holds the write lock throughout | At most 6 attempts, each lock wait at most `A_wait` plus tolerance, gaps no less than `G_retry`, ends `StoreBusy` before `D_grant`; latch false; connection back at 5 s |
| A6b | Lock released during the sequence | Success on a later attempt; one search |
| A7 | Two concurrent requests for one game, write held | Never two grant messages outstanding |
| A8 | Terminal command during a gap | Next attempt is non-success; no write, no search |
| A9 | Lock held; non-ending moves during attempts and gaps; repeat with two concurrent requests and with a second live game | The actor handles a queued move before the next attempt (processing order only). All time rules, the 100 ms apply wait, the `k` rule and trial isolation are those of protocol M6 (8.1) |
| A9b | Hold the Store indefinitely | Caller gets unconfirmed; move shown still blocked. Needs seam S1 (admitted) |
| A10 | `chess-store`: new method against a held lock, then success, then error | Gives up near `lock_wait`; busy timeout 5 s again after the success and error returns. A panic is not covered by `with_busy`; the writer then reopens its connection, using its one restart `[OBS thread.rs:136-148]` (RR-16) |
| A11 | Protocol and front-ends present | Section 6.1 paths against the screen limit; for live the limit ends at the first result; a failure after it is shown. **Not possible on this branch** |
| A12 | Cancel input raised (Stopped), a move, and a game-ending command, in a gap and during an attempt | No further attempt, no search, result Stopped; a started write recorded. Stop, newer-request and last-screen **sources** and takeback: Not Run until built |
| A13 | `SessionRegistry` shutdown with two or more games mid-grant: attempt in flight, in a gap, waiting for the permit; a new request afterwards | O1 or O2 as applicable; no attempt sent and no save started once the signal has been seen; every loop ends; total time recorded against the 5 s server stop (RR-12) |
| A14 | Engine paths P1 to P5 with the real engine; restart and silent paths with a scripted spawner | Times recorded per path; restart-once and no restart in `prepare` confirmed |
| A15 | Gateway streaming form, engine held: progress first, final result first, failure before and after progress, stop before progress | Exactly one reply. When the first reply lacks the final result and starts a live stream, exactly one end follows. When the sole reply contains the final result or reports failure or stop before a first result, no stream end follows (section 6.3) |
| A16 | Release the lock close to the end of attempt 6, several offsets | Time from lock release through commit to the caller recorded (tests `R_reply`) |
| A17 | Deadline reached while waiting for the permit, with and without an earlier busy attempt | Results as section 3 |
| A18 | Two games: cancel a **queued** interactive request while another runs | The running search is not stopped |
| A19 | (RC-01) (a) first attempt reaches the actor with less than `A_min` + `R_reply` left; (b) the same after one busy answer; (c) permit or send wait leaves no room, nothing busy seen, before and at `D_grant`; (d) the same after a busy answer | (a), (c) `AnalysisGrantUnconfirmed`; (b), (d) `StoreBusy`. (a), (b): zero Store writes |
| A20 | (RC-04) Save call returns `Internal` (injected, and lost writer reply), on the first attempt and after a busy one; save returns `Unavailable`; the preceding read returns `Internal` | First cases `AnalysisGrantUnconfirmed`, no retry, zero searches; the last two keep their code. Injected cases need seam S1 |
| A21 | (OI-9) Hold the save; send a move; release to success | The move is applied before the grant reply; result Stopped; zero searches. Needs S1 |
| A22 | (RC-06) The engine factory fails; separately, the engine fails after an acknowledged grant | First: the mark call is never made, latch false, pre-save message class. Second: latch true, after-grant message class |
| A23 | (RC-07) Cancel input raised during a grant | The gateway call returns; exactly one `Denied` audit entry; no `Allowed` |
| A24 | (answer 3 and later decision 2) For each front-end with a screen limit, deliver its first live result after 25 s while waiting on the engine. Separately exercise expiry while the grant is still pending using controlled timing: the usual `D_grant` is about 10 s, so withhold the App reply in the test or inject a shorter screen deadline. Issue a fresh request after expiry | Sends stop, says analysis did not answer, warns that the game may be marked, and discards a late result for the expired request. A result for the fresh request remains eligible. Wording, timer-order ties and late non-result replies are TBR. Not Run: no front-end |
| A25 | (later decision 1) Save the analysis mark, hold the first result, then independently send a move, takeback, game end or last watching screen closure | Exactly one "stopped before a result" reply for each trigger. A later end indication for a request that already received a result belongs to R36. Not Run: stale-trigger sources and reply path to be built |

**Shutdown (RR-12).** Core shutdown sets the shutdown signal **before** it shuts down sessions, then waits for analysis tasks to end, then shuts down the engine pool (which already interrupts start and drain). `SessionRegistry::shutdown` visits games one after another `[OBS session.rs:259-270]`, and attempts already queued on the single writer thread still run in turn, so with several games mid-attempt the total can pass the 5 s server stop budget (for example four lock waits of 1.5 s) `[INF]`. No change to that is designed here; record it under `chess-a0r.3.118`.

The CR-58 amendment to PLAT-4 now specifies a 5 s stop target (EST, TBR-6) even with a stuck write, exit status 0, and a notice identifying unsaved games. M11 measures Core shutdown on the grant branch. D and E design work needs to trace the release obligation to PLAT-4 and PV-DB-31, including a write that never returns.

### 8.1 One measurement protocol (RR-08, RC-05): CR53-MP-01

The requirements draft (`.pm/CR-53-timeout-requirements.md`) holds protocol **CR53-MP-01** (M1 to M13, tolerance `J`). This document holds the design cases. A24 and A25 verify the follow-up behaviour after the relevant App, protocol and front-end work. They are outside the grant measurement build in section 8.2.

| MP-01 item | SA position (given on v0.5; v0.6 reports them entered, not re-read line by line) |
|---|---|
| M1, M2, M4, M5, M8 to M10, `J`, exit rule | Agree |
| M3 | **Change:** below the threshold, zero writes and a **not-attempted** attempt result; the operation result follows the end rule (A19), not "busy" |
| M6 | **Accepted** (both rules with `B`, `W`, and `k` x `A_wait`), **with trial isolation:** each trial starts with an empty apply backlog and no parked game; one measured move per trial; then release the lock and require `sync_backlog` to succeed and `parked_games` to be empty `[OBS chess-store store/d3.rs]` before the next trial. A trial that fails that check is reported, and the next starts from a fresh store. The analysis worker's writes are **not covered** (the worker is in separate uncommitted work): each can wait up to 5 s ahead of a move (FND-4WB-11, noted on `.146`) `[INF]` |
| M7 | Agree for the engine as built. Re-run on any engine-start design that is built (6.5) |
| M11 | **Accepted.** Stimulus is the wiring of 8.2; add the pass rule: no attempt sent and no save started once the shutdown signal has been seen. Server stop path only when built |
| M12 | **Accepted with change:** R32 and R33 are decided. In the build: cancel input, moves and game end (A12, A21). Stop, newer-request, takeback and last-screen sources: Not Run until built |
| M13 | **Accepted with additions:** A19 and A20 |

**Seams S1 and S2: admitted, test-only** (section 0). S1 is one failpoint on the new Store method, with `chess-app`'s `test-support` enabling `chess-store/test-support`; A5, A9b, A20 and A21 need it to hold, fail or lose the reply of that write. Whether the existing `FaultPlan` can do all three is `[UNV]`. S2 is tokio `test-util` as a development dependency; it reverses an earlier "not admitted" note `[OBS docs/engineering/step2-engine-evidence.md, EF-09 row]`. The software engineer classifies the change under the SWE gate.

**TBC-53-08** (`Closed` and other Store errors against item 12): sections 3 and 4. A delivered attempt without a reply, and any `Internal` from the save, is `AnalysisGrantUnconfirmed`; other typed errors keep their code (B12 section 3) without claiming that nothing was saved. `[INF]`: applies item 12; no new decision. **TBC-53-11:** answered by the end rule (RC-01).

**TBC-53-09** (older client): confirmed. A different `protocol_version` is refused at `hello` `[OBS architecture.md §5.6]`; no separate fallback.

**TBC-53-10** (force one restart with the real engine): through the existing `CHESS_STOCKFISH` override `[OBS locate.rs:44-56]`, point the test at a small executable script that on its first run never answers, and on its second run replaces itself with the real binary. It uses absolute paths (the child gets an empty environment `[OBS spawn.rs:66-75]`) and a marker file to tell the runs apart. This gives a failed start at the `uciok` wait; no product code changes. Not tried `[UNV]`.

### 8.2 Build notes for `chess-a0r.3.108.10` (work order input)

Branch only, no merge. `.108.12` (Store method, S1) comes first.

| # | Build | Detail |
|---|---|---|
| B-1 | Retry loop, permit, attempt result | Section 3, outside the actor, with adjustable durations |
| B-2 | **Core shutdown wired to the cancel input** | `chess-app` has no `Core` type yet `[OBS lib.rs]`; the core shutdown path today is `SessionRegistry::shutdown`, which visits sessions one by one `[OBS session.rs]`. The registry owns one shutdown signal (`tokio::sync::watch`, no new dependency), shared with every `SessionHandle` and session actor, including those created later. `SessionRegistry::shutdown` sets it **first**, before it sends any session a shutdown message. Grant loops watch it as their cancel input (reason Shutdown); the actor checks it before a save (C-5). A future `Core` shutdown must set it before shutting down sessions. "Nothing raises the input" is not acceptable |
| B-3 | Request cancel input | `mark_analysis_used` takes it; component tests raise it. The sources (`StopAnalysis`, newer request, last screen closing) belong to `AnalysisService` (`.3.13`) and are absent, as is takeback; `.108.11` states this |
| B-4 | Epoch | C-2, C-3, C-4, for the position changes and game end the actor handles today |
| B-5 | Error mapping | `Internal` from the save call becomes `GrantUnconfirmed`; logged |
| B-6 | Seams | S1, S2, test-only |
| B-7 | Cases | A1 to A10, A12 (built part), A13, A16, A17, A19 to A23 (A22: result classes only; no wire message yet). M1 to M6, M11, M13 and the buildable parts of M7, M8, M12. A5, A9b, A20, A21 depend on S1 |
| B-8 | Not in this build | Engine start changes (`.163`), section 6.3, wire formats, front-ends and screen expiry, options B, C, D, E (6.6), CLI exit class, `Core` and `AnalysisService`, any merge |

## 9. Residuals, open items and decisions

### 9.1 Open items

| ID | Item | Owner |
|---|---|---|
| OI-1 | Search and retry parts: section 6.4 (R32, R33). Finding record `chess-a0r.3.117`; closes only by test and review | App owner |
| OI-3 | **Restated (RR-07).** A move waits up to one attempt of its game: about 1.5 s of lock wait plus read and writer queue, and more with several games (OI-8). **State 2026-12-04:** options chosen (6.6); nothing accepted. **PLY-7 / TBD-30 is exposed:** the 2 s figure is the lease heartbeat period itself `[OBS requirements.md:1333]`, and the tick shares the actor loop `[OBS SDD-chess-app.md DD-APP-10]`. Detection can already take up to one period; an attempt in progress adds about 1.5 s plus read and queue. Worst case about 3.5 s or more, **outside 2 s** `[INF]` (tick not built). During a contended grant the actor is busy about 9 of 10 s, and the tick's own Store call may be busy under the same lock `[UNV]`. A hung Store call still blocks the game. No stall or breach is accepted by any approval. Carry into `chess-a0r.3.118` with the shutdown item of section 8 | SE, SA; acceptance is Brian's (DEC-4) |
| OI-8 | All games in a process share one writer thread. While several games have grant attempts queued, any move can wait behind all of them (about `k` x 1.5 s), in an attempt or in a gap `[INF]`. Recorded as `chess-a0r.3.146`. Brian: the G2 stands for the branch build; not accepted for release | SE, SA; Brian before merge; with `chess-a0r.3.118` |
| OI-9 | **New in v0.5:** a move queued behind a successful save could be overtaken by the search start. Rule proposed (C-4, A21). Unchecked; costs the grant reply the time of the queued messages, within `D_grant`. For `.108.9`; PM may record a finding | SA; reviewer |
| OI-5 | The live screen limit and expiry behaviour are recorded in section 6.2. Its release adequacy stays open until the separately gated `.163` design is built and measured (`.3.141`) | SA; Brian before merge |
| OI-6 | SE alignment: v0.5 applied the v0.4 items. The v0.5 design changes are in section 13 | SE |
| OI-7 | `cancel` can stop another request's interactive search (6.3). Recorded as `chess-a0r.3.145` | App owner |

### 9.2 Decision state

Option tables as put to Brian: v0.4 (Appendix B) and the requirements draft's availability section. Numbers: U-1 = DEC-1, U-3 = DEC-2, U-2 = DEC-4, U-4 = DEC-5 and DEC-6, U-7 = DEC-7.

| ID | Question | State (section 0) | Still open |
|---|---|---|---|
| DEC-1 (`.141`, U-1) | The 25 s limit against corrected engine times | **Answered "C":** change how the engine starts. Separate G2 on `.163` items 1 to 7 | Measure before deciding on the limit for release |
| DEC-2 (U-3, Q-B3) | Which events stop retrying and what happens before the first result | **Answered:** stop, ask again, move, takeback, game end and last screen closing stop retries. Later decision 1 gives move, takeback, game end and last watching screen closure the same single stopped reply after the mark is saved and before the first result | Naming the end indication for a stale stream that already returned a result |
| DEC-3 (U-6) | What happens when the screen limit expires on live analysis or what-if | **Answered:** at 25 s without a first result, send stop, say analysis did not answer and the game may be marked, and ignore any late result for that request | Wording, formats, timer-order ties and late non-result replies; build with the front-ends |
| DEC-4 (U-2, Q-B1) | Shared-writer waits, PLY-7 exposure, a hung save blocking the game | **Branch build:** the G2 stands. **Q-B1 "A":** measure; design D and E with "moves never wait"; C after measurement; not F. No stall accepted | Designs (B19); C; stuck disk; acceptance before merge |
| DEC-5 (U-4) | Wire shape of live reply, progress, end, failure after the reply, "stopped before a result" | Reply **rules** R35, R36 passed G2; "formats later" | **G2** at `.3.14` |
| DEC-6 (U-4) | CLI exit class for `AnalysisGrantUnconfirmed`; proposed class 3 | **Open** | **G3** with `.3.17` |
| DEC-7 (U-7) | Test seams | **Answered "A":** both, test-only | None |
| U-5 | 100 ms input feedback during the save | **Answered "A":** NFR-8 unchanged | None |
| Q-B2 | Closing: no new attempt; unanswered attempt unconfirmed | **Answered "A"** (R34, R38) | None |

If measurement shows fewer than 5 retries fit, or a starting figure must change, that returns to Brian with the numbers (TBR-53-01, -02).

## 10. Disposition of review items

### 10.1 Targeted re-check findings from v0.5

Proposed dispositions; a checker decides (`.108.9`). Sections 0, 6.3, 6.4 and 7 carry the decisions and scope changes in v0.6 and v0.7.

| Finding | Disposition in v0.5 | Where / what remains |
|---|---|---|
| RC-01 Major (`.108.13`) | **Applied** as ruled: private not-attempted result; one end rule for both the actor side and the caller side | 3, 4 (O10, O11), 8 (A19), M3. R17, R24, R30 text: section 13 (SE) |
| RC-04 Minor (`.108.13`) | **Applied:** every `Internal` from the save call is unconfirmed; `Internal` from the read keeps its code | 3, 4 (O7, O8), A20. R24, V53-14: SE |
| RC-02 Major (`.108.14`) | **Applied:** R32, R33, R34 separated with their own authority; shutdown wired in the build notes | 6.4.1, 8.2 B-2, A13, M11. `.108.10` work order must carry B-2 (PM) |
| RC-03 Major (`.108.14`) | **Applied:** carry list. R35, R36 behaviour now passed G2; shapes and ungated design stay TBR | 7 "Controlled edits may carry", 6.3 header |
| RC-05 Minor (`.108.15`) | **Applied:** A9 refers to M6; trial isolation; SA acceptance of M6, M11 to M13 recorded with conditions. Must be in the protocol before the first run | 8, 8.1; SE to enter (section 13) |
| RC-06 Minor (`.108.15`) | **Applied:** pre-save and after-grant engine failure messages separated | 5, A22, 6.5. Outcome table: SE |
| RC-07 Minor (`.108.15`) | **Applied as design:** one borrow for epoch and position (C-2); actor publishes epoch, tasks watch (C-3); gateway call not dropped during a grant, so the audit entry is made; "made stale" stated under 6.3, TBR against R35's words. Found while stating it: OI-9 | 6.3, 6.4.2, A23 |
| RC-08 Minor (`.108.15`) | **Applied:** requirements cited as v0.5; section 10 and 11 statements updated; OI-7 `.145`, OI-8 `.146`; DEC-4 uses U-2's question. Also corrected: the 6.1 context-lookup exclusion said "actor mailbox" | 6.1, 9, 10, 11 |

### 10.2 Earlier review items (state as v0.4 recorded them; the re-check of 2026-12-03 reports RR-01 to RR-05, RR-08, RR-09 as holding)

| Finding | v0.4 disposition |
|---|---|
| RR-01 Critical (`.141`) | **Applied, with one correction to the finding:** 6.1 restated per path from source; "9 s" and "17 s" withdrawn; 14 s is not the restart floor. Requirements alignment is SE's (OI-6). DEC-1 |
| RR-02 | Requirements text: SE. Design already bounds the **operation** (sections 2, 3) |
| RR-03 | Applied, option (a): `A_wait` is the save's lock wait (1.1, 2). R15 rewording: SE |
| RR-04 | Applied, design rows: status, section 1, section 2, 6.1 live row to first result, 6.2 retitled and open-choice text removed, gate row, A11, OI-5. Design gap closed on paper: 6.3 (reply completion, content, later failure, stop and preemption, task lifetime). Requirement rows: SE |
| RR-05 | Design side: confirmations, A-53-01, `R_reply`, `A_min`, permit and OI-1 owner state brought up to date (sections 1, 2, 3, 9.1). SE rules on the permit record (OI-6) |
| RR-06 | Rules separated (6.4); DEC-2 answered. Open until tested |
| RR-07 | Text applied (OI-3). DEC-4 answered for the branch only. Not accepted |
| RR-08 | CR53-MP-01 is the single protocol; SA positions in 8.1; seams admitted |
| RR-09 | Applied: 7.1; added to controlled-text list |
| RR-10 | Applied: permit-expiry result (3, 4, A17). SE: R24, V53-01 |
| RR-11 | Applied: gap "no less than"; pass on actor processing order; early exhaustion expected (2, A6, A9). SE: R16, R23, V53-05, -08 |
| RR-12 | Applied: shutdown order and case A13; residual recorded for `.118` |
| RR-13 | Applied: NFR-8 claim dropped (5) |
| RR-14 | Applied: outcome-to-wire table, old-client position, dispatcher exception (5) |
| RR-15 | Applied: "G3 not indicated" withdrawn; exit class is DEC-6; PM wording (7) |
| RR-16 | Applied: A10 reworded |
| CR53R-10 | Restated; **not closed** until re-checked |
| CR53R-11, -12 | Held as the re-review left them |
| CR53R-01, 02, 04, 05, 06, 08 | Held; 05 relies on the permit |
| CR53R-03, 09 | Open: starting values approved, not confirmed |
| CR53R-07 / OI-1 | Search part on `.13`; retry part 6.4 |

v0.2 escalations: ESC-1 settled (new code); ESC-2 superseded (starting values, measure); ESC-3 superseded (retry approved); ESC-4 now one outstanding message per game, SE to confirm; ESC-5 narrowed to OI-3.

## 11. Not analyzed and next step

Not analyzed or not run: builds, tests, timing, fault injection; commit-time I/O errors; machine sleep; writer-thread restart; the full availability trace; any front-end; real engine behaviour; whether the existing `FaultPlan` can serve S1; the analysis worker's writes; the database write-retry and health proposals (`.3.154` and the DB requirements draft), which may touch the same retry behaviour and are not approved here; CR-54 and CR-56 drafts; a line-by-line reconciliation with the requirements draft (records, protocol, outcome table, open items and decisions were read). No Review Board pass by this author. Confidence: **Medium** for the grant mechanism; **Medium** that the section 6.1 sums follow the source; **Low** for timing and for the unbuilt 6.3 and 6.4.2 design, including OI-9.

Not analyzed for v0.6: designs for B, C, D and E (not attempted); the requirements draft's concurrent revision; the changed `chess-app` source beyond the diff noted in the header.

Next: align the requirements revision with the latest behaviour decisions, then check both drafts (`.108.13` to `.108.15`, `.118`; then `.108.9`). Carry 8.2 into the `.108.10` work order. B19 removed the `.3.141` dependency from the controlled edits. `.3.141` remains open and still blocks G-4.

## 12. Change history

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-12-02 | First proposal (Appendix A, section 12). Reviewed: REWORK |
| 0.2 | 2026-12-02 | Correction round: no retry, new code recommended (Appendix A) |
| 0.3 | 2026-12-02 | Redesign for the approved contract: both confirmations recorded; per-attempt actor messages with a per-game permit; new Store method; shortened last attempt; outcome table; engine-wait reply and live shortfall. Reviewed: PASS WITH CONDITIONS, section 6 not accepted |
| 0.4 | 2026-12-03 | One correction round for CR53-SA-REV-02: engine times restated per path (9 s and 17 s withdrawn); 2026-12-03 answers; option A designed; cancel rule proposed; outcome-to-wire table; CR-47 trace; one measurement protocol; cases A12 to A18; PLY-7 restated; lost reply now unconfirmed; shared-writer limit (OI-8); CR53-MP-01 and TBC-53-08 to -10 answered; decisions DEC-1 to DEC-7. Re-checked: PASS WITH CONDITIONS (RC-01 to RC-08) |
| 0.5 | 2026-12-03 | Corrections for RC-01 to RC-08: end rule and not-attempted result; `Internal` from the save is unconfirmed; R32, R33, R34 separated; 2026-12-03 decisions recorded; carry list for controlled edits; shutdown wiring and build notes; epoch and cancel mechanism; OI-9; engine messages split; M6 isolation; engine-start dependencies; requirement-side change list (section 13). Not checked |
| 0.6 | 2026-12-04 | Timeout answers 1 to 5 applied: closing rule (R34, R38) decided; takeback, game end and last screen closing stop retries; screen expiry sends stop and says the game may be marked; NFR-8 unchanged; availability choices recorded, D and E not designed; cases A12 changed, A24 added; requirement changes 13.1. Not checked |
| 0.7 | 2026-12-04 | Records the after-save stale reply and screen-expiry follow-up decisions. A24 now checks the timeout message and late-result handling. A25 covers the four after-save stale triggers. Records the separate `.163` G2 and B19's scope update for the controlled edits. Independent review pending |

## 13. Changes needed in the requirements draft (for the systems engineer)

Proposed wording; the SE owns the records. Q-1 to Q-16 were written against requirements v0.5; the SE reports them applied in v0.6. Where 13.1 differs, 13.1 governs.

| # | Item | Change |
|---|---|---|
| Q-1 | Definitions | Add **not attempted:** the actor ends a delivered attempt without starting a Store write. It is neither a busy result nor an acknowledgment. **Further attempt permitted:** within `R_auto` and with room for `A_min` + `R_reply` in `D_grant` |
| Q-2 | R17 | "When at least one grant attempt of the operation has returned a busy result, every delivered attempt has returned a busy result or was not attempted, and no further attempt is permitted, the App shall return `StoreBusy`." Not applicable to an operation ended by stop (R35) or shutdown |
| Q-3 | R24 | "When a delivered grant attempt ends without a reply, when the analysis-mark save call returns `StoreError::Internal`, when `D_grant` ends or core shutdown begins while a delivered attempt is unanswered, or when no further attempt is permitted and no attempt of the operation has returned a busy result, the App shall return `AnalysisGrantUnconfirmed`." Same stop exclusion. Replaces "without the Store writer's reply" and "before any attempt has returned a result". SE may split it |
| Q-4 | R30, M3, V53-11 | R30 statement unchanged. Verification: below the threshold, zero writes and a not-attempted result; first attempt gives unconfirmed, after a busy result gives `StoreBusy`. Remove "a busy result" |
| Q-5 | V53-01, -05, -14 | Add the no-fit-before-`D_grant` cases and design case A19. V53-14: `Internal` from the save (lost reply or injected) is unconfirmed, no retry; `Unavailable` from the save and `Internal` from the preceding read keep their codes (A20). Replace "the typed error keeps its code" |
| Q-6 | Outcome table | Reply lost **or save returned `Internal`**: unconfirmed. Typed Store error: "other than `Internal` from the save". Add: no attempt possible and none busy: unconfirmed; core shutdown with a delivered attempt unanswered: unconfirmed. Split engine failure: before the save (no claim about the mark) and after an acknowledged grant (marked) (RC-06; case A22) |
| Q-7 | R32 | Not pending. Authority `.13` acceptance. Add that a move or takeback sent before the save call returned counts as during the save (OI-9; A21) |
| Q-8 | R33 | Remove "Pending U-3, not in force". Decided (decision 5, quoted in section 0) for stop, ask again and move; takeback, game leaving `InProgress`, last subscriber gone: TBR |
| Q-9 | R34 | State it apart from U-3. Authority: reviewed design only. Outcomes O1, O2. Verification: A13, M11 with the 8.2 B-2 wiring |
| Q-10 | R35, R36 | Status: behaviour passed G2 (quote decision 4); formats TBR (`.3.14`). Replace "design passed no gate" for the behaviour. "Made stale" is not in R35's words: add only as TBR. R36: a made-stale end is "stopped" (TBR) |
| Q-11 | CR-47 trace | The position epoch is now taken (U-3 answered); its mechanism TBR. IF-CR47-01 amendment also names the attempt result and the `Internal` rule |
| Q-12 | Protocol | M6: add trial isolation and the analysis-worker exclusion (8.1). M11: add wiring and pass rule. M12: R33 decided; built and Not Run parts. M13: add A19, A20. M7: note the `.163` dependency. Add cases for A21 and A23. All before the first run (RC-05) |
| Q-13 | Seams | Admitted (decision 3); remove "to be decided"; S1 also serves A20, A21 |
| Q-14 | Decisions and header | U-1 answered "C" (`.163`; G2 not given; R10 open); U-2 answered for the branch build (quote); U-3, U-7 answered; U-4 partly (R35, R36); U-5, U-6 open. Header "two things need Brian", relayed decisions and "not covered" sentence are out of date |
| Q-15 | Gaps and open items | OI-7 `.145`, OI-8 `.146`. TBC-53-11: answered by Q-1 to Q-4, for check. Coverage line: R33 in force |
| Q-16 | `.108.7` scope | Apply the carry list of section 7: TBR marks on formats, ungated design, the R33 extension, "made stale" under R35, and R34 unless Brian passes it |

### 13.1 Further changes from the 2026-12-04 answers (for the revision after v0.6)

| # | Item | Change |
|---|---|---|
| Q-17 | R34, R38 | Not TBR. Decided (answer 1). `Closed` when nothing is unanswered stays design |
| Q-18 | R33, R32 | Add takeback, game end, last screen watching closing (answer 2). Remove the Q-B3 TBR |
| Q-19 | R35, R39, R36 | R35 and R39 apply to their decided triggers during retries. Later decision 1 confirms the single R35 reply for the four named stale triggers after the mark is saved and before the first result (A25). The name of an end indication after a first result remains TBR |
| Q-20 | Screen expiry | When the screen limit expires with no first result, the front-end sends stop, says analysis did not answer, warns the game may be marked, and ignores late results for that request (answer 3 and later decision 2, A24). Exact wording, format, ordering ties and late non-result replies remain TBR. The what-if reading is design `[INF]` |
| Q-21 | NFR-8 / U-5 | No new requirement (answer 4) |
| Q-22 | Availability | Record answer 5 as in 6.6; M10 and M11 stay; no acceptance; D, E, B, C requirements follow their design (B19) |
| Q-23 | Carry list, M12, V53-15, -16 | Align with sections 7, 8.1 and A12 |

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

---

# Appendix B: v0.4 text replaced in v0.5 (history only; do not implement from this)

Quoted verbatim: sections 3, 4 (table), 6.4 and 9.2. The full v0.4 file had sha256 prefix `8c8fa114`.

> ## 3. Mechanism
>
> Design sketch, not compiled `[UNV]`.
>
> ```rust
> // chess-store: new public method; set_analysis_used stays unchanged.
> pub async fn set_analysis_used_within(&self, id: GameId, lock_wait: Duration)
>     -> Result<(), StoreError> {
>     self.write(move |conn| apply::with_busy(conn, lock_wait,
>         |conn| game::set_analysis_used(conn, id))).await
> }
>
> // chess-app, SessionHandle::mark_analysis_used (caller side, outside the actor)
> deadline = now + D_grant
> seen_busy = false
> loop (attempt 1..=1 + R_auto):
>     // `cancel` is the request's signal (section 6.4); it also ends on core shutdown
>     permit = grant_gate.lock_owned()          // bounded by deadline and cancel
>         on deadline: return if seen_busy { StoreBusy } else { GrantUnconfirmed }
>     if no attempt of at least A_min + R_reply fits: return as above
>     send MarkAnalysisUsed{action, epoch, deadline, permit, reply}  // 2 s mailbox limit, deadline, cancel
>     result = reply, or deadline, or cancel     // leaving drops the receiver
>     if the attempt was delivered and its reply is lost: return GrantUnconfirmed
>     if result is not StoreBusy: return it
>     seen_busy = true
>     if attempt == 1 + R_auto, or remaining - G_retry < A_min + R_reply: return StoreBusy
>     sleep(G_retry) or cancel                   // permit released; actor free
>
> // actor, one message = one attempt
> Policy check; epoch check (section 6.4); get_game (already marked => Ok(false))
> if reply.is_closed(): write nothing
> wait = min(A_wait, deadline - now - R_reply)
> if wait < A_min: reply StoreBusy, write nothing
> result = store.set_analysis_used_within(id, wait).await   // always awaited to the end
> reply result; drop permit
> ```
>
> | Point | Rule | Reason |
> |---|---|---|
> | One outstanding grant message per game | The gate lives on `SessionHandle` and is shared by its clones. The permit travels in the message and is dropped with it: after the attempt, when a send fails, or when the actor exits | Without it, concurrent analysis requests stack attempts and a move could wait several of them. With it, a move waits at most one attempt of that game |
> | Permit expiry | A caller that reaches the deadline while waiting for the permit has written nothing in that wait. It returns `StoreBusy` if one of its own attempts was busy, otherwise `AnalysisGrantUnconfirmed`: another request's save for this game is outstanding, so the game may be marked (RR-10) | The unconfirmed message speaks about the game, which stays true. SE: R24 must read "the mark is not confirmed for the game", not "for this request" |
> | Policy rechecked every attempt | The game may change in a gap; `Denied` ends the loop | Moves flow between attempts |
> | A started write is never cancelled | The actor keeps awaiting it. No timeout around the Store call inside the actor | A terminal command could otherwise write `GameEnd(false)` ahead of a pending write |
> | Wait computed in the actor | Mailbox delay is subtracted. Writer-queue delay is not; the caller deadline covers it | Keeps the Store interface to one duration |
> | `get_game` busy | Counts as a busy attempt: nothing written. It can take longer than `A_wait` | Same user meaning |
>
> ## 4. Outcomes
>
> | Situation | Result to caller | Latch | Retry |
> |---|---|---|---|
> | Save committed, or already marked | Success; then `Allowed` audit and search | true | |
> | Attempt returns `StoreBusy` | Next attempt | not written by that attempt | automatic |
> | All attempts busy, or no room for another | Existing `StoreBusy`, shown as "database busy"; manual retry | not written by this request | user |
> | Deadline passes with an attempt delivered and unanswered | `AnalysisGrantUnconfirmed` (private `GatewayError::GrantUnconfirmed`) | unknown | user |
> | Deadline passes with nothing of this request outstanding, after at least one of its attempts was busy (includes permit wait) | `StoreBusy` | not written by this request; another request may have marked it | user |
> | Deadline passes before anything of this request was delivered or answered (includes permit wait) | `AnalysisGrantUnconfirmed` | not written by this request; state for the game not claimed | user |
> | `MailboxFull` (never delivered) | `MailboxFull`; not a database busy signal | not written by this attempt | none |
> | `Denied`, or stale epoch | `Denied` / stopped (section 6.4) | not written by this attempt | none |
> | Stop, supersede or position change (section 6.4, **pending DEC-2**) | Stopped before a result; no further attempt, no search | a write already started may still commit | user |
> | Attempt delivered, then its reply is lost (actor gone), or the writer's reply is lost (`StoreError::Internal` `[OBS thread.rs:133-183]`) | `AnalysisGrantUnconfirmed` (**changed in v0.4**, TBC-53-08: item 12, outcome unknown) | unknown | user |
> | Never delivered because the actor is gone, or core shutdown before delivery | `Closed`; the loop ends; no further attempt | not written by this attempt | none |
> | A typed Store error answered by the attempt | Returned as is, as B12 section 3 requires; "not acknowledged" | commit state not claimed | none |
>
> ### 6.4 Stop and stale requests during the save (RR-06; **pending DEC-2**)
>
> Today nothing is registered until after the grant, so a stop finds nothing, and the retry loop of v0.3 had no cancel input. The server runs queries concurrently with commands `[OBS SDD-chess-server.md:339]`, so a stop can arrive in the middle of a grant.
>
> Proposed rule:
>
> 1. The cancel signal of 6.3 exists from the moment the request is accepted. It is raised by: `StopAnalysis`, a newer request for the game, the last subscriber detaching, core shutdown; and, through the actor, a move, a takeback or the game leaving `InProgress`.
> 2. Position changes are caught in mailbox order: the actor keeps an **epoch** that changes with each of them. Every grant message carries the epoch the request was planned on; a mismatch writes nothing and ends the loop. After the grant, a raised signal or changed epoch starts no search; the task watches the signal for the life of the search.
> 3. Once raised: **no further attempt and no search.** A write already started is awaited by the actor and may still mark the game. The caller returns at once and drops its reply receiver, so an attempt not yet at the write writes nothing.
> 4. Reply: "stopped before a result"; its text says the game may have been marked.
>
> "Starts no search" is already on `chess-a0r.3.13` acceptance (Brian item 16) `[OBS bd show]`. "Starts no further attempt" is **not** in any approved words. The `.108.10` build must give the loop the cancel input even if nothing raises it yet; `.108.11` states what is absent.
>
> ### 9.2 Decisions for Brian (beyond the G2; none is taken here)
>
> One list for both drafts. Requirements draft numbers: U-1 = DEC-1, U-3 = DEC-2, U-2 = DEC-4, U-4 = DEC-5 and DEC-6, its seam proposal S1/S2 = DEC-7. DEC-3 is new here. Its U-5 (100 ms input feedback during the save) is listed last.
>
> | ID | Question | Options and consequence | Recommendation | When |
> |---|---|---|---|---|
> | **DEC-1** (`.141`, U-1) | You approved about 25 s on "up to about 9 s engine worst case". That figure was wrong: with a full save, the live first result can take up to 23 s warm, 28 s with the pre-search wait, 38 s cold, 49 s with a restart (what-if 14, 19, 29, 40 s), and a busy engine adds more. What do you want? | **(a) Keep 25 s, no engine change.** Slow paths can end on screen while still working, with the game marked. **(b) Raise it.** About 30 s adds warm-with-pre-search for live (28) and, barely, cold what-if (29); 40 s also covers cold live (38) with no margin for what-if restart (40); about 55 s covers every bounded engine path, restart included. A truly stuck request then takes that long to be reported. No value covers a lane held by several searches. **(c) Change how the engine starts for analysis:** (c1) start and prepare the analysis engine in advance when a Training game goes live, with MultiPV 3 set at start: the normal case becomes warm with nothing to prepare (live 23 s fits), unless background work has changed MultiPV; cold and restart remain after a crash; the engine and its memory (hash 64 MB `ESTIMATE`, more in total `[UNV]`) are held even if analysis is never used, against "instances start lazily" (architecture §4.7); changes `chess-app` and `chess-engine`. (c2) start the engine when the request arrives, in parallel with the save: no idle memory; helps only when both are slow (live cold 28 s, still over). (c3) no restart for analysis: live restart 49 s becomes 38 s, but a single slow start then fails, and ENG-4 and §4.8 must change. **(d) App deadline that replies "failed" before the screen limit:** always an answer, but it gives up on working searches with the game marked, and departs from "wait for the engine" | **(a) for the branch only, and measure (A14) before fixing a figure.** If measured start or pre-search time uses a material part of the budget, take **(c1)** before merge in preference to raising the limit. Do not take (c3) or (d). Confidence **Low**: nothing is measured | Inform now; decide before merge |
> | **DEC-2** (U-3) | If you stop analysis, ask again, or move while the app is still retrying, should it stop retrying? | (a) yes: no further attempt, no search (6.4); a save already in progress may still mark the game. (b) let retries finish, only suppress the search: the game is more likely to be marked with nothing shown | **(a)**. Confidence Medium | Before merge |
> | **DEC-3** | When the screen limit does expire on live analysis or what-if, what happens? | (a) the front-end sends stop, and says "Analysis did not answer in time. This game may be marked as having used analysis. Try again."; late answers are ignored. (b) today's general "core not responding" and resubscribe, leaving the work running | **(a)**. Confidence Medium | Before the UI and CLI front-ends are built |
> | **DEC-4** (U-2) | While analysis retries, a move can wait about 1.5 s (more if analysis is being started in several games at once), and stopping a game voided by a reset elsewhere can take about 3.5 s or more against 2 s. A hung save blocks the game | (a) accept both; (b) change the design (for example move the lease tick or the save off the actor loop, or shorten `A_wait` and accept fewer or quicker attempts) | **Do not accept yet.** Decide after the `.118` trace gives the costs. No basis for a choice now | Before merge |
> | **DEC-5** (U-4) | Wire shape of the live first reply, progress, end, failure after the reply and "stopped before a result" | Designed with `.14` against 6.3 | Bring it as **G2** then | Before `.14` completes |
> | **DEC-6** (U-4) | CLI exit class for `AnalysisGrantUnconfirmed` | Proposed: class 3, beside the store errors | Bring it as **G3** with `.3.17` | Before that task |
> | **DEC-7** (S1, S2) | Test seams for A3, A5, A9b and the controlled-clock cases | (a) admit both as test-only: one failpoint on the new Store method enabled for `chess-app` tests, and tokio `test-util` as a development dependency; (b) failpoint only: the at-the-deadline cases stay Not Run; (c) neither: A5 and A9b also Not Run | **(a)**: A5 is the case that shows journal and Store agree, and without paused time the deadline cases depend on machine timing. Confidence Medium | Before `.108.12` starts |
> | **U-5** (optional, RR-13) | Should input feedback within 100 ms also be required during the up to about 10 s save? | (a) leave NFR-8 as it is; (b) add a requirement | **(a)** for now | No CR-53 deadline |
