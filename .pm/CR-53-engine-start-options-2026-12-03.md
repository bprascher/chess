# CR-53: analysis engine start, design delta

**Artifact:** CR53-SA-OPT-01 **v0.2** (file name kept) · **Date:** 2026-12-03 · **Owner:** system-architect · **Stance:** Architect · **Beads:** `chess-a0r.3.163`, `.3.164` (review minors), finding `.3.141`
**Status:** Draft, ready for an independent check and then Brian's **G2**. v0.1 was reviewed (`.pm/REVIEW-2026-12-04-CR56v2-ENGINESTART.md` section 2, approve with conditions); **v0.2 is not reviewed**. Nothing is approved. No approved figure is changed. No baselined document, code, Cargo file or git state changed.
**Skills:** architecture-governance. Other parts `Not skill-guided`. No Mermaid.
**Evidence:** `[OBS]` read, `[INF]` inferred, `[UNV]` unverified. Source sha256 prefixes: `driver.rs` `e6a39f03`, `config.rs` `9c40f2e9`, `pool.rs` `0b1eac7b`, `arbiter.rs` `babeb981`, `plan.rs` `9e97062b`, `gateway.rs` `2e15829d`. **Nothing was built, run or measured. Every time is a sum of configured timers, not a measurement.**

## 1. Direction from Brian (2026-12-03, relayed; recorded on `chess-a0r.3.163`)

Direction only. The G2 on this design is not given.

| # | Direction | Note |
|---|---|---|
| U1 | Start the analysis engine alongside the analysis-mark save; nothing is analyzed until the save is confirmed; one start try for the request, with a quiet restart afterwards. Computer opponents keep two tries | |
| U2 | Change the number of analysis lines without waiting for the engine, and keep engine memory between analyses, **only if a test with the real engine shows it is safe**; otherwise keep the waits | |
| U3 | Also start the analysis engine as soon as a Training game begins | Against the v0.1 recommendation ("not yet"). Uses memory even if analysis is never asked for; lowers the usual first wait, not the worst case |
| U4 | Accept that analysis can sometimes take more than 25 s while building; decide before merge with measurements | R10 of the requirements stays open; `.3.141` stays open |

## 2. Design

### 2.1 Source facts the design rests on `[OBS]`

| Fact | Source |
|---|---|
| No process starts until the first search or `warm()`; `chess-app` never calls `warm()` | `driver.rs:139-141, 188-196` |
| Each readiness wait is 5 s; a start that times out on a wait is restarted once | `driver.rs:494-520, 537-550` |
| A changed `MultiPV` or `ucinewgame` is followed by an `isready` wait of up to 5 s | `driver.rs:646-692` |
| `warm()` bypasses the interactive/background lane; during a search it answers success at once; during a start or a drain it waits in the command queue | `pool.rs:187-191; driver.rs:366-376, 779-786, 812-814` |
| A failed start is not remembered: the next queued command starts again | `driver.rs:522-535` |
| Dropping a `warm()` call does not stop the start; only shutdown interrupts it | `driver.rs:90-137, 366-376` |
| `EnginePool::shutdown` sets no closed flag; later `analysis()` or `computer_side()` calls create new instances | `pool.rs` |
| The pool can release computer instances only; the analysis instance lives until shutdown | `pool.rs release_game, shutdown` |
| `AnalysisService` and `AnalysisWorker` code does not exist yet | `chess-app/src` listing |

### 2.2 Engine changes (`chess-engine`)

| ID | Change | Rule |
|---|---|---|
| E-1 | One start try on the analysis instance | The number of start tries follows the instance profile: analysis 1, computer 2 (unchanged). Applies to every analysis-instance start: early, request, background, version accessor, idle restart. Reason for including the early start: a request that joins a two-try start would again wait up to 22 s |
| E-2 | One start, one result (analysis instance) | When a start fails, every `warm` or search command **already queued** at that moment gets that failure without a new start. `Info` is answered, `Stop` ignored, a queued `Shutdown` is honoured and never consumed. Commands sent later start afresh |
| E-3 | No readiness wait for a line-count change (**conditional on test T-E3**) | Analysis instance only: a `MultiPV` change is sent without `isready`. A request with `new_game` keeps its barrier; the app never sets it for analysis or background evaluation (A-6) |
| E-4 | Closed pool | `EnginePool::shutdown` sets one closed flag before it takes any instance. `analysis()` and `computer_side()` check it under their creation locks and return `Closed` |

