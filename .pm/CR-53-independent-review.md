# CR-53 timeout design: independent review

**Artifact:** CR53-SA-REV-01 v1.0 · **Date:** 2026-12-02 · **Stance:** Review Board (fresh invocation; authored none of the inputs) · **Bead:** `chess-a0r.3.108.3`
**Subject:** `.pm/CR-53-timeout-architecture.md` v0.1, against `.pm/CR-53-timeout-requirements.md` v0.1, the CR-47 timeout reviews, `chess-19w.7` and source at `b01458c`.
**Skills:** none loaded through the Skill tool in this invocation. Lenses applied (concurrency and data, timing, interface, operability, simplicity) are `Not skill-guided`.
**Evidence:** `[OBS]` read, `[INF]` inferred, `[UNV]` unverified. Nothing was built, run or measured. No Mermaid.
**Authority:** This review passes no gate, accepts no risk, closes no finding and edits no code or controlled document.

## 1. Verdict

**REWORK before a G2 package.** One bounded correction round.

The core mechanism is sound: one caller-side deadline, a private unconfirmed result, no search without acknowledgment, and an actor that keeps awaiting a started write. Two supporting claims are wrong (CR53R-01, CR53R-02), and the package still has no deadline value (CR53R-03). `chess-19w.7` stays open.

| Severity | Count | IDs |
|---|---:|---|
| Critical | 0 | |
| Major | 3 | CR53R-01 to 03 |
| Minor | 5 | CR53R-04 to 08 |

## 2. Findings

### CR53R-01, Major (timing, simplicity): the retry cannot deliver its result under lock contention

- The design retries once after a definite `StoreBusy`, inside `D_grant` (§3), and puts `D_grant` below `10 s - P - T - M`, preferably above 5 s (§5).
- `BUSY_TIMEOUT` is 5 s per lock wait `[OBS open.rs:32]`. While another process holds the write lock, attempt 1 returns `Busy` at about 5 s. Attempt 2 would return at about 10 s, which is after any allowed `D_grant` `[INF]`.
- So persistent contention, the main source of `StoreBusy`, ends as "unconfirmed", never as `StoreBusy`. The retry helps only if the lock is freed between about 5 s and `D_grant`, or if `Busy` came back quickly.
- The §5 statement that a limit above 5 s lets one lock wait "end as the truthful `StoreBusy` before the cut-off" is false with the retry: that first `Busy` is consumed by the retry and never reaches the caller.
- The second write is queued or running when the deadline expires. If the lock is freed late, it commits and marks the game although no analysis ran. The `is_closed` checks do not stop a started write `[INF]`.
- The retry also roughly doubles the time the actor and the shared writer thread are occupied `[INF thread.rs:166-182, session.rs:441-466]`. Current source has no grant retry, so §6 "CR-53 neither causes nor fixes it" does not cover this added stall.
- Case A6 (`StoreBusy` once, twice) would pass with instant injected errors and miss all of this.

**To close:** either drop the grant retry and state the departure from architecture §5.5 ("transparent retry once in the core") in the G2 text, with SE confirming `R_auto` = 0 against B12 §2.3; or show timing values under which a second definite `StoreBusy` reaches the caller. Add a slow-`Busy` case.

### CR53R-02, Major (interface, operability): "a live game keeps playing" is not true while the write is pending

- §4 says the existing `StoreUnavailable` client rule "already fits: show, a live game keeps playing, user-initiated retry".
- After expiry the actor is still inside the Store await and processes nothing else for that game (§3, §6 "Actor stall"). A move, `Resign` or shutdown waits behind it. `make_move`, `resign` and `abort` have no reply deadline `[OBS session.rs]`. A GUI would reach its 10 s "core not responding" path `[INF]`.
- The §5.5 rule describes play continuing from the journal with a store backlog `[OBS architecture.md:1047]`. That is not this state. The UI SDD handling cited in §4 carries the same assumption.
- The proposed message says "Try again" and "quit and reopen". A retry queues behind the stalled write, and shutdown goes through the same mailbox. Neither step is shown to help `[INF]`.
- §7 lists a `cause` addition to §5.5 but not a change to that row's client behaviour or its "all-or-nothing" wording, which an unknown commit does not report truthfully.

