# Core Startup and Recovery Evidence

Date: 2026-12-07  
Task: `chess-a0r.3.204.5`, B30 dispatch 1, Engineer stance  
Scope: production `Core::open_default`, `Core::state`, startup/recovery Store ownership, initial roster, and failure cleanup in the existing App Core component. No protocol routes, recovery command handlers, public exports, or Store changes are included.

## Authority and change classification

- `CHG-CORE-STARTUP-01`: implement the approved production host and open/state entry points on top of the existing crate-private `Lifecycle`; preserve the SDD startup order, roster atomicity, failure cleanup, and worker-ready-before-Ready condition.
- `GATE-CORE-STARTUP-01`: G2 public API implementation under the human-approved CR-AppCore-G2 v0.2/B23 scope; this task's accepted Core API and B30 verification allocation are baselined. Final program review and G2 completion remain pending.
- Inputs: B30 verification-sequence delta; SDD DD-APP-01, SEQ-APP-07, §11.10.1 and IFP-APP-01; closed `.3.184`, `.204.18`, `.204.2`, `.204.3`, `.204.4`; `.204.5` Beads acceptance.

## Implementation evidence

| Contract | Implementation and evidence |
|---|---|
| Production uses the configured Store and front-end identity | `ProductionHost::store_options` builds `StoreOptions` from `CoreConfig.data_dir`, `front_end.store_kind()`, and `build_version`. No Store crate files changed. |
| Production clock and OS random source are local to `chess-app` | `SystemTimeSource` provides monotonic elapsed milliseconds and wall-clock epoch milliseconds. `ProductionHost::roster_seed` gets four bytes from the already pinned `getrandom` dependency and maps source failure to an internal startup error. |
| Production engine factory follows the accepted EngineFactory boundary | `ProductionHost::engine` locates the configured/bundled binary and creates the `EnginePool` with `EngineConfig::default()` and `ProcessSpawner`. The factory is constructed after roster setup and does not spawn an engine process as part of construction. |
| Recovery and first-launch roster follow DD-APP-01/SEQ-APP-07 | Existing `Lifecycle::open_with_diagnostic` opens Store; Missing/Corrupt becomes `CoreRecovery` and a recovery state. A usable Store follows `start` → `ensure_roster` (existing Store-owned atomic `insert_roster_if_none`) → services → worker readiness. `Core::open_default` returns only after that method succeeds; `Core::state` maps the internal phase to the public state. |
| Startup errors carry the diagnostic correlation ID | The diagnostic logger's ID is returned alongside startup errors and used both by the logged `StartupFailed` event and `map_lifecycle_error`, so the public `OpenError::Internal` ID refers to that event. |
| Failure cleanup releases startup resources | If worker startup fails after factory creation, its factory-owned shutdown handle is awaited in a joined task. Existing `start` cleanup stops the process heartbeat and deregisters the process; dropping the failed open then releases its Store. The worker itself joins before reporting readiness failure. |

## Startup and recovery regression sources

The test-support gated `crates/chess-app/src/core/tests.rs` contains source coverage for first-launch roster creation/idempotence, two concurrent first launches inserting only one roster (CT-APP-39), Ready withheld until the worker readiness acknowledgement (CT-APP-35), missing-store recovery followed by fresh-store readiness, corrupt-store recovery/restore, and readiness failure cleanup. The readiness-failure assertion now also verifies the factory shutdown handle ran; it checks Store release and that process registration did not leak. These tests were not run in this task; B30 assigns their execution to `.204.13`.

## Changed files

- `crates/chess-app/src/core.rs`
- `crates/chess-app/src/core/tests.rs`
- `.pm/CR-AppCore-G2-work/startup-evidence.md`

No `lib.rs`, other component, dependency, lint, or visibility changes were made for this task. Existing shared edits were preserved.

## Verification

| Command | Exit | Result |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | Formatting passes. |
| `git diff --check` | 0 | No whitespace errors. |
| `cargo check --offline -p chess-app --message-format=short` | 101 | 91 diagnostics; all are `dead_code`, compiler summary: `could not compile chess-app (lib) due to 91 previous errors`. Capture: `/private/tmp/b30-core-startup-normal.log`. |
| `cargo check --offline -p chess-app --features test-support --message-format=short` | 101 | 92 diagnostics; all are `dead_code`, compiler summary: `could not compile chess-app (lib) due to 92 previous errors`. Capture: `/private/tmp/b30-core-startup-support.log`. |

The normal and test-support captures contain no non-`dead_code` compiler errors. The test-support profile has one additional dead-code diagnostic in `seams.rs` for the feature-only fake variant. Normal checks have 91 dead-code diagnostics, concentrated in `core.rs` (19), `journal_codec.rs` (18), `session.rs` (17), `gateway.rs` (10), `protocol.rs` (8), `setup.rs` (7), `resume.rs` (5), `recovery.rs` (4), `analysis/worker.rs` (2), and `convert.rs` (1). These remain visible; no lint caps, allow attributes, or visibility widening were used.

No test command was run. Under B30, `.204.13` owns execution of startup/recovery tests and supported profile verification after integration. The two compiler attempts above are task evidence, not passing profile verification.

## Acceptance status

| Criterion | Status | Evidence / limit |
|---|---|---|
| Core reports Ready only after required startup dependencies are ready | Implemented; test execution deferred | `Lifecycle::open_with_diagnostic` returns Ready only after `worker::start` receives its readiness acknowledgement. Existing CT-APP-35 source covers the gate; not run. |
| Recovery and roster behavior follow approved SDD | Implemented; test execution deferred | Missing/Corrupt enter recovery; roster creation uses existing atomic Store API; idempotent and concurrent-start test sources are present; not run. |
| Failure-cleanup and startup/recovery regression test sources are present | Present; execution deferred | Existing test-support cases cover startup readiness, failure cleanup, recovery and roster; failure test asserts factory shutdown and Store/process cleanup. `.204.13` must run them. |
| `cargo fmt` and diff checks pass | Met | Commands and exits recorded above. |
| Normal/test-support compiler attempts and dead-code diagnostics are captured with no lint caps, visibility widening, or non-dead-code errors | Met as a recorded attempt; both builds remain red on dead-code | Logs show 91/92 dead-code diagnostics and no other compiler errors. They are not claimed as passing builds. |

## Not verified / handoff

- Startup/recovery tests and supported profile verification have not been executed; `.204.13` owns them under B30.
- No reviewer pass or PM acceptance has occurred.
- The 91/92 remaining `dead_code` diagnostics require later integration to connect currently private implementation paths; this task added no suppressions or visibility workarounds.
- No Store implementation or schema was changed.
