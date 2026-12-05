# Database busy: retry, health check and recovery (analysis and options)

**Date:** 2026-12-03 · **Owner:** system-architect · **Stance:** Architect, with a short self-check in section 10 · **Beads:** `chess-a0r.3.154`; related `chess-a0r.3.146` (stays open)
**Status:** Proposal only. Nothing is approved, passed, accepted or changed. No baselined document or code edited; nothing built, run or measured.
**Mode:** Decision. **Gate tier (estimate):** R2, score 11 (blast 2, reversibility 2, novelty 1, regulatory 0, cost 2, data 2, coupling 2). No `GATE-` ID allocated. Human gate under SWE-001: G2, and G3 where exit codes or public commands change (Brian Prascher).
**Diagram:** one, parsed by the governance validator (1/1 OK).
**Skills:** architecture-governance. Other parts are `Not skill-guided`.
**Evidence:** `[OBS]` read in the working tree (`d2a1def` plus uncommitted changes), `[INF]` inferred, `[UNV]` unverified. All times and counts are `ESTIMATE`. Local IDs (`P-`, `AMB-`, `FND-DB-`, `Q`) are provisional.

## 0. The request

Brian Prascher, 2026-12-03, quoted in bead `chess-a0r.3.154` (relayed to this author through the bead):

> "I would like the architect to think a little bit more about this timing issue. If the database is busy during any attempt to write, the writer should silently retry some configurable number of times (say 10) before letting the user know the database is unresponsive. Upon informing the user, the system should investigate the health of the database and inform the user what the state of the database is. If the database is busy but otherwise healthy, the writer should inform the user the database is busy and wait some amount of time and try again. If the database remains busy, the system should wait and try two more times and if after waiting and trying three times, the database is still busy, the system shoudl inform the user and wait for the user to manually invoke the system to try writing to the database again. If the database is found to be unresponsive, the system should try to reconnect to it or restart it and try writing again (following the response process above). If the database cannot be reconnected or restarted for any reason, the system should inform the user and gracefully exit the application."

## 1. Short answer

1. **The behaviour you asked for does not by itself fix the timing issue** `[INF]`. It says what happens to a write that finds the database busy. The delay in `.146` comes from where the waiting happens: on the one shared writer thread, with moves waiting for that thread.
2. **The fix is two structural changes**, needed whatever retry policy is chosen: (a) a move is acknowledged once it is in the journal, without waiting for the database; (b) each try on the writer thread waits only briefly for the lock, and the pauses between tries happen elsewhere.
3. With (a), `.146` is removed for ordinary (non-game-ending) moves `[INF]`. Game-ending moves, resign and abort still wait for the database unless that is changed too (Q2).
4. **Recommended:** adopt your behaviour in stages (option B), those two changes first. CR-53 measurement can continue on its branch.

## 2. What exists today

### 2.1 Does a move wait for the database? Yes

| Step for an ordinary move | Waits on | Evidence |
|---|---|---|
| Append to the journal and full sync | Disk only. This is the durability point (NFR-2) | `[OBS session.rs persist_step; journal/writer.rs]` |
| `store.apply_records(..).await`, **before** the new state is published and the reply sent | The single writer thread: every job queued ahead, then up to 100 ms of lock wait, then the commit and its disk sync | `[OBS session.rs persist_step and HumanMove arm; thread.rs; repo/apply.rs APPLY_BUSY_TIMEOUT]` |
| Database busy on that try | Batch is queued, reply is `Queued`, move succeeds | `[OBS thread.rs apply]` |

So a **locked** database costs an idle writer at most about 100 ms. A **busy writer thread** costs as long as the jobs ahead take, with no limit `[INF]`.

This differs from the approved design. Architecture 7.6 step 2 acknowledges the move after the journal sync, step 3 then passes it to the writer, and 4.8 says "a busy or locked database never delays a move". The code waits for step 3 `[OBS]`.

### 2.2 Writes by type

All database writes run one at a time on the writer thread `[OBS thread.rs]`. Except apply, each uses the connection's 5 s lock wait `[OBS open.rs]`. A job already queued runs even if its caller stops waiting `[OBS thread.rs]`.