**To close:** the G2 text must say that further actions on that game may wait until the pending write ends; revise the client rule and message for this cause; resolve OI-3 (section 5).

### CR53R-03, Major (timing, verification): no deadline value, so the finding cannot yet be closed or the contract verified

- The design is correct not to approve 8 s. But `chess-19w.7` requires a wait that is "conclusively bounded". CR53-R01, R09 and R10 have no pass threshold without a value.
- The smaller measurement in §5 has no sample count, decision rule or clock tolerance, and replaces the SE plan before SE has agreed. "The largest in-process write" is not identified; the writer thread is shared, so other work can sit ahead of the grant `[OBS thread.rs]`.
- The inequality is applied only to failed attempts. On success, a what-if has a 2 s search budget `[OBS App SDD DD-APP-12]`. If the `Analyze` reply carries that result `[UNV]`, `D_grant + 2 s + P + T` must also fit inside the 10 s GUI timeout.

**To close:** before G2, either measure with a predeclared protocol agreed by SE, or put a provisional `ESTIMATE` literal with a revisit trigger to Brian (ESC-2). Check the success path.

### Minor findings

| ID | Finding | To close |
|---|---|---|
| CR53R-04 | "Known not granted" (§3) and S6 overstate certainty. The writer returns `StoreError::Internal` when a job's reply is lost `[OBS thread.rs:182]`; an I/O error at commit may leave the outcome open `[UNV]`; an actor task that panics or is dropped during the write yields `Closed` while the queued job still runs `[INF]`. Safety holds: no acknowledgment, no search | Call these "not acknowledged"; claim "not committed" only where shown. Check message wording for those existing codes |
| CR53R-05 | "R06 is met by the actor and mailbox" and "answers `C_inflight`" are not shown. The mailbox bounds queued messages at 64; the number of senders waiting up to 2 s has no bound. Abandoned grants hold slots until dequeued, so repeated retries during a stall can cause `MailboxFull` for moves `[INF]` | SE decides whether `C_inflight` means one active write (met) or outstanding attempts (not met) |
| CR53R-06 | Encoding A is workable but not complete. No wire spelling exists for any `cause`; "unconfirmed" is an outcome, not a cause; every client must branch on it to avoid disk-fault handling. No client is built, so the cost saving over new code B is small, and B cannot be mistaken for `StoreUnavailable`. §4 also says the independent SA review warned against `StoreUnavailable{cause}`; that review names `StoreBusy` and `MailboxFull`. The warning is in the options paper | G2 shows the exact wire literal and compares A with B on client mistake risk. Correct the attribution |
| CR53R-07 | OI-1 is narrower than the gap. Any implicit stop during the grant wait (explicit stop, newer request, move or takeback, game leaving `InProgress`, last detach) finds no registered search `[OBS gateway.rs; App SDD DD-APP-12]`. A move queued behind the grant can be applied before a search on the old position starts `[INF]`. The acceptance text of `chess-a0r.3.13` does not mention this or live analysis | Name an owning task with this in its acceptance |
| CR53R-08 | A1 to A7 trace no case to CR53-R06 or R07. No case holds the Store indefinitely and records that moves stay blocked (V53-06), exercises the deadline-instant arbitration (V53-02), or covers S12 | Add cases or state why not |

### Observations

- One `is_closed` check, immediately before `set_analysis_used`, gives the safety benefit. The first check only avoids a Policy evaluation and a read.
- `ASM-CR53-1`, partly checked by inspection: the `LiveAnalysis` and `WhatIf` arms of `Policy::check` do not pass through the c-c `RespondDraw` check. Tests were not run.

## 3. Claims challenged and upheld

