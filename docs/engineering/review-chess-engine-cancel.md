# Review: chess-engine cancel of a queued analysis request (chess-a0r.3.145)

Date: 2026-12-05. Stance: independent Reviewer (software-engineer agent). Not a gate approval;
the G1 system-architect desk review is still PENDING.

## Verdict

**ACCEPT, with minor findings.** No blocking defect found in the `chess-engine` change.

## Checked

- `[OBS]` Each analysis handle (and its clones) subscribes to its own stop signal before any
  wait. A stop made while queued is applied once the request runs.
- `[OBS]` `Stop` cannot overtake its `Search`: both use one ordered channel, the search is
  polled first, and neither start-up nor drain consumes commands (`driver.rs`).
- `[OBS]` Preemption keeps its subscribe-before-publish order.
- `[OBS]` Lane isolation against SDD-chess-engine: 3.10.9 only requires the arbiter to stop
  background work on an interactive arrival, which still happens. No contradiction found in
  3.10.9 or the `stop()` semantics text (text search and those passages, not the whole SDD).
- `[OBS]` Callers: the only production `engine.stop()` found in `crates/*/src` outside
  `chess-engine` is `EngineGateway::cancel`, on a clone of the registered handle. None relies
  on lane-wide stop.
- `[RAN]` `cargo test -p chess-engine --offline --features test-support --test pool`
  (scratch target dir): 13 passed, 0 failed.

## Findings

| ID | Severity | Finding |
|---|---|---|
| R-1 | Minor | Gateway race, confirmed by reading `[INF]`, not reproduced. `search_authorized` registers the handle before `search` is first polled. On a multithread runtime, `cancel` on another thread can fall in that window: it returns `true` and the stop is lost. Having no `await` there does not close it. It is not made worse by this change. Computer-move handles have a wider form of it (registered before `select_move`; `UciEngine::stop` has no memory) `[INF]`. Today every production analysis request passes `search_id = None` (only tests pass `Some`), so the analysis path is not yet reachable. Track it before cancel is wired to analysis requests. |
| R-2 | Minor | SDD-chess-engine does not say that `stop()` on an analysis handle covers only, and all of, the requests in flight through that handle and its clones, queued ones included. One sentence in 3.10.9 would record it. |
| R-3 | Note | A cancelled queued request returns only after the running search ends (stated in the evidence file). If cancel must answer promptly, that needs separate work. |
| R-4 | Note | No test for cancel of a queued background request. If it is preempted after a cancel, it returns `Preempted` and a retry does not carry the cancel `[INF]`. |

## Not run

Other `chess-engine` tests, clippy, fmt, any `chess-app` test.

## G1 desk review (system-architect, 2026-12-05)

**APPROVED at G1**, authorised by Brian Prascher's reply "A" (chess-a0r.3.145) for this fix only.
This is a desk review by an agent, not a human sign-off, and covers no other uncommitted change.

- `[OBS]` Gate: the change stays inside `chess-engine`. `Arbiter` is crate-private; the diff changes
  no public signature, error type, dependency edge or protocol. The `Engine` trait is unchanged and
  "`stop()` with no search running does nothing" still holds. Not G2 or G3.
- `[OBS]` Design: per-handle cancel plus a separate background preemption signal fits 3.10.9. The
  B6 rule on preemption is kept (subscribe before publishing `running`, search polled first).
- Tests: relies on the `[RAN]` results above and in the evidence file; none re-run here.
- R-1: accepted as open, tracked as chess-a0r.3.185; to be resolved before cancel is wired to
  analysis requests. R-2: closed by the dated note in SDD-chess-engine 3.10.9 (G0).
  R-3, R-4: accepted as notes.
