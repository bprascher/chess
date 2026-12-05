# Recheck of the analysis worker design before gate chess-4wb

**Date:** 2026-12-03. **Author:** system-architect. **Requested by:** Brian ("I approve option A": recheck first). **This is not a gate pass or an approval.**
**Reviewed:** `docs/design/SDD-chess-app.md` §11.7, IFP-APP-05, DD-APP-13, ALG-APP-12/15, §4.12, UT-APP-41..43, CT-APP-35/36; `.pm/CR-44-App-A-core-lifecycle-sequencing.md` (B10).
**Against:** working tree on `feat/phase3-burndown-2026-12-03` (`d2a1def` plus uncommitted changes), `chess-store`, `chess-app`, `chess-engine` source, store SDD 3.11.7, CR-47, CR-53 drafts and review, CR-54, CR-56, tracker.
**Evidence:** `[OBS]` read, `[INF]` inferred, `[UNV]` unverified. Nothing was built or run.
**Gate tier:** unchanged. §11.7 scores 8 (R1) and CR-44 keeps the G2 human gate. No `GATE-` record added. **Mermaid:** none.

## Verdict

**Recommendation: approve with the conditions in section 3.** Confidence: Medium (source reading only; CR-53, CR-54 and CR-56 read in the parts that touch the worker or shutdown).

- The lifecycle framing in §11.7 (ready before `Core Ready`, Core owns stop and join, no new claims on shutdown, no partial evaluation, join before Store close) is still correct. CR-47, CR-54 and CR-56 do not contradict it.
- The worker design as a whole is **not buildable as written**: two cases fail outright (FND-4WB-01, -02) and some text would lead an engineer to build the wrong thing (-03, -04, -05, -06). All can be fixed by design text and code inside `chess-app`. One choice needs Brian (condition C1).
- If Brian does not want to approve with design text still to be written, the alternative is **return**, for one SDD revision (v1.0.4) and a short second look.

## 1. [Review Board] Findings

| ID | Severity | Finding | Evidence | Bead |
|---|---|---|---|---|
| FND-4WB-01 | Blocker | No rule for a position with no legal move. ALG-APP-12 asks for n+1 searches, so every game ending in checkmate or stalemate searches a terminal position. | `[OBS]` ALG-APP-12 text has no terminal rule; `driver.rs` maps `NoMove` to `BadOutput` and kills the engine; `gateway.rs` `validate_and_normalize` requires a legal `best`. `[INF]` the pinned Stockfish answers `bestmove (none)`, so the job fails, is requeued at each start and fails again, and the shared analysis engine is killed. | `.3.148` |
| FND-4WB-02 | Major | Imported games cannot be analysed. | `[OBS]` `session.rs` `stored_game_context` fails when `matchup`, `mode` or a player is missing; `0001_init.sql` requires `matchup` and `mode` NULL for `imported`; `enqueue_unevaluated_games` selects imported games. `[INF]` every such request returns `ContextError::Unavailable`. | `.3.149` |
| FND-4WB-03 | Major | The 10 s claim lease can lapse while the worker is alive. | `[OBS]` app SDD §4.12 and flowchart: heartbeat after each ply; store SDD 3.11.7: also at least every 2 s; `arbiter.rs`: background waits until no interactive request waits. `[INF]` queued live analysis (up to 10 s each) can exceed the lease; another process then claims the job. The reaction to `NotOwner` is not specified. | `.3.150` |
| FND-4WB-04 | Major | Wrong engine purpose named. | `[OBS]` DD-APP-13 and the 4.9 flowchart say `PostGameAnalysis` on the background lane; `priority_for` gives `Background` only to `BackgroundAnalysis`, which the DD-APP-11 table omits. `[INF]` built to the text, the worker would not yield to the user. | `.3.151` |
| FND-4WB-05 | Major | The task split cannot be executed as recorded. | `[OBS]` UT-APP-41, CT-APP-35/36 need `Core`; Core (`.3.12.6`) waits on `.3.95.3`, which waits on `.3.95.2`, whose acceptance requires proof about `Core Ready`. The scope of `.95.2` (full evaluation loop or lifecycle only) is not stated. `.3.12.14` notes record that the normal `chess-app` test target fails on 35 `dead_code` diagnostics until Core wiring. | `.3.152` |
| FND-4WB-06 | Major | IFP-APP-05 states a protection that does not exist: "Store owner checks prevent the former worker from writing after ownership changes". | `[OBS]` `job_heartbeat`, `complete_job`, `fail_job` compare the owner; `upsert_move_eval` takes no owner. `[INF]` harm is low (one row per ply, recomputable, possibly another `engine_version`), but the text and the "no Store API change" argument must not rely on it. | `.3.153` |
| FND-4WB-07 | Minor | Readiness and failure after readiness are undefined: what must be true to acknowledge; what happens if the task panics or ends later. | `[OBS]` DD-APP-13, §11.7, SEQ-APP-07. | none (condition C6) |
| FND-4WB-08 | Minor | Worker duties missing: who calls `enqueue_failed_once_per_start` and `enqueue_unevaluated_games`; the job owner string; the wake tick; Store busy or unavailable backoff that stop can interrupt. | `[OBS]` no caller of either method in `open.rs` or `journal/recover.rs`; DD-APP-13 says only "a store busy error retries". | none (C6) |
| FND-4WB-09 | Minor | Seams missing in `chess-app`: `engine_version` is available from `EngineHandle::handshake_report()` but not through the gateway's `EngineFactory::Handle: Engine`; the gateway has no engine pool shutdown. | `[OBS]` `gateway.rs`, `pool.rs`, `engine.rs`. | none (C7) |
| FND-4WB-10 | Minor (for `.3.12.6`) | IFP-APP-05 does not say where interactive analysis cancel, CR-53 grant cancel and engine pool shutdown go. CR-53 design §8 gives an order: raise cancel signals, shut down sessions, wait for analysis tasks, shut down the pool. It also records that the 5 s server stop can be exceeded. | `[OBS]` CR-53 architecture §6.4, §8; CR53-R34. CR-53 is a draft, so this is a gap, not a conflict. | existing `.3.118`, `.3.108.14` |
| FND-4WB-11 | Minor | Worker writes use the shared writer thread of `chess-a0r.3.146`: each heartbeat and upsert is one more job, and under an outside lock each can wait up to the 5 s busy timeout ahead of a move. The `.146` estimate (about k x 1.5 s) does not include them. Dropping a write future does not remove the queued job. | `[OBS]` `thread.rs`, `d5.rs`. Delay `[INF]`, not measured. | existing `.3.146` |
| FND-4WB-12 | Minor | The CR-44 package is stale. `.3.96` is closed; CR-45 and `.81.8` wording predates CR-54. The 12-03 pre-gate comment says `.3.12.6` waits on `.95.3` and `.81.3/.6/.7/.8`; the actual open edges on `.3.12.6` are `.95.3` and `.81.3` (`.81.6/.7/.8` block gate `.3.25`, and Brian has deferred closing `.81.6/.7` until `.132/.133` are settled). | `[OBS]` `bd show`. | none (C8) |

