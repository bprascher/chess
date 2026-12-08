# `.207.3` Opaque Test Core Builder Evidence

## Change record

- Beads task: `chess-a0r.3.207.3`, B31 / B28 carry-forward.
- Mode/stance: Build, Engineer.
- Authority: B26 approved the exact feature-gated `test_support::{TestCoreBuilder, TestCore, FaultPlan}` contract; SA contract `.207.2`; implementation follows SDD IFP-APP-01 and IFP-APP-06.
- Classification: G1, a test-support interface within the existing App Core component and already approved public feature surface. No new runtime behavior or dependency was introduced. PM verification pending.

## Implementation

With `test-support` enabled, `chess-app::test_support` re-exports the opaque `TestCoreBuilder`, `TestCore`, and Store `FaultPlan`. The module declaration is feature-gated and is not included in the default root `pub use` list.

The builder creates an isolated temporary data directory by default and removes it with the fixture; `with_data_dir` selects a caller-owned path. It can install a Store `FaultPlan`, set initial monotonic/wall milliseconds, and choose a deterministic `SplitMix64` seed for the test Core's roster seed. It constructs a private fake-engine Core without locating or spawning an engine process. `TestCore::core()` borrows the normal public `Core`; `advance_clock` advances its monotonic and wall clocks using saturating arithmetic. The fault guard and temporary directory remain owned by the opaque fixture and are dropped in cleanup order.

`CoreEngine` wraps the existing production `EnginePool` path and the feature-only fake path behind the existing private `EngineFactory` contract. In the default build only the real variant exists. No engine, clock, RNG, Store `DataDir`, or factory types are exposed.

If a FaultPlan cannot be installed, `build` opens the existing diagnostic writer, allocates a correlation ID from it, writes only the static code `test_fault_install_failed`, and returns the existing `OpenError::Internal` with that ID. The lower-layer install error, failpoint name and path are not logged or exposed.

## Changed files for this task

- `crates/chess-app/src/core.rs` — feature-gated test host configuration, fake factory variant, manual clock, private temp-directory owner, and opaque builder/fixture implementation.
- `crates/chess-app/src/test_support.rs` — feature module re-exports only the approved builder, fixture, and FaultPlan names.
- `crates/chess-app/src/lib.rs` — `pub mod test_support` exists only under `#[cfg(feature = "test-support")]`; the default root curated export list is unchanged.
- `crates/chess-app/tests/test_support_builder.rs` — public API test sources for controls, default and caller-selected data directory, Core access/shutdown, feature/root export boundary, and safe FaultPlan install failure mapping.

No Cargo manifest, dependency version, protocol source, or Store source was changed for this task. The existing feature forwarding in `Cargo.toml` was already present for `.204.6` fault-injection coverage.

## Acceptance status

| Criterion | Status | Evidence |
|---|---|---|
| Approved opaque builder, TestCore, FaultPlan support and required controls match SDD | Implemented; test execution deferred | Public items are gated in `test_support`; builder supports isolated/custom directory, Store FaultPlan, initial monotonic/wall values, RNG seed, async build; fixture exposes `core()` and `advance_clock()`. Fake engine and clock implementation remain private. |
| Builder/API test sources are present | Present; not compiled or executed | `tests/test_support_builder.rs` covers the feature API and public Core path. Test build stops at library dead-code diagnostics before compiling test targets. |
| FaultPlan installation errors carry a valid diagnostic ID without details | Implemented; execution deferred | The builder allocates the ID from `DiagnosticLog` and emits a static code. A test source checks nonzero ID and verifies the log omits the invalid failpoint name and path. |
| Test-support API absent from default root exports | Met by source structure; normal profile attempted | `lib.rs` gates the module with `feature = "test-support"`; no builder/FaultPlan names are in the default root `pub use` list. The integration source also checks this boundary. |
| Formatting and normal/test-support build attempts captured; no suppressions or non-dead-code errors | Met `[RAN]` | Formatting/diff checks passed. Normal and support checks both stop at 91 dead-code errors, with no compiler error codes or non-dead-code diagnostics. No lint cap, allow, visibility widening, or dependency change was used. |
| API/builder test execution and clean supported profiles | Deferred to `.204.13` under B28 | No tests ran. `cargo test --no-run` is blocked while compiling the library because of the existing dead-code gate. |

## Validation results

| Command | Exit | Result |
|---|---:|---|
| `cargo fmt --all` | 0 | Formatting applied. |
| `cargo fmt --all -- --check` | 0 | Formatting check passed. |
| `git diff --check` | 0 | No whitespace errors. |
| `cargo check --offline -p chess-app --message-format=short` | 101 | 91 dead-code errors; no non-dead-code errors. Capture: `/private/tmp/b31-2073-normal2.log`. |
| `cargo check --offline -p chess-app --features test-support --message-format=short` | 101 | 91 dead-code errors; no non-dead-code errors. Final capture after the diagnostic-ID correction: `/private/tmp/b31-2073-support-id-fix.log`. |
| `cargo test --offline -p chess-app --features test-support --test test_support_builder --no-run` | 101 | Library compilation stops on the same 91 dead-code errors before the integration target is compiled. Capture: `/private/tmp/b31-2073-builder-test-build2.log`. |

No API or builder tests were executed. B28 assigns actual test execution and supported-profile verification to `.204.13`, after integration. No test pass is claimed.

## Sequencing and limits

- This builder unblocks a behavioral public-boundary shutdown regression for `.204.7`; it does not alter `.204.7` acceptance or dependency metadata. PM may resume `.204.7` to add that regression.
- No `.204.13` dependency or tracker status was changed by this implementation.
- No public constructor, engine-factory access, Store seam, or timeout/report API was added.
- No finite shutdown-bound claim is made.
- PM verification and B28 integration testing remain pending; no self-approval or Beads closure is claimed.