| Class | Writes | Retry or queue today | Blocks a move? | Non-test caller in `chess-app` today |
|---|---|---|---|---|
| C0 journal (a file, not the database) | move and event records | none; failure gives `JournalWriteFailed` | is the move | yes |
| C1 move apply | `apply_records` | backlog in memory, retry 0.1 s doubling to 5 s; parks the game after 50 failed timer tries (about 3.8 min); `StoreBacklog` defined at 30 s | its own move awaits one pass through the writer | session, resume |
| C2 game end | `finalize_game`, `abort_game`, `void_unreadable_game`, `reset_player` | flushes the game's queue first, may answer `Busy`; no retry | the ending move waits; other games' moves wait behind it, up to about 5 s `[INF]` | finalize, abort only |
| C3 user actions | `start_game`, `set_analysis_used`, player and settings writes, variations | none (architecture 5.5 says "retry once in the core"; not found in the code read `[UNV]`). CR-53 adds retry for the analysis mark only; designed, not built | yes, behind the queue | `start_game`, `set_analysis_used` only |
| C4 exclusive | import, restore, migration, start fresh, backup | refused when another process is live; no retry | holds the writer while it runs (restore: `[UNV]`) | none found |
| C5 background | process heartbeat, lease beat, analysis jobs and evaluations | none | would delay moves up to about 5 s each when the database is locked `[INF]` | none yet |
| C6 at open | registration, first launch, migration | first launch retries `Busy` 8 times (SDD 3.9.1) | no game open yet | inside `chess-store` |

**The exposure is wider than `.146`:** any 5 s write on the shared thread can delay any game's move. Only a few callers exist today; timers (C5) will add more.

### 2.3 Problems found while reading (to be recorded; not filed here)

| ID | Finding | Evidence |
|---|---|---|
| FND-DB-01 (Major) | Move acknowledgement waits for the apply step, contrary to architecture 4.8 and 7.6 | section 2.1 |
| FND-DB-02 (Major) | If apply returns an error (parked game, backlog full, writer lost) after the move is safely journaled, the player gets an error and the game session ends. Architecture 5.5 says a live game keeps playing from the journal | `[OBS session.rs HumanMove arm: reply Err, return]` |
| FND-DB-03 (Major) | The same happens for a game-ending move when finalize answers `Busy`. The result is journaled; the database catches up at a later resume or start `[INF]` | `[OBS session.rs persist_step]` |
| FND-DB-04 (Major, for any reconnect) | The existing reopen after a writer panic opens with "create if missing". If `chess.db` had vanished it would create an empty file | `[OBS open.rs open_write_connection; store.rs reopen]`; consequence `[INF]` |
| FND-DB-05 (Major, for any exit) | Closing the store waits for the writer thread to finish, and session shutdown waits on apply. A stuck write would hang the exit | `[OBS thread.rs Drop; session.rs Shutdown arm]` |
| FND-DB-06 (Minor, latent) | A process that cannot write its heartbeat for 30 s counts as dead to others even though it runs, which could let another process start a restore or import | `[OBS repo/coord.rs is_live]`; heartbeat timer not built; consequence `[UNV]` |

## 3. Your behaviour as a state diagram

One health episode **per process**, not per write: otherwise several waiting writes would each run their own messages and checks (a reading, AMB-8).

```mermaid
stateDiagram-v2
  [*] --> Healthy
  Healthy --> SilentRetry : write finds database busy
  SilentRetry --> Healthy : try succeeds
  SilentRetry --> SilentRetry : busy and retries left / pause
  SilentRetry --> Checking : P-silent_retries used up / tell user
  Healthy --> Checking : try not returned after P-stuck_after
  SilentRetry --> Checking : try not returned after P-stuck_after
  Checking --> BusyWait : busy but healthy / tell user
  Checking --> AwaitUser : cannot write for a named cause / tell user
  Checking --> Reconnecting : unresponsive
  Checking --> Damaged : damaged or missing / no more writes
  BusyWait --> Healthy : try succeeds
  BusyWait --> BusyWait : still busy and rounds left / wait
  BusyWait --> AwaitUser : P-busy_rounds used up / tell user
  AwaitUser --> SilentRetry : user asks to try again
  Reconnecting --> SilentRetry : reconnected
  Reconnecting --> Exiting : failed or P-recovery_cycles used up
  Damaged --> Exiting : user quits for recovery
  Exiting --> [*] : games suspended in journal
```

`Damaged`, the "named cause" branch and the cycle limit are additions needed to make the flow safe; they are not in your words.