Checked and found consistent `[OBS]`: the gateway never marks `analysis_used` for background purposes (CR-47 and CR-53 unaffected); `Preempted` is passed through without an engine-failure audit mark; the engine search future is cancel-safe by contract; CR-54 changes recovery, not the worker; CR-56 acts at resume and startup replay, not on finished-game evaluation.

## 2. Can `.3.95.2` be built with the current Store API?

**Yes. No Store API, schema or public protocol change is needed.** `[OBS]`

| Worker need | Existing call |
|---|---|
| Queue work | job row inserted when a game becomes terminal (`lifecycle.rs` `release_and_queue`); `enqueue_unevaluated_games`; `enqueue_failed_once_per_start` |
| Claim, keep, end | `claim_job`, `job_heartbeat`, `complete_job`, `fail_job`; 10 s lease; compare-and-set on owner |
| Read | `get_game`, `game_moves`, `get_player`, `get_game_analysis` (evaluated plies, for resume) |
| Write | `upsert_move_eval` (one transaction per ply; `cp` and `mate` may both be empty, never both set) |
| Give a job back at shutdown | none; lease expiry, as §11.7 says |

Inside `chess-app` it does need: a context rule for imported games, an `engine_version` accessor, and the terminal-position rule. `[INF]` These are crate-private (G1 on their own), apart from the stored meaning in C1. `chess-domain` needs no change if the app supplies placeholder context values for imported games, because `Policy` for `PostGameAnalysis` checks only that the state is finished `[OBS policy.rs:326]`.

Blockers on the tracker `[OBS]`: `.3.95.2` waits only on `chess-4wb`. `.3.95.3` waits on `.95.2`. `.3.12.6` waits on `.95.3` and `.81.3` (blocked). Nothing in `.81.x` blocks `.95.2`.

## 3. [Architect] Recommended conditions (edits to apply before `.3.95.2` is dispatched)

Apply as dated SDD notes (v1.0.4); a short desk check confirms them. No requirement, Store API, schema or protocol change.