### 2.3 App changes (`chess-app`)

| ID | Change | Rule |
|---|---|---|
| A-1 | Start seam | The gateway's engine factory gains a "warm the analysis instance" operation. The gateway stays the only path to the engine |
| A-2 | Start alongside the save | After the policy check passes for an analysis request that needs the mark, the gateway begins the warm and the grant together. It sends a search only after **both** succeed. The warm does not count against or extend `D_grant` |
| A-3 | Shared result | If the warm fails, no search is sent. The grant still completes by its own rules; then the reply is the grant's failure if it failed, otherwise `EngineUnavailable{cause}`. A started write is never cancelled. The game can be marked with nothing shown, as today |
| A-4 | Quiet restart | When an interactive analysis request fails with **handshake timeout**, the gateway makes one further warm in the background. At most one at a time; its own failure triggers nothing; no restart for a missing or wrong binary, spawn failure, crash or search timeout. A retry sent while it runs shares its result, including failure. A later success is not guaranteed. Background and early starts never trigger it |
| A-5 | Early start | Section 2.4 |
| A-6 | No `ucinewgame` on the analysis instance (**conditional on T-E3**) | Interactive and background requests set `new_game = false`. Otherwise a background preparation, which `stop` cannot interrupt, can hold the lane for up to 6 s |

Requests for finished games need no mark; they warm and search as above with nothing to wait for.

### 2.4 Early start when a Training game begins (U3)

| Topic | Rule |
|---|---|
| Trigger | The first front-end attach to a live session whose game is **Training**, unfinished and not suspended, with **at least one human side**. Covers a new game (standard or custom start) and a resumed game. Once per session. "First attach" rather than session creation, so the first snapshot is sent before any engine work |
| Never | Strict games; computer against computer; a game opened only to resign or abort (held); finished games; `Core::open` and recovery |
| Why not the analysis policy check | At game begin it may be the computer's turn, where analysis is refused. The predicate uses the same context (mode, state, player kinds) `[OBS policy.rs GameContext]` in `chess-app`; no `chess-domain` change `[INF]`. If no context can be produced, nothing starts |
| What it does | One warm. No `position`, no `go`, no analysis mark, no `Allowed` audit entry. One diagnostic log line (NFR-10) |
| Blocking | A detached task tracked by `Core`. Neither the session actor, the attach reply nor `Core::open` waits for it |
| Already running | No effect (worker, earlier game or earlier request). A process that has exited is restarted |
| Failure | Logged only: no message, game event, retry or quiet restart. Play is unaffected. The next analysis request starts the engine itself, and shows any failure |
| Process dies later | Not watched. The next analysis request, or the next Training game's early start, restarts it |
| Lifetime | Stays until the app closes. No release when the game ends: post-game analysis and the background worker use the same instance straight afterwards, and today the instance is never released once created. A release rule is not designed |
| Cost | One more process per app process, also when analysis is never used; up to three app processes (R-12 of the engine SDD). `Hash` 64 MB, `Threads` 2 (`ESTIMATE`). Resident memory, idle CPU, and contention with the computer opponent's first search are `[UNV]`. Memory ceiling is only a Should (CR-7.4) |
| NFR-1 | Nothing waits for it, but in `chess play` into a Training game the spawn can overlap the first frame. Architecture §6.1 "the first frame is drawn before the engine starts" and §4.7 "instances start lazily" must be amended. Measure (T-E9) |
| ANA-1 "first result within 1 s" (`EST`) | In the usual case the start is already done. Not shown |

### 2.5 AnalysisWorker (App SDD §11.9) and shutdown