| Parameter | Meaning | Proposed default (`ESTIMATE`, untested) |
|---|---|---|
| `P-lock_wait` | how long one try waits for the database lock | 0.25 s |
| `P-silent_retries` | retries after the first try | 10 (your figure) |
| `P-gap_first`, `P-gap_max` | pause between silent retries, doubling | 0.2 s, 1.0 s |
| `P-stuck_after` | one try running this long counts as not returning | 15 s (must exceed the 5 s lock wait and a slow disk sync) |
| `P-health_timeout` | limit for the whole health check | 2 s |
| `P-busy_wait` | wait before each try after "busy but healthy" | 10 s |
| `P-busy_rounds` | wait-and-try rounds before asking the user | 3 |
| `P-reconnect_timeout` | limit for one reconnect | 5 s |
| `P-recovery_cycles` | reconnects allowed in one episode | 1 |
| `P-exit_budget` | limit for a graceful exit | 5 s (as PLAT-4 server stop) |

With these defaults and a continuously locked database: first message after about 11 s (11 tries and 8.4 s of pauses), check up to 2 s, three busy rounds about 31 s, manual retry requested at about 44 s `[INF]`.

### 3.1 Ambiguities (my reading, not a decision)

| ID | Question in the words | Reading used above |
|---|---|---|
| AMB-1 | "retry ... 10 times": 10 in all, or 10 after the first try? | 10 after the first, as CR-53 counts |
| AMB-2 | "wait and try again ... two more times ... waiting and trying three times": 3 single tries, or 3 further groups of 10? | 3 rounds, each one wait and one try |
| AMB-3 | The user is told "unresponsive" **before** the health check, which may then say "busy but healthy" | First message says "not responding yet, checking". "Unresponsive" is used only after the check |
| AMB-4 | Time between silent retries is not stated | Growing pauses from `P-gap_first` |
| AMB-5 | After a manual retry, one try or the whole cycle? | The whole cycle |
| AMB-6 | "following the response process above" after reconnect can loop for ever | Limit by `P-recovery_cycles`, then exit |
| AMB-7 | "Any attempt to write": database only, or also the move journal? Automatic background writes too? | Database only. Journal failure keeps its own rules (D-80, D-82). Background writes share the health state but show no message of their own |
| AMB-8 | Per write or for the whole app? | One state per running process |
| AMB-9 | "Exit the application": also when games could go on safely in the journal? | As written (exit). See Q7 |
| AMB-10 | Disk full, read-only and no permission are neither busy nor unresponsive | A third answer: name the cause and wait for the user; no reconnect |

## 4. How to do it so moves never wait on a retry

### 4.1 Structure

| # | Change | Effect |
|---|---|---|
| S1 | Publish and acknowledge a move after the journal sync; hand the record to the writer without waiting. Order per game must be kept. A later error becomes a "saving to the database is delayed or stopped" notice; the game goes on | A move never waits on the database. Fixes FND-DB-01 and -02 |
| S2 | No write waits more than `P-lock_wait` on the writer thread. Pauses and rounds are timed by a store health monitor off that thread; each try is a new queued job | Other work is not held between tries. A queued try costs at most `P-lock_wait` plus its commit |
| S3 | One health monitor per process owns the state in section 3; writes ask it, front-ends show it | One message sequence |
| S4 | The writer skips a queued job whose caller's deadline has passed before it starts | Fewer unknown outcomes |
| S5 | Background writes (C5) are skipped while the state is not Healthy, except a heartbeat | No pile-up; FND-DB-06 needs its own rule |

S1 needs a way to submit in order without waiting. Preferred: a small new `chess-store` method that queues at once and returns a result handle (G2, new public item). A forwarding task inside `chess-app` is possible, but a game-end command must then drain it first, or finalize could run ahead of earlier moves. A second writer thread is **not** proposed: SQLite allows one writer at a time, and it would break D-13.

### 4.2 Does this resolve `.146`?

S2 here assumes the analysis-save try is also shortened from CR-53's approved "about 1.5 s" to `P-lock_wait`; that is a change to a G2-passed value and is not part of B1.

| Case, with analysis saves pending in `k` games | Today's CR-53 design | S2 only | S1 and S2 |
|---|---|---|---|
| Ordinary move | about `k` x 1.5 s `[INF]` | about `k` x 0.25 s `[INF]` | no database wait `[INF]` |
| Move of a game whose own analysis try is running (actor handles it inline) | up to about 1.5 s | up to about 0.25 s | up to the try: 0.25 s with S2 |
| Game-ending move, resign, abort | waits; can fail `Busy` | shorter tries, still waits | still waits unless Q2 |
| Disk stall inside a commit | not bounded | not bounded | ordinary moves not held by it, if the journal sync itself completes `[UNV]` |

