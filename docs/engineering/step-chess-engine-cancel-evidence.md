# chess-engine: cancel of a queued analysis request (chess-a0r.3.145)

Date: 2026-12-05. Role: software-engineer. Gate: G1 (inside `chess-engine`; no public signature,
error, protocol or dependency change). Status: **PENDING** system-architect desk review (the user
must be asked first); independent code review pending.

## Defect

`stop()` on an analysis handle stopped whatever search ran in the same priority lane. With one
interactive search running and another queued, stopping the queued one stopped the running one,
and the queued one then ran unstopped. `[RAN]` (test below, before the fix).

## Change

- `src/pool.rs`: each analysis handle (shared with its clones) has its own stop signal.
  `search` subscribes to it before any wait; `stop` bumps it.
- `src/arbiter.rs`: `Arbiter::stop` and the per-lane signals are replaced by that handle signal
  plus one preemption signal for background work. A stopped queued request runs once it gets the
  engine, is stopped at once, and returns `stopped_early = true`.
- `chess-app` is unchanged: the gateway already takes a new handle per request and its cancel
  calls `stop()` on a clone of it `[OBS gateway.rs]`.

## Behaviour differences, for review

- `stop()` on one handle no longer stops a search started through a different handle of the same
  lane. SDD-chess-engine 3.10.9 does not state lane-wide stop `[OBS, text search]`; `Engine::stop`
  documents "No search: nothing happens", which still holds.
- `stop()` on a handle reaches all requests in flight through that handle and its clones.
- A cancelled queued request still waits for the running search before it returns.

## Evidence `[RAN]` (`--offline --features test-support`, scratch `CARGO_TARGET_DIR`)

- Before the fix: `ct_en_044_stop_of_a_queued_request_reaches_only_that_request`
  (`tests/pool.rs`) failed with "the running search was stopped".
- After: `cargo test -p chess-engine`: every `test result` line `ok`, 0 failed.
- `cargo clippy -p chess-engine --all-targets -- -D warnings`: finished, no clippy findings
  (the only warning shown is the `chess-rules` build script's ECO table count).
- `cargo fmt -p chess-engine --check`: clean.

## Not run, not covered

- `chess-app` tests and the gateway cancel path (chess-app not touched).
- A cancel for a background request that is queued (same code path; no dedicated test).
- Left as is `[INF]`: in the gateway, a cancel arriving from another thread after the handle is
  registered but before `search` is first polled is still lost. The window has no `await` in it.