| Claim | Result |
|---|---|
| Reply wait unbounded; only send bounded at 2 s | Upheld `[OBS session.rs]` |
| A queued writer job runs after the waiter is gone | Upheld `[OBS thread.rs:166-182]` |
| Timeout polls the inner future before the timer; a cut-off `send` is not delivered | Upheld `[OBS tokio 1.54.1 source]`. The receiver is dropped with the timed-out future, so a late reply cannot become success `[INF]`. A reply sent just before that drop is discarded, which unknown-outcome semantics cover |
| Skipping abandoned grants is safe | Upheld. It cannot clear a latch or grant anything. It narrows late commits; it does not close the window, as the design says |
| Unknown-commit semantics: no search, no `Allowed`, no rollback claim, latch monotonic | Upheld. The gateway's non-`Denied` arm returns before `Allowed` `[OBS gateway.rs]`. A late commit can mark a game with no analysis shown; B12 §2.1 keeps the latch, and the message should keep saying so |
| Rejecting a timeout inside the actor around the Store call | Upheld. A terminal command could read `false` ahead of the queued write `[INF]` |
| S1 to S5, S7 to S9 | Consistent with source by inspection; not executed. S6 see CR53R-04; S10 see OI-2; S11 see CR53R-02 and 05 |
| Older client cannot receive the new value | Upheld for the documented same-build and `hello` rule `[OBS architecture §5.6]`; no protocol code exists |

## 4. Is there a simpler design?

Yes, for the retry.

| Variant | Content | Assessment |
|---|---|---|
| Proposed | Deadline, private variant, two checks, one retry | See CR53R-01 |
| **Simpler** | Deadline around today's send and receive, private variant, one check before the write, no retry | Meets CR53-R01 to R05 and R09 as drafted (`R_auto` = 0 is within "at most `R_auto`") `[INF]`. Returns the definite `StoreBusy` at about 5 s if `D_grant` is above that, starts no second late write, and shortens the stall. Needs SE agreement on B12 §2.3 and a recorded §5.5 exception. SE has noted that `R_auto` = 0 is not yet accepted |
| No check at all | Deadline and variant only | Meets the safety requirements but starts writes nobody waits for. The one check is worth its cost |
| Private mechanism now, wire later | G1 code, public mapping with the dispatcher | Smaller step, but B12 §2.3 wants an accurate public mapping or change control. The design's single G2 is preferable |

No variant here bounds actor availability or removes the need for a deadline value and a wire encoding.

## 5. Open items OI-1 to OI-4

| Item | Review disposition | Needed before G2 |
|---|---|---|
| OI-1 stop during grant wait | Confirmed; wider than stated (CR53R-07). Pre-existing, lengthened by nothing here. Can follow G2 | Owning task named |
| OI-2 R07 against post-game `WhatIf` | Confirmed: a finished game skips the grant and `WhatIf` is allowed `[OBS gateway.rs, policy.rs]`. R07 needs rewording by SE | Yes |
| OI-3 actor availability | Still open. The design's keyword search is not the trace TBR-53-03 asks for. At least TBD-30 applies for consideration: a front-end stops a reset-voided game within 2 s (EST) through the lease heartbeat `[OBS requirements.md:373]`, and the designed lease tick shares the actor loop `[OBS App SDD, session mailbox]`; today's 5 s busy wait already exceeds 2 s. Flag and clock-checkpoint ticks should not apply because Training is untimed (RULE-4). Shutdown and moves also wait | Yes: SE and SA trace; any acceptance of the stall is Brian's |
| OI-4 dispatcher, wire spelling, headless | Wire literal for this result cannot be deferred past G2; other causes and dispatcher mapping can follow in `.3.13`/`.3.14`. I found no headless analyze command in a keyword search of the CLI SDD | Literal yes; rest no |

## 6. Disposition of prior findings