So `.146` is resolved for ordinary moves by S1, except the second row, which S2 shortens. It is not closed until measured. A shorter lock wait may lose more often against a process that writes frequently `[UNV]`; measure it.

**Game-ending moves (Q2).** The result could be shown from the journal and the database finalize done later. That affects ratings shown at game end, finalize order (D-72), the open-game slot, and the next rated game's starting rating. It needs its own design.

### 4.3 Policy by write class

| Class | Policy proposed | User sees |
|---|---|---|
| C1 move apply | Never blocks. Keeps trying automatically, at most every 5 s, **also after** the user has been asked to retry. A busy database does not park a game (changes the 50-try cap of D-145) | the shared status message |
| C2 game end | Same cycle as C3 until Q2 is decided; result stays safe in the journal | message and "try again" |
| C3 user actions | Full cycle. A working indicator during silent retries; cancel allowed between tries | messages as requested |
| C4 exclusive | No automatic retry; report and let the user repeat. Never reconnect in the middle | failure and next step |
| C5 background | Silent; skip and try at the next period; never causes exit on its own | nothing, unless the shared state is already shown |
| C6 at open | Same busy cycle, with exit if it never opens | open screen |

Keeping C1 automatic departs from "wait for the user". Reason: NFR-2 says a move kept during an outage is written "once it becomes available"; a manual-only stop could leave it unwritten while the database is free.

### 4.4 What a health check can actually observe

SQLite runs inside the app. There is no server to ping or restart.

| Probe (read-only, run off the writer thread) | Tells us | Cannot tell us |
|---|---|---|
| Which job the writer is running and for how long (new counter) | the writer is idle, working or not returning | why a call is not returning |
| `chess.db` exists; `store.id` matches the one opened | missing or replaced | content damage |
| Small read on a **new** read connection, with its own time limit | file opens and reads; `NOTADB` or `CORRUPT` means damaged | whether writes work (readers pass while a writer holds the lock) |
| `BEGIN IMMEDIATE` then `ROLLBACK` on a separate connection, short wait; skipped while our writer holds a job | someone holds the write lock, or not, at that moment | who holds it |
| Process registry | which other front-ends are running | that any of them holds the lock |

`quick_check` is not part of the routine check: its cost grows with the file `[UNV]`. A probe that itself does not return counts as unresponsive.

| State | Rule |
|---|---|
| Busy but healthy | reads work; lock held, or the last error was busy |
| Cannot write (cause) | disk full, read-only, permission |
| Unresponsive | a try or probe has not returned in time, the writer thread is gone, or repeated I/O or open errors |
| Damaged or missing | corrupt, not a database, file gone, or identity differs |

Note that `Busy` in the code also covers out of memory, interrupt, lock protocol and schema change `[OBS error.rs map_sqlite]`, so the message should not claim "another program is using it".

### 4.5 "Reconnect or restart"