| §11.9 item | Effect |
|---|---|
| C3 heartbeat | Unchanged; it already continues while the worker waits for the engine, a start included |
| C4 `BackgroundAnalysis`, background lane | Unchanged. Early start and worker share one instance; whichever comes second finds it started or shares the start |
| C6 readiness | Unchanged: readiness does not contact the engine. The early start is separate and never gates `Core Ready` |
| Ruling 2, version accessor | Unchanged in meaning; its start now has one try and shares results (E-1, E-2) |
| DD-APP-13 engine failure | **New rule:** a handshake timeout is retried with the worker's backoff and marks the job `failed` only on a second one in a row for that job. Without this, E-1 would let a single slow start leave a game unevaluated until the next app start. Counted in memory; no stored change |
| C7 / `.3.12.6` shutdown | Order below |

**Shutdown order** (replaces v0.1, which said to join a detached start first; that could wait about 11 s, past the 5 s server stop budget):

1. Close admission: no new early start or quiet restart.
2. Raise analysis cancel signals; waiting callers drop their warm.
3. Stop and join the worker (it drops its engine request at once, C7).
4. Abandon the early-start and quiet-restart tasks **without waiting for the start**.
5. Suspend sessions as today (IFP-APP-05).
6. `EnginePool::shutdown`: set the closed flag, interrupt any start, quit or kill and reap.

The engine part of step 6 is bounded by the 1 s shutdown allowances `[INF]`. The shared-writer residual (`.3.118`) and the 5 s total are not checked here.

### 2.6 Marking before searching

A start is `uci`, option settings and `isready`; it carries no game data. **No search and no `Allowed` audit entry before the mark is confirmed.** Every start goes through the gateway after a mode and state check, so a Strict game causes none. Reading the ANA-1 spy test ("the engine is never queried for an in-progress Strict game") as unaffected by an early start for a Training game is `[INF]`; SE to confirm. Stop or supersede during a start: the caller leaves, the start finishes on its own, no search.

## 3. Time against 25 s `[INF]`

Full 10 s save, measured from before its first step; engine lane free. "WI" is what-if success / failure. "Live" is first result or failure. **Bold** exceeds 25 s.

| Path | If T-E3 passes | If T-E3 fails (fallback, 3.2) | Today |
|---|---|---|---|
| P1 engine running, ready | WI 14/15 · Live 23 | WI 14/15 · Live 23 | WI 14/15 · Live 23 |
| P2 running, lines or new game to set | same as P1 | WI 19/20 (prepare fails 16) · Live **28** | WI 19/20 · Live **28** |
| P3 not running, start succeeds | WI 14/15 · Live 23 | WI 14/15 · Live 23 (3 lines set at start) | WI **29/30** · Live **38** |
| P4 start does not answer in time | no success; failure at 11 | no success; failure at 11 | WI **40/41** (both fail **32**) · Live **49** |

A request that joins an early start or a quiet restart waits for what remains of it, alongside the save, so the figures are no worse. The early start changes no row.

### 3.1 Paths that can still exceed 25 s

| ID | Path | Latest time | Possible later fix (not designed) |
|---|---|---|---|
| R1 | Another game's interactive analysis holds the shared engine | One healthy live search ahead: live **33**, what-if 24/25. A silent one (up to 13 s): live about **36**, what-if about 27/28. Several have no bound | Second analysis engine; cross-game preemption; another screen rule while queued |
| R2 | The engine dies after a successful warm and before the search (during the save); the search restarts it in series | what-if 24/25; live **33** (failed restart: 21) | Fail in that window instead of restarting |
| R3a | A background evaluation ignores `stop`, is killed, and the engine must start again | live about **37**; what-if about **28** | Record only; compound fault |
| R3b | A newer request for the **same** game, engine free of others, whose superseded search ignores `stop`: drain 2 s plus reap 1 s, then a start | live **26**; what-if 17/18. Needs the old request cancelled when the new one is accepted (DEC-2); otherwise it behaves as R1 | Record only |
| R4 | In no row: context lookup before the grant, process spawn, writes to an engine that stopped reading (up to 5 s each), scheduling, front-end, transport, display, machine sleep | unknown; live has 2 s of margin | Measure (T-E6) |