| Prior item | Disposition | Basis |
|---|---|---|
| TREV-01, SE-TIME-02 (public contract) | **Partly resolved** | Code, message, consumers and old client proposed; CR53R-02, 06, OI-4 |
| TREV-02, SE-TIME-01, FND-TIME-SA-01 (budget) | **Open** | 8 s correctly not approved; CR53R-01, 03 |
| TREV-03 (schedules) | **Resolved as design, unverified** | §§3, 6; execution outstanding; CR53R-04, 08 |
| TREV-04, SE-TIME-04, FND-TIME-SA-03 (actor availability) | **Open** | OI-3, CR53R-02 |
| TREV-05, SE-TIME-03 (retry bound) | **Open** | Automatic bound defined but defective (CR53R-01); concurrency claim unproven (CR53R-05); SE confirmation pending |
| FND-TIME-SA-02 (truthful mapping) | **Partly resolved** | Not mislabelled as `StoreBusy` or `MailboxFull` for expiry; CR53R-02, 06 |
| TBR-53-01 / 02 / 03 / 04 / 05 | Open / open / open / partly / open | As above; IDs and configuration not assigned |
| `chess-19w.7` acceptance | **Not met** | No value, no code, no evidence |

## 7. Gate classification

| Question | Assessment |
|---|---|
| Public contract | **G2, Brian. Agreed.** New public meaning, architecture §4.8/§5.5, App SDD, client SDDs |
| Mechanism | G1 as a private change inside `chess-app` is defensible only if it follows existing §5.5. Dropping the grant retry is a departure and belongs in the G2 text. One combined G2 is right |
| G3 | **Not indicated `[INF]`:** no stored format, command or exit-code change. The meaning of the latch is unchanged. Confirm if `.3.13`/`.3.17` add a headless analysis path |
| Review effort R1, no ADR | Reasonable. The chosen encoding and any §5.5 exception should receive a decision-log entry when approved |

**Not analyzed or not run:** builds, tests, timing, fault injection, SQLite behaviour on commit-time I/O errors, machine sleep, Store thread recovery, any front-end, released binaries, the CR-54 drafts' interaction with this change.

**Next step:** SA corrects CR53R-01, 02 and the minor items; SE rules on `R_auto`, `C_inflight`, R07 and the OI-3 trace; then the value route (ESC-2) and the G2 package.

---

## Pass 2: re-check of design v0.2 (2026-12-02)

**Artifact:** CR53-SA-REV-01 v2.0 (pass 1 above is unchanged) · **Stance:** Review Board · **Subject:** `.pm/CR-53-timeout-architecture.md` v0.2 · **Round:** last; what remains goes to Brian.
**Evidence:** targeted reads of the design, source (`session.rs` and `gateway.rs` hashes unchanged), App, CLI and UI SDDs, architecture, requirements and bead `chess-a0r.3.13`. Nothing built, run or measured. Skills not loaded (`Not skill-guided`). No gate passed, no risk accepted.

### P2.1 Verdict

**READY WITH CONDITIONS for a G2 package** on the public contract (ESC-1) and the no-retry exception (ESC-3). **Not ready** to approve a deadline value as ESC-2 is written, to merge code, or to close `chess-19w.7`.

| # | Condition on the package | Owner |
|---|---|---|
| C1 | SE rules on ESC-3's precondition (B12 §2.3), ESC-4 and OI-2 | SE |
| C2 | Recast ESC-2 (CR53R-09). The package either proposes a candidate `ESTIMATE` for Brian, or states that the value is excluded, so no merge and `chess-19w.7` stays open | SA |
| C3 | Complete the OI-3 trace, or state in the package that it is incomplete and that approval accepts no stall | SE, SA |
| C4 | Record the OI-1 acceptance text on an owning task | PM |
| C5 | Carry CR53R-10 to 12 into the package as corrections | SA |

### P2.2 Pass-1 findings