- **Reconnect** means: close the connections, then reopen them in the same process through the same checks as a normal open: no "create if missing" (FND-DB-04), same `store.id`, expected schema, no migration. The in-memory backlog is rebuilt from the journals, whole journal per game (existing rule after unpark).
- **Restart** can only mean starting a new writer thread **after the old one has ended**.
- **A call that never returns cannot be safely cut off from inside the app** on present evidence. A Rust thread cannot be killed `[UNV]`. SQLite offers `sqlite3_interrupt`, which asks a running operation to stop "at its earliest opportunity" and may let a nearly finished one complete ([sqlite.org/c3ref/interrupt.html](https://www.sqlite.org/c3ref/interrupt.html), read 2026-12-03). Nothing there shows it ends a call blocked in the operating system or the lock-wait loop `[UNV]`. The code does not use it `[OBS search of crates]`.
- Therefore: while the old writer is stuck, **do not start a second one** (it would meet the same lock, and the old write could still commit later). The only certain release is ending the process. A short spike is needed before any interrupt is relied on.

### 4.6 Graceful exit without losing a move or a game

1. Stop accepting commands.
2. For each live game, append the suspend and clock records to the journal. **Do not wait for the database** (needs S1 and a changed shutdown path, FND-DB-05).
3. Release journal locks, stop engines, write the log.
4. Try to deregister and close the store only within what remains of `P-exit_budget`; otherwise end the process without joining the writer.
5. Never delete or repair `chess.db`, its `-wal` or `-shm`, or any journal.

Every acknowledged move is already in a synced journal, and the next start reconciles it (architecture 7.6) `[INF]`. A write cut off by process exit is expected to be fully committed or absent (SQLite transactions) `[UNV for this build; needs the kill test]`. A move not yet acknowledged may be absent; that is within NFR-2. If the journal disk is also failing, new moves are already refused, and a suspend record may not be written; resume then treats the game as interrupted (D-58).

| Front-end | On final failure | Note |
|---|---|---|
| CLI | message, restore the terminal, non-zero exit | which exit class is a G3 choice |
| `chess serve` | tell connected pages, suspend, non-zero exit | PLAT-4 only defines exit 0 for a requested stop |
| Desktop | in-window screen with a Quit button; quit | as for the D-71 refusal screen |

Front-end code is still scaffolding `[OBS]`. **Other processes** each run their own check. One process never stops another or touches shared files; it may list which others are running. During exit it releases its journal locks, so another process may take over a game.

### 4.7 Writes that must not be blindly repeated

| Outcome of a try | Rule |
|---|---|
| Busy, transaction not committed | safe to repeat |
| Unknown (caller gave up with the job still queued or running, lost reply, `Internal`, I/O error at commit) | read back first; repeat only if absent |

| Write | Repeat safety |
|---|---|
| apply, start game, analysis mark | idempotent `[OBS apply.rs, store.rs, CR-53 design]` |
| finalize, abort, void | a repeat answers "already final" `[OBS store.rs doc]`; read back and report the result |
| save variation | identical text is detected `[OBS repo/analysis.rs]` |
| register player, add computers | a repeat looks like "name taken" or "index taken"; check by the same ID before reporting |
| reset player | a repeat would change the reset time and add history `[INF]`; never repeat without read-back |
| import, restore, start fresh, job claim or failure | no automatic repeat; per-command design `[UNV]` |

### 4.8 Parked games, damage and recovery

- A parked game is a fault of that game's data, not a busy database. It is not retried by this cycle and does not by itself mark the database unhealthy.
- Damaged or missing: stop all database writes, keep journaling, tell the user, and use the existing route: restore or start fresh at the next start (DAT-5, `Core::open` recovery mode). **No reconnect, repair, overwrite or automatic restore.** A mid-session recovery screen does not exist in the design.
- Reaching "wait for the user" or exit never voids, finalizes or deletes anything.

## 5. Drivers and checks (provisional)

| Scenario | Measure to test |
|---|---|
| Another process holds the write lock for 60 s while two games are played | each ordinary move acknowledged within journal time plus a small margin; none lost |
| Writer thread held by a test seam for 60 s | same; first message at the set time |
| Reconnect with `chess.db` removed | no file created; state "missing" |
| Exit with the writer held | process ends within `P-exit_budget`; restart shows every acknowledged move |
| Lost reply on reset or register | no duplicate effect |

These are the proposed fitness checks. Use short parameter values and an injected clock.

## 6. Options

Sizes are opinion-level `ESTIMATE`: S about 1 to 2 engineer work orders with review, M about 3 to 5, L 6 or more.

| | A. As requested, all writes, one change | B. Staged (recommended) | C. Keep CR-53 scope, defer the general policy |
|---|---|---|---|
| Content | S1 to S5, full cycle, all classes, reconnect, exit | B1: S1; S2 for the other existing writes, with short tries repeated off the writer up to today's 5 s total so they are not more likely to fail; fix FND-DB-02 and -03 error handling; CR-53 values unchanged. B2: health monitor and messages for background and non-move writes (C1, C5). B3: user actions and game end (C3, C2). B4: reconnect and exit, after a spike on stuck calls | only CR-53; rule on `.146` |
| Cost | L, plus requirements and three front-ends | B1 S to M; B2 M; B3 M; B4 M plus spike S | none beyond CR-53; S if S1 is added |
| Gives the user | everything, latest | moves freed first; messages grow by stage | analysis mark only |
| Risks | large untested change while the app is partly built; reconnect and exit designed on `[UNV]` behaviour | behaviour differs by write type until B3; B1 changes when other readers see a move | FND-DB-01 to -05 stay; every new 5 s writer repeats `.146` |
| Changes to approved text or contracts | architecture 4.8, 5.5, 5.7, 7.6, D-145, D-152; store and app SDDs; CR-53 G2 values and "analysis-mark save only"; new requirement text (NFR-2/-9, DAT-5/-7 area); protocol events and a retry command; CLI-5, PLAT-4 exits | B1: 5.7 (new store method), SDDs, the 4.8 busy-wait row; the intent of 7.6 and 4.8 is unchanged. Later stages as for A, each gated | none if limit accepted; a dated record on the CR-53 G2 condition |
| Gate | G3 | B1 G2; B2 G2; B3 G2, G3 for the public retry command; B4 G3 | ruling by Brian; G2 if design changes |
| CR-53 measurement build | at risk of rework; could continue as an experiment | can continue | continues |

Doing nothing about the general policy and nothing about S1 is possible only by accepting `.146` and the wider exposure in 2.2.

**CR-53 measurement.** It need not wait for this proposal, but it is not free to start: the 2026-12-03 review lists its own preconditions (`.142`, `.108.9`, seams, and a ruling on `.146`/U-2), and this document removes none. If Brian allows "build and measure, accept nothing": keep the wait, gap and count configurable; record writer queue time; include a two-game case; and re-run the move-delay cases after B1, because the `k x 1.5 s` expectation then changes.

## 7. Recommendation

**Option B.** Confidence: **Medium-High** for B1 (the cause is visible in source, and it brings the code to the approved intent); **Medium** for B2 and B3 (values untested, counting readings open); **Low** for reconnect in B4 (stuck-call behaviour unverified).

Main trade-off: after B1 the database can lag the screen for longer without anyone waiting, so errors arrive later as notices, and anything that reads moves from the database may see old data (already possible today when queued).

## 8. Questions for you

| # | Question | Recommended answer |
|---|---|---|
| Q1 | Should an ordinary move ever wait for the database? | No. Do this first (B1); it needs your G2 once designed |
| Q2 | When a move ends the game and the database is busy, should the result show at once and ratings update later? | Yes in principle; design it separately before deciding |
| Q3 | Do you want the full behaviour in stages (B) rather than all at once? | Yes |
| Q4 | Counting: 10 retries after the first try, then, if busy but healthy, three rounds of "wait, try once", then ask you? | Yes, with about 11 s before the first message and 10 s between rounds, to be tuned |
| Q5 | May the first message say "not responding yet, checking", keeping "unresponsive" for after the check? | Yes |
| Q6 | May saving of already-played moves keep retrying by itself, even while other actions wait for you? | Yes |
| Q7 | If reconnecting fails, exit even though play could continue safely from the on-disk move log? | Yes, exit as you asked, after suspending games; revisit if it proves annoying |
| Q8 | If the check finds the database damaged or missing, or the disk full or read-only: no reconnect; tell you, and for damage use restore or start fresh at next launch? | Yes |
| Q9 | For `.146` now: continue the CR-53 measurement build with the analysis-save numbers you approved (5 retries, 10 s), accept nothing yet, and decide the general numbers after measuring? | Yes |

## 9. Assumptions, risks, not analyzed

- **Assumption:** one human uses one or a few games at a time; long database locks come mainly from another front-end, an import, a restore or a fault `[INF]`. Check with the measurement trace.
- **Risks:** exit or reconnect that is wrong could harm data (mitigated by 4.5, 4.6); messages triggered by short harmless locks (tune `P-` values); B1 reorders moves if the hand-off is done carelessly (needs an order test).
- **Not analyzed:** read paths that wait without limit for a free read connection `[OBS readpool.rs]`; engine and analysis-worker timing; import and restore internals; sleep and wake; network volumes; message wording and accessibility; power loss.
- **Not done:** no code run, no measurement, no requirement text, no independent review.

## 10. [Review Board] Self-check (not independent; does not satisfy the R2 Board pass)

| ID | Severity | Lens | Claim challenged and evidence needed |
|---|---|---|---|
| B-1 | Major | Quality | "No database wait" after S1 is inferred. Need a trace with the writer held |
| B-2 | Major | Data | S1 changes when terminal commands and readers see moves. Need an ordering and drain design with kill tests |
| B-3 | Major | Operability | Reconnect and exit rest on unverified behaviour of stuck and interrupted calls. Spike before B4 |
| B-4 | Major | Data | The read-back table is partly inferred; each non-idempotent command needs its own verified rule |
| B-5 | Minor | Simplicity | A per-process monitor with ten parameters may be more than a single-user app needs; B1 plus one "busy, try again" message may satisfy the intent |
| B-6 | Minor | Evolution | Other processes' lock holding time (import, restore) may exceed the whole cycle; the exit branch must not fire for busy |

**Verdict of this self-check:** usable for Brian's decisions on direction; not for approving any change. An independent Board pass is required before any G2 or G3.