**25 s does not hold on every path.** It holds on paper for P1 to P4 with the engine free, if T-E3 passes; if it fails, P2 does not.

### 3.2 Fallback if T-E3 fails (U2 "otherwise keep the waits")

- Drop E-3 and A-6. Keep the `isready` wait after a line-count change; whether analysis sends `ucinewgame` returns to the App design.
- **Proposed addition:** set 3 lines when the analysis engine starts, so the usual first request needs no change. P2 live 28 remains after a different N, after background work with another line count, or on a new game.
- Everything else (E-1, E-2, E-4, A-1 to A-5, early start) stands.

**"Safe" for T-E3 (proposed, to be approved):** with the real pinned engine, for every ordered change among 1, 2, 3, 4, 5 lines followed at once by `go`, over at least 100 runs per change (`ESTIMATE`) and with other-game positions analyzed in between: the line count is `min(N, legal moves)`, every line is legal, and there is no failure or hang. Differences between repeated analyses of one position are reported to Brian; they do not by themselves fail the test.

## 4. Tests (all Not Run; extends protocol M7)

| ID | Test | Covers |
|---|---|---|
| T-1 | Scripted engine: silent, `uciok` late, `readyok` late. Analysis: one try. Computer: two | E-1 |
| T-2 | Several warms and searches queued on a failing start: one spawn, one shared failure; a queued shutdown still completes; a later command starts afresh | E-2 |
| T-3 | After `shutdown` begins, `analysis()` and `computer_side()` return `Closed`, including under concurrent calls; no process left | E-4 |
| T-4 | Spy: no `position` or `go` before a confirmed mark, for success, busy, unconfirmed, denied and stopped grants; engine failure before and after the save ends | A-2, A-3 |
| T-5 | Quiet restart: once after a request's handshake timeout; none for other causes, after early or background failures, or after its own failure; retry during it shares the result | A-4 |
| T-6 | Early start: on for Training with a human (new, custom start, resumed, human to move or not); off for Strict, computer-computer, held, finished, no context; once per session; sends no `position` or `go`; audit and mark unchanged | 2.4 |
| T-7 | Early start failure: nothing shown, play continues, next request starts and reports | 2.4 |
| T-8 | Hung start never delays attach, a move, `Core::open` or a session command | 2.4 |
| T-9 | Shutdown during early start, quiet restart, worker version accessor and a request: total time recorded, no process left | 2.5 |
| T-10 | Worker: one handshake timeout is retried; second in a row marks the job failed | 2.5 |
| T-E1 | Real engine: spawn to `uciok` to `readyok`; cold, warm cache, first run after reboot or install; **how often one wait exceeds 5 s** (what E-1 gives up) | U1 |
| T-E2 | Live and what-if first result from request: engine running, not running, fully contended save in parallel | 25 s, ANA-1 1 s |
| T-E3 | The safety test of 3.2 | U2 |
| T-E6 | Lookup, spawn, dispatch-to-display overhead against the 2 s margin | R4 |
| T-E7 | Lane held by another live search, background work, background ignoring `stop`, same-game superseded search ignoring `stop` | R1, R3 |
| T-E9 | Resident memory and idle CPU of a started analysis engine; NFR-1 with `chess play` into Training; computer's first move time with the early start running | 2.4 |

Measured maxima are not a worst-case proof. Intel Macs: not run.

## 5. Estimate

`ESTIMATE`, evidence level opinion; effort, not calendar time.

| Work | Effort |
|---|---|
| `chess-engine`: E-1 to E-4 with T-1 to T-3 | 2 to 3 days |
| `chess-app`: A-1 to A-4, A-6 with T-4, T-5 | 1.5 to 2.5 days |
| Early start, worker retry rule, shutdown with T-6 to T-10 | 1.5 to 2.5 days |
| Real-engine tests T-E1, T-E3, T-E9 | 1 day |
| Controlled text and independent reviews | 1 to 2 days |
| **Total** | **7 to 11 days** |