| Finding | State | Basis |
|---|---|---|
| CR53R-01 Major, retry | **Closed** in design. Departure from §5.5 **needs human decision** (ESC-3) | Retry removed (§§1, 3, 3.1); false lower-limit claim withdrawn; case A6 covers slow `Busy` |
| CR53R-02 Major, live-play claim | **Closed** as to the false claims. Actor stall **open** (OI-3, ESC-5) | §§4.1, 4.2, 6 state the waiting actions; "quit and reopen" withdrawn. For OI-3: `SessionRegistry::shutdown` awaits games one after another, so one stalled game also delays suspension of the others `[OBS session.rs:259-270]` |
| CR53R-03 Major, no value | **Open; needs human decision** (ESC-2) | Success path and protocol added. No value, writer job not identified, and see CR53R-09 |
| CR53R-04 certainty | **Closed**; residue in CR53R-11 | §3, S6, §4.2 |
| CR53R-05 `C_inflight` | **Closed** (claim withdrawn). Meaning awaits SE (ESC-4) | §3, A7 |
| CR53R-06 encoding, attribution | **Closed**. Choice **needs human decision** (ESC-1) | Both literals, comparison, corrected attribution. UT-CLI-08 row rule confirmed `[OBS SDD-chess-cli.md:405]` |
| CR53R-07 OI-1 | **Open** (PM action) | Scope and proposed text are right; `chess-a0r.3.13` acceptance still lacks them `[OBS]` |
| CR53R-08 cases | **Closed** as design; all Not Run | A1 to A10 trace R01 to R10; S12 omission stated |

### P2.3 New findings

| ID | Severity | Finding | To close |
|---|---|---|---|
| CR53R-09 | **Major** | ESC-2's recommended route (a) cannot finish before G2. Its decision rule needs a measured transport time `T`, and no protocol, server or Tauri code exists `[OBS]`; the measurement also needs the mechanism built. Route (b) offers Brian no number or range. The reply-shape question is bundled into the same item without its own options and consequences | Split into value and reply shape. Say when (a) can run and what is blocked until then. Give (b) a candidate and its consequence, or drop it |
| CR53R-10 | Minor | The "worst case" success rows are not worst cases. The App SDD allows a search to run to its limit plus 2 s before a kill `[OBS SDD-chess-app.md §4.12]`, and lane waits are omitted. The real room for `D_grant` is smaller if the reply waits for the search. This supports not waiting | Relabel or recompute |
| CR53R-11 | Minor | §3 lists every `Store(_)`, including `Busy`, as "commit state not claimed", while §3.1 and A6 rest on `Busy` meaning "busy, not written", which source supports for a lock timeout `[INF]` | State whether `StoreBusy` from a grant is a definite non-commit |
| CR53R-12 | Minor | The controlled-text list omits App SDD SEQ-APP-04, which records `Allowed` before an asynchronous `set analysis_used` `[OBS SDD-chess-app.md:576-600]`. That contradicts the grant contract | Add it to §7 |

### P2.4 Are ESC-1 to ESC-5 well-formed decisions for Brian?

| ID | Well-formed? | Comment |
|---|---|---|
| ESC-1 encoding | **Yes** | Two real options with literals, costs and a recommendation (B). I find B reasonable |
| ESC-2 deadline value | **No** | CR53R-09. The recommendation not to wait for the search is sound in direction but belongs in its own item |
| ESC-3 no retry | **Yes, once SE has ruled** | Options and recommendation (1) are clear and I support it. The user consequence should be stated: a busy store is shown at once and the user retries. Option 2 joins two different changes |
| ESC-4 `C_inflight` | **Not for Brian** | Correctly owned by SE, with options and a recommendation. Goes to Brian only if SE changes a controlled requirement or disagrees |
| ESC-5 actor stall | **Not yet** | The recommended option is a prerequisite step, not a choice. Option 2 has no cost or consequence. Present it after the trace; accepting the stall remains Brian's alone |

**Not analyzed in this pass:** execution of any case, a full availability trace, SQLite commit-time errors, any front-end, interaction with the CR-54 drafts.

**Next step:** meet C1 to C5, then take ESC-1 and ESC-3, with the recast ESC-2, to Brian at G2.
