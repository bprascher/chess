# Core Runtime API Implementation Evidence

Date: 2026-12-07  
Task: `chess-a0r.3.204.3`, B28 dispatch 5, Engineer stance  
Scope: runtime Core public types, typed startup-error mappings, and only the Core runtime root exports owned by `.204.3`. Protocol, session, calibration, lifecycle, and test-support exports remain owned by later tasks.

## Authority and gate

- `CHG-CORE-API-01`: implement the already baselined Core runtime public type/mapping contract and its curated root exports; no lifecycle, protocol, or builder scope. The B28 correction adds `getrandom.workspace = true` as a direct dependency from the already SDD-approved workspace pin 0.4.3; it adds no crate or version.
- `GATE-CORE-API-01`: G2 (external public interface), approver role human; approved under CR-AppCore-G2 v0.2 by Brian for local B23, with the specific API amendments approved in the B27 inputs. This is not a claim that final G2 completion or review has passed.
- The implementation follows the approved B27 task order and public type closure contract in `docs/design/SDD-chess-app.md` §§11.10.1, IFP-APP-01 and IFP-APP-06, plus `.pm/CR-AppCore-G2-work/core-api-closure-sdd-evidence.md`. B28 dispatch 5 corrects the UUID random source and this evidence artifact only.
- The parent work order records the human-approved CR-AppCore-G2 v0.2 scope and approved interface amendments. This report does not claim the overall G2 completion gate or independent review has passed.
- Change classification: G2, because it implements the approved crate public interface. The human approved the G2 change request; PM verification and the final G2 gate remain pending.

## Implementation and contract mapping

| Approved contract | Implementation | Evidence |
|---|---|---|
| Opaque `Core`, public config/state and front-end kind | `Core`, `CoreConfig`, `CoreState`, `FrontEndKind`, `DataDirChoice`, and `DataDirSource` are defined in `crates/chess-app/src/core.rs`. `Core` has no lifecycle methods in this task. | Source inspection; external API contract test authored in `crates/chess-app/tests/core_api.rs` (blocked before target compilation; see checks). |
| Public `StoreProblem` and `BlockReason` variants | `StoreProblem::{Missing, Corrupt}` maps from `RecoveryProblem`; `BlockReason` carries the approved schema, version-running, or backup failure details. | Unit tests in `crates/chess-app/src/core/api_tests.rs` cover recovery states and Store mappings. Not executed because Cargo compilation stops on dead-code errors. |
| Opaque `CorrelationId` with stable decimal `Display` | Private `u64` field, no public constructor/accessor, decimal `Display`, redacted `Debug`; crate-local constructor for diagnostics. `diag.rs` uses this shared type instead of a duplicate. | Unit and integration contract tests authored; blocked before execution. |
| Named app-owned error causes and typed open errors | `StoreUnavailableCause`, `BackupFailureCause`, `OpenError`, and `ConfigError` match approved variants; Store paths and lower-crate errors are not retained in public fields. Unclassified open/lifecycle errors map to `OpenError::Internal { id }`; missing/corrupt map to recovery rather than an error. | Mapping and path-redaction assertions authored in `core/api_tests.rs`; blocked before execution. |
| Data directory and build metadata helpers | `resolve_data_dir` applies flag, `CHESS_DATA_DIR`, then `HOME`; `new_game_uuid` uses `getrandom::fill` and returns a UUIDv4 `GameId`; `BuildInfo` has the approved fields. | Version/variant and API assertions authored; blocked before execution. |
| Core runtime items owned by `.204.3` are explicitly re-exported | `lib.rs` exposes the named Core runtime items and `GameId`; internal implementation modules are private. Protocol, session, calibration, lifecycle, and test-support exports remain for their owning later tasks. | Source inspection and an authored root contract assertion; Cargo did not reach its compilation. |

`new_game_uuid` now fills 16 bytes using the approved `getrandom` 0.4.3 API and passes them to `uuid::Builder::from_random_bytes`. `getrandom.workspace = true` makes the already SDD-approved workspace-pinned dependency a direct `chess-app` dependency; the pin is 0.4.3, with no new crate or version. The `getrandom::fill` API returns `Result<(), getrandom::Error>`. Since the approved public signature returns `GameId` and has no error channel, OS-random-source failure is handled by a documented panic with a fixed message; it does not fall back to weaker bytes or expose the underlying OS error. The focused test asserts UUID version 4 and RFC 4122 variant. Tests were not run; under B28, executable package tests move to `.204.13`.

## Changed files