T-E2, T-E6 and T-E7 need the request path and front-ends and are not included. A-2 to A-5 build on the grant work (`.3.108.10`) and `AnalysisService` (`.3.13`); the worker rule on `.3.95.2`; shutdown on `.3.12.6`. E-1 to E-4 and T-E3 can go first, and T-E3 should, because it picks the branch of section 3. Confidence **Low**.

## 6. Gate, controlled text and note for the systems engineer

**Gate G2** (`chess-engine` and `chess-app`; engine behaviour and the gateway's engine seam; architecture §4.7, §4.8, §6.1). **Brian Prascher** decides. G3 not indicated: no stored format, public command or exit code. Review tier R1 (`ESTIMATE` score 6: blast 2, reversibility 1, novelty 1, cost 1, coupling 1). Rollback before merge: drop the branch; nothing stored depends on it.

**Does dropping the analysis restart need a requirement note?** (architect's reading; SE decides)

| Item | Answer |
|---|---|
| ENG-4 statement and verification | **No change.** Neither mentions a restart `[OBS requirements.md ENG-4]`; one try reports the failure sooner. The review upheld this |
| Functional decomposition F-3.7 "restart once" | **Note needed** (SE-owned). The Amendment 7 note reads it for in-flight and idle failures, not for a start that does not answer. Proposed: "a start that does not answer is tried twice for computer Players and once for analysis, which may start one further time in the background" |
| F-3.1 "start it lazily ... kill and restart it on timeout" `[OBS functional_decomp.md]` | **Note needed:** the analysis engine also starts when a Training game begins; restart as above |
| CR-53 requirements draft | Update the engine-time table, `E_reply`, R10 (stays open) and M7; add records for early start and quiet restart if SE wants them verifiable |
| ANA-1 | No change proposed; confirm the reading in 2.6 |
| Decision Log | Record U1 to U4 with the amendment |

**Text to change later (not edited here):** architecture §4.7 (lazy start, analysis restart), §4.8 (handshake row), §6.1 (first frame); engine SDD §3.10 (start tries, shared result, prepare, pool closed flag), error table, state diagram, DD-EN-004/007, CT-EN-010..017 and 030..034; app SDD DD-APP-10/11 (early start, seam, order against the grant), DD-APP-13 (retry rule, no `ucinewgame`), IFP-APP-05 and §11.9 C7; CR53 design section 6; RELEASE_NOTES.

## 7. G2 approval list

To be put after the independent check. Each is a yes or no. Items 1, 4 and 6 follow your direction of 2026-12-03; items 2, 3 and 7 contain details you have not yet seen.

1. **Start while saving.** When you ask for analysis, the app starts the engine while it saves the "analysis used" mark. Nothing is analyzed until the save is confirmed. If the start fails, you are told, and the game may still be marked.
2. **One try for the analysis engine.** The analysis engine gets one start try, including the early and background starts; a failure is reported after about 11 seconds at most. If it failed because the engine did not answer, the app tries once more quietly; your retry may still fail. Computer opponents keep two tries. Background evaluation of finished games retries before it gives up.
3. **Skipping a wait, only if proven safe.** If the real-engine test in section 3.2 passes as defined there, the app changes the number of analysis lines without waiting and keeps the engine's memory between analyses. If it fails, the waits stay, the engine starts set to 3 lines, and some ordinary requests can take up to about 28 seconds.
4. **Start when a Training game begins.** For a Training game with a human player, new or resumed, the app starts the analysis engine in the background when the game is first shown. It stays running until you close the app and uses memory even if you never ask for analysis. If this early start fails you see nothing until you ask for analysis. Strict games and computer-against-computer games do not start it.
5. **Clean closing.** Once the app is closing, no new engine can be started, and an engine that is still starting is stopped instead of waited for.
6. **Known slow cases while building.** Analysis can still take more than 25 seconds, mainly when another game is using the analysis engine, and in some engine faults (section 3.1). Accepted for the build only; you decide again before merge, with measurements. This approval is not a merge approval.
7. **Document changes.** The architecture and design documents are amended as listed in section 6, including the statement that engines start only when first needed.

Not part of this approval: what the screen says when the 25 s limit expires (DEC-3), and whether a newer request stops retries of the older one (DEC-2). R3b assumes DEC-2 "yes".

## 8. Disposition of review findings (`.3.164`)

| ID | Disposition |
|---|---|
| ES-01 | Added as R3b |
| ES-02 | Silent search ahead added to R1 |
| ES-03 | V1b/P3 corrected in Appendix A |
| ES-04 | E-4: one flag for both creation paths, under the creation locks |
| ES-05 | A-4: handshake timeout only; retry may fail with the background start |
| Review 2.3 conditions | T-E3 gates E-3 and A-6; E-2 is not optional; T-E1 reports single waits over 5 s |

## 9. Not analyzed

Builds, tests, timing; real engine behaviour; memory and energy use; front-ends and protocol; a second analysis instance or cross-game preemption; releasing an idle analysis engine; post-game on-demand request lengths beyond the what-if case; machine sleep with a running engine; the database retry proposal (`.3.154`) and CR-54/CR-56 drafts; no Review Board pass by this author.

---

# Appendix A: options considered (history; v0.1, superseded, do not implement from this)

| ID | Variant | Outcome |
|---|---|---|
| V1 | Start in advance (a: plain; b: also set 3 lines) | Chosen as the early start (U3); 3 lines at start only in the fallback |
| V2 | Start alongside the save (a: plain; b: set 3 lines) | Chosen (U1) |
| V3 / V3m | No in-request restart for analysis / move it to the background | V3m chosen (U1) |
| Vp | No readiness wait for a line change; never `ucinewgame` | Chosen if T-E3 passes (U2) |
| K1 / K2 / K3 | V1b+V2 / V2+Vp+V3m / K2+V1 | Chosen design is K3 |

Worst case, full 10 s save, engine free (`[INF]`; WI success/failure; live):

| Variant | P1 | P2 | P3 | P4 |
|---|---|---|---|---|
| V1a | as today | as today; first request after a start is P2 | as today if the process died unnoticed | same |
| V1b | 14/15 · 23 | 19/20 · 28 | 24/25 · 33 if the process died unnoticed (corrected, ES-03) | not summed in v0.1 beyond "same" |
| V2a | 14/15 · 23 | 19/20 · 28 | 19/20 · 28 | 30/31 (both fail 22) · 39 |
| V2b | 14/15 · 23 | 19/20 · 28 | 14/15 · 23 | 25/26 (both fail 22) · 34 |
| V3 alone | 14/15 · 23 | 19/20 · 28 | 29/30 · 38 | failure at 16 or 21 |
| Vp alone | 14/15 · 23 | as P1 | 24/25 · 33 | 35/36 · 44 |
| K1 | 14/15 · 23 | 19/20 · 28 | 14/15 · 23 | 25/26 · 34 |
| K2, K3 | 14/15 · 23 | as P1 | 14/15 · 23 | failure at 11 |

Why V2 and V1 need a shared start result (E-2). A naive early start, begun at request time: with both starts silent, failure at about 44 s against 32 s today; if a later start then succeeds with a restart and a pre-search wait, live about 61 s and what-if about 52 s.

Correction to CR53-SA-ARCH-01 DEC-1 (c3): it said ENG-4 must change to drop the restart; see section 6.

v0.1 questions Q1 to Q5 were answered by Brian on 2026-12-03 (section 1).

## Change history

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-12-03 | Options and recommendation. Reviewed: approve with conditions |
| 0.2 | 2026-12-03 | Design delta for the chosen direction U1 to U4: early start designed, review findings ES-01 to ES-05 applied, shutdown order corrected, worker retry rule added, fallback, tests, estimate, requirement note, G2 list. Not reviewed |