| # | Condition and proposed wording | Closes |
|---|---|---|
| C1 | **Terminal positions (Brian chooses).** The worker detects "no legal move" with `chess-rules` and does not call the engine. Recommended stored value: checkmate `cp` empty, `mate = 0` (the mated side is the side to move); stalemate `cp = 0`, `mate` empty; `best_uci` and `depth` empty; `engine_version` as for the job. For ALG-APP-12, delivering mate is loss 0 and stalemating is scored from `W_k = 0`. Alternative: store both `cp` and `mate` empty for checkmate and let readers derive it; simpler to store, but a reader cannot tell it from a missing score. State how `AnalysisService`, UI and export read `mate = 0` `[UNV: export/import round trip of mate = 0 not checked]`. Add unit cases for both. | -01 |
| C2 | **Imported games.** For a stored game with status `imported`, `stored_game_context` (or a worker-specific provider) yields a finished context without requiring players, mode or matchup. Add a case: an imported game gets evaluations. | -02 |
| C3 | **Heartbeat.** While it holds a job the worker calls `job_heartbeat` at least every 2 s on its own timer, including while waiting for the engine lane or a result, and after each ply. On `NotOwner` it stops that job, writes nothing more for it, does not call `fail_job`, and claims again later. Replace "refreshes after every ply" in §4.12. | -03 |
| C4 | **Purpose.** DD-APP-13 and the flowchart use `EnginePurpose::BackgroundAnalysis`; add it to the DD-APP-11 table (game finished; background lane). `Preempted` means retry the same ply. | -04 |
| C5 | **Task split.** `.3.95.2` = all of DD-APP-13 with ALG-APP-12/15 flags, behind a crate-private handle: `start` returns after the readiness acknowledgement; `stop(deadline)` returns after join. `.95.2` proves the handle half of UT-APP-41..43, the worker parts of UT-APP-07 and CT-APP-12, and the lease reclaim with an injected clock. The `Core` half of UT-APP-41/42 and CT-APP-35/36 moves to `.3.12.6`. Until `.3.12.6`, evidence uses the `--lib --features test-support` target and states that the normal target still fails on `dead_code` (`.3.12.11`); no new suppression without a written reason. Update both beads' acceptance. | -05 |
| C6 | **Readiness and duties.** Ready means: task running, owner string unique to this worker instance, `enqueue_failed_once_per_start` and `enqueue_unevaluated_games` attempted. Readiness does not contact the engine and does not wait for a claim, so a missing engine never stops `Core Ready`; a failed enqueue is logged and retried, not fatal. A worker that ends unexpectedly after `Ready` is logged at error level and leaves play available. Store `Busy` or `Unavailable` retries with a backoff that `stop` interrupts (start at 1 s, cap 30 s, `ESTIMATE`). Idle tick 5 s (`ESTIMATE`). At most one Store write outstanding. | -07, -08, -11 |
| C7 | **Seams and shutdown.** Add a crate-private gateway accessor for the engine version. IFP-APP-05: replace the last owner-check claim with "Owner checks stop a former worker from ending or refreshing the job; `upsert_move_eval` is not owner-checked, so the worker writes no row after it has seen `NotOwner` or been told to stop and passed its deadline. A duplicate upsert replaces one recomputable row." Recommended simplification (already allowed by "may finish"): on stop, drop the engine request at once; await any Store write already sent. `.3.12.6` places engine pool shutdown after the worker join and reconciles with CR-53 §8 when CR-53 lands. | -06, -09, -10 |
| C8 | **Integration boundary.** `.3.12.6` stays blocked on `.3.95.3` and `.3.81.3`, as the tracker shows. The older wording about `.3.96` and CR-45 is history. Add the worker's writes to the `.3.146` ruling or measurement. | -11, -12 |

**Gate class of the conditions** `[INF]`: C2 to C8 stay inside `chess-app` and its SDD; C1 fixes the meaning of stored data read by other blocks, so it is part of Brian's G2 decision (G3 if he treats it as a stored-format rule).

## 4. Decision for Brian

| Option | Effect | Risk |
|---|---|---|
| **A. Approve with C1 to C8, choosing the C1 value (recommended)** | `.95.2` starts after the SDD note and bead updates | Conditions are checked by desk review, not by a second gate |
| B. Return | Revise to v1.0.4, then decide | One more round on the only path to a compiling `chess-app` |
| C. Approve as written | Starts now | Checkmate games and imports fail; likely rework |

## 5. Not analysed

No build, test or run. Real Stockfish behaviour on terminal positions. Export, import and UI handling of `mate = 0`. Timing of FND-4WB-03 and -11. CR-53, CR-54 and CR-56 beyond the parts on startup, shutdown, the writer thread and analysis. `AnalysisService` and other `.3.13` scope. Superseded CR-51 text.
