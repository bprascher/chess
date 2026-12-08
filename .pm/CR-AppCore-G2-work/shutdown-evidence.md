# `.204.7` Ordered Core Shutdown Evidence

## Change record

- Beads task: `chess-a0r.3.204.7`, B31 carry-forward, dispatch 5.
- Mode/stance: Build, Engineer.
- Classification: G1, behavior/API wiring within the approved App Core component and public IFP-APP-05 surface. PM verification pending.
- Design trace: SDD IFP-APP-05 and §11.10.3; factory-owned `EngineShutdownHandle` from `.204.2`; existing lifecycle shutdown and startup work from `.204.5`.

## Implementation and order

The public `Core::shutdown(&self, deadline: Duration)` delegates to the existing lifecycle shutdown and keeps the SDD's unit return type. It does not expose the internal `ShutdownReport`.

The existing lifecycle path preserves the approved order: it publishes `ShuttingDown` first to close admission; requests worker stop and drains admitted commands; suspends sessions and joins the worker; awaits the factory-provided engine shutdown handle; then stops heartbeat, deregisters process ownership, and drops Store. The Store remains alive while the factory handle is awaited. Failure reporting and the existing deadline semantics remain unchanged; no finite shutdown bound is claimed.

## Changed files

- `crates/chess-app/src/core.rs` — public unit-returning shutdown wrapper around the existing ordered lifecycle shutdown.
- `crates/chess-app/tests/core_shutdown_contract.rs` — external-crate compile contract and behavioral public-boundary source. It builds an opaque fake-engine `TestCore`, calls `Core::shutdown` through the normal public API, and expects `CoreState::Closed`, without locating or spawning an engine process.
- `crates/chess-app/src/core.rs` — corrected the module header to reflect the existing public shutdown facade.

Existing private order regressions remain in `core/tests.rs`, including `ut_app_42_shutdown_closes_admission_drains_it_and_releases_in_order`, `fnd_clr_05_pool_shutdown_panic_is_reported_to_every_caller`, and `fnd_aw_04_the_join_is_awaited_past_the_deadline_and_survives_a_dropped_caller`. They verify admission closure, worker/session ordering, Store liveness during factory shutdown, release afterward, and failure reporting at the lifecycle boundary.

## Acceptance status

| Criterion | Status | Evidence |
|---|---|---|
| Admission closes first | Present in existing implementation; runtime test not run in this dispatch | `Lifecycle::shutdown` publishes `Phase::ShuttingDown` before spawning/awaiting teardown. `ut_app_42...` and `fnd_clr_03...` are the private regression sources. |
| Sessions and worker join before factory engine shutdown | Present in existing implementation; runtime test not run in this dispatch | `stop` joins `worker.stop` and `sessions.shutdown` before awaiting `engine.shutdown_handle()`. Existing private ordering regression checks worker release before pool shutdown. |
| Store remains alive until the handle completes | Present in existing implementation; runtime test not run in this dispatch | `stop` retains `store` across the awaited factory handle and only then stops heartbeat/deregisters/drops Store. `ut_app_42...` checks `(0 worker refs, Store held)` at pool shutdown and Store release after return. |
| B22 private regressions pass through public boundary | Behavioral public-boundary source present; execution deferred | `core_shutdown_contract.rs` builds a Core with the accepted opaque test-support builder and calls public `Core::shutdown`, then asserts public state is `Closed`. Existing private B22 regressions remain intact for detailed admission, join, factory-handle and Store-lifetime ordering. `.204.13` is the execution authority. |

## Validation

| Command | Exit | Result |
|---|---:|---|
| `cargo fmt --all` | 0 | Formatting applied. |
| `cargo fmt --all -- --check` | 0 | Formatting check passed. |
| `git diff --check` | 0 | No whitespace errors. |
| `cargo check --offline -p chess-app --message-format=short` | 101 | Blocked by 91 `dead_code` errors; no non-dead-code compiler errors. Capture: `/private/tmp/b31-2047-dispatch5-normal.log`. |
| `cargo check --offline -p chess-app --features test-support --message-format=short` | 101 | Blocked by 91 `dead_code` errors; no non-dead-code compiler errors. Capture: `/private/tmp/b31-2047-dispatch5-support.log`. |
| `cargo test --offline -p chess-app --features test-support --test core_shutdown_contract --no-run` | 101 | Blocked while compiling the library by the same 91 `dead_code` errors; the integration test did not compile or execute. Capture: `/private/tmp/b31-2047-dispatch5-contract.log`. |

The public-boundary test and existing lifecycle regressions were not executed. The library dead-code gate prevents compilation of the test target. No test pass is claimed.

## Limits and handoff

- No protocol file, Store source, dependency, visibility, or lint setting was changed.
- The `Core::shutdown` wrapper exposes no internal report or factory handle.
- The external test uses the accepted `.207.3` builder; actual execution remains in `.204.13` under B28.
- No finite shutdown time bound is claimed; the existing liveness finding remains open.
- No self-review or Beads closure is claimed. PM verifies code, test source, and remaining `.204.13` integration coverage.