- `crates/chess-app/src/core.rs`
- `crates/chess-app/Cargo.toml` — uses the existing workspace-pinned `getrandom` dependency directly.
- `Cargo.lock` — records `getrandom` as a direct `chess-app` dependency; the locked version remains the existing 0.4.3.
- `crates/chess-app/src/diag.rs` — uses the single Core `CorrelationId` type.
- `crates/chess-app/src/lib.rs` — curated private-module/root-export surface.
- `crates/chess-app/src/core/api_tests.rs`
- `crates/chess-app/tests/core_api.rs`

All other dirty worktree changes were present before this task or belong to other work; they were preserved.

## Verification

Commands were run offline with `--message-format=short` where shown. No test body executed.

| Command | Exit | Observed result |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | Formatting check passed. |
| `cargo check --offline -p chess-app --message-format=short` (B28 UUID source correction) | 101 | Library compilation stopped on 187 `dead_code` diagnostics. No non-dead-code diagnostic was present; this remains the existing profile blocker. Capture: `/private/tmp/b28-core-api-check.log`. |
| `cargo check --offline -p chess-app --features test-support --message-format=short` (post-correction PM capture) | 101 | Library compilation stopped on 187 `dead_code` diagnostics before tests; no tests ran. Capture: `/private/tmp/b28-core-api-support.log`. |
| `cargo check --offline -p chess-app --message-format=short` | 101 | Library compilation stopped on 187 `dead_code` diagnostics; no non-dead-code diagnostic was present in the captured output. Capture: `/private/tmp/chess-app-core-api-normal.log`. |
| `cargo check --offline -p chess-app --features test-support --message-format=short` | 101 | Library compilation stopped on the same 187 `dead_code` diagnostics; no non-dead-code diagnostic was present in the captured output. Capture: `/private/tmp/chess-app-core-api-support.log`. |
| `cargo test --offline -p chess-app --features test-support --no-fail-fast --message-format=short` | 101 | Library compilation stopped on 187 source `dead_code` diagnostics and 4 test-only `dead_code` diagnostics. No tests ran. Capture: `/private/tmp/chess-app-core-api-test.log`. |
| `cargo test --offline -p chess-app --features test-support --test core_api --no-run --message-format=short` | 101 | Cargo stopped while compiling the library on 187 `dead_code` diagnostics; the integration target itself was not reached. Capture: `/private/tmp/chess-app-core-api-integration.log`. |

### Diagnostic delta

The durable pre-task inventory recorded 133 `dead_code` diagnostics in both normal and test-support checks (`.pm/CR-AppCore-G2-work/diagnostics-evidence.md`). Current normal and test-support checks each record 187 source diagnostics: **net +54**. The current unit-test build has those 187 source diagnostics plus 4 test-only diagnostics. This change set made the previously public implementation modules private to comply with IFP-APP-06's exact curated export rule while their consumers are not yet connected by the remaining lifecycle/protocol tasks. The added records therefore report currently unreachable implementation symbols; they are not treated as unrelated baseline. No broad visibility or lint suppression was added. Once later work connects those paths, the dead-code inventory must be reevaluated.

## Acceptance status

| Criterion | Status | Evidence / limitation |
|---|---|---|
| Core-runtime subset of IFP-APP-06 matches the approved SDD table | Implemented; compilation not verified | Source definitions and `lib.rs` were inspected. API test target could not compile because the library build is rejected by the known `dead_code` profile. Protocol, session, calibration, lifecycle and test-support export rows are not claimed by `.204.3`. |
| Typed error mapping matches approved contract | Implemented; tests not run | Mapping functions and tests are present. No compiled/test evidence due the library failure. |
| No test-support builder implementation, unlisted public items, allow attributes, or unapproved runtime behavior | Observed satisfied by this change | No builder/lifecycle methods added; no allow attributes or unapproved dependency changes added. The B28-approved direct use of workspace-pinned `getrandom` does not change its version. Full compiler/API surface verification remains blocked. |

## Not verified / handoff

- Unit and integration API tests were **not run**; they are moved to `.204.13` under B28. The captured package checks stop during library compilation on dead-code diagnostics, before tests execute. No test is reported as passing.
- External integration target compilation is not verified; Cargo fails in the library first.
- No reviewer pass or PM acceptance has occurred. No coverage, clippy, or security scan was run.
- The 187 source dead-code diagnostics and 4 test-only diagnostics remain unresolved. Their reachability and source attribution should be reevaluated as the later Core lifecycle tasks connect the implementation.
- Overall CR-AppCore-G2 final approval remains pending; this implementation report is evidence for PM verification only.
