# B23 App Core G2 diagnostic and estimate spike

**Bead:** `chess-a0r.3.204.1`  
**Profile:** read-only Engineer/diagnostic; no code or Beads status/assignee changes.  
**Git HEAD:** `ac10bb6a0ebab06585f6016260b6363c64a66f11` (`git rev-parse HEAD`); this identifies the commit only, not a clean source snapshot.  
**Gate:** G2 remains pending for implementation; no approval is made by this spike. `.204.18` remains the human ownership/mapping decision before implementation.

## Findings

### Build checks [RAN]

Ran both commands with no changes made by this spike to source or manifests. The checkout was dirty at check time: pre-existing modifications were present in `crates/chess-app/src/core.rs`, `crates/chess-app/src/core/tests.rs`, and `crates/chess-app/src/session.rs`. Thus the HEAD SHA identifies the commit but does not alone reproduce the checked worktree state. These source changes were preserved.


| Command | Exit | Result |
|---|---:|---|
| `cargo check --offline -p chess-app` | 101 | `could not compile chess-app (lib) due to 110 previous errors`; all are `dead_code` promoted by `-D warnings`. |
| `cargo check --offline -p chess-app --features test-support` | 101 | Same 110 `dead_code` errors and same terminal compiler summary. |

Both profiles emitted byte-identical output. The complete output is preserved once at `.pm/CR-AppCore-G2-work/evidence/cargo-check-output.txt` (SHA-256: `a6489c5bfebf03f4d4d0312bc2df99048758f0965b576fd8f79f7e2bf559a9a5`). The compiler output has 110 error diagnostic records per profile; where rustc combines multiple unused methods/items into one diagnostic, the inventory below retains the combined diagnostic heading and names every listed item. There are no observed type, borrow, syntax, or dependency-resolution errors preceding the dead-code failure. The two profiles currently do not differ in this diagnostic inventory.

### Complete diagnostic inventory and task ownership [OBS]

All entries are unused/never-constructed diagnostics. The file and symbol lists below inventory the rustc diagnostic headings from both checks (the lists are identical). `Part A` means lifecycle/public Core and its supporting engine/diagnostic wiring; `Part B` means protocol/`FrontEndSession` routing in the approved `.3.14a` slice. The compiler observes unused items, not their intended future consumer; these ownership labels are the estimate's source-based mapping.

| Source | Diagnostic headings | Diagnostic items | Mapping |
|---|---:|---|---|
| `crates/chess-app/src/analysis/flags.rs` | 7 | `INACCURACY_FROM`, `MISTAKE_FROM`, `BLUNDER_FROM`, `Assessment`, `assess`, `favours`, `flag_for_loss` | Unrelated ownership: analysis flag feature, excluded from this CR. |
| `crates/chess-app/src/analysis/worker.rs` | 32 | `HEARTBEAT_EVERY`, `IDLE_TICK`, `BACKOFF_START`, `BACKOFF_CAP`, `SEARCH_TIME`, `WorkerClock`, `TokioClock`, `TokioClock::new`, `WorkerStore`, `WorkerStartError`, `StopReport`, `WorkerHandle`, combined methods `wake`, `wake_signal`, `request_stop`, `stop`, `start`, `new_owner`, `is_stopping`, `stop_signal`, `poll_slot`, `is_transient`, `Backoff`, `Backoff::next_delay`, `Deps`, `Worker`, `Lease`, `Halt`, `Fault`, `JobEnd`, `Evaluation`, `Line`, `Line::replay`, combined `Worker` methods (`run`, `stopping`, `enqueue`, `idle`, `pause`, `heartbeat_result`, `beat`, `hold`, `hold_read`, `back_off`, `read`, `write`, `run_job`, `evaluate`, `evaluate_position`, `engine_version`), `failure_code` | Part A: `.204.5` starts worker and `.204.7` stops/joins it. Worker itself is existing functionality, not a new implementation target. Only the worker's currently disconnected lifecycle entry/use sites are reached by lifecycle wiring. |
| `crates/chess-app/src/convert.rs` | 2 | `personality_to_engine`, `uci_range_from_engine` | `uci_range_from_engine` is Part A startup (`.204.5`); `personality_to_engine` remains unrelated until a real call site is shown. |
| `crates/chess-app/src/core.rs` | 26 | `CoreEngine`, `Host`, `Phase`, `CommandClass`, `Refused`, `LifecycleError`, `permits`, `Admission`, `SessionAdmission`, `SessionAdmission::registry`, `Running`, `Heartbeat`, combined `Heartbeat::start`/`stop`, `Parts`, `Inner`, `ShutdownReport`, `Lifecycle`, combined `Lifecycle` associated items (`open`, `phase`, `watch_phase`, `admit`, `admit_sessions`, `job_queued`, `create_fresh_store`, `restore_backup`, `shutdown`), `shutdown_parts`, `publish_ready`, `run_to_end`, `start`, `start_services`, `ensure_roster`, `stop`, `deregister` | Part A: `.204.2` factory conformance, `.204.3` public Core types/adaptation, `.204.5` startup/recovery and `.204.7` shutdown. `.204.6` owns the added recovery-success/next-start-fails behavior. |
| `crates/chess-app/src/gateway.rs` | 27 | `CancelMode`, `DrawDecision`, `ContextError::{Unavailable, Transient}`, `AUDIT_CAPACITY`, `ActiveProfile`, `PlannedComputerMove`, `plan_computer_move`, `AuditDecision`, `AuditEntry`, `AuditLog`, combined `AuditLog::{append, mark_engine_failure}`, `lock_audit`, `lock_active`, `SearchRegistration`, `GameContextProvider`, `LiveGameProvider`, `AnalysisUsedSink`, `EngineFactory`, `EngineGateway`, combined `EngineGateway` associated items (`new`, `request`, `prepare_background_analysis`, `request_with_id`, `prepare_request`, `search_authorized`, `analysis_engine_version`, `audit`, `cancel`, `computer_move`, `computer_draw_decision`), `draw_decision`, `position_for`, `validate_and_normalize`, `EnginePurpose::{tag, game_id}`, `priority_for`, `policy_action`, `analysis_action` | Part A for `EngineFactory`/factory conformance and gateway activation through startup; Part B for protocol command/query dispatch that calls existing gateway behavior. The unreferenced engine game/search implementation is not itself a new scope item. |
| `crates/chess-app/src/protocol.rs` | 8 | `Query`, `Reply`, `LegalMove`, `QueryFailure`, `FrontEndSession`, combined `FrontEndSession::{new, query}`, `legal_moves`, `internal_failure` | Part B: `.204.8` protocol catalog and `.204.11` queries; dispatcher and session command use in `.204.9`/`.204.10`. |
| `crates/chess-app/src/recovery.rs` | 1 | `CoreRecovery::restore_and_open_store` | Part A `.204.5`/`.204.6` recovery flow. |
| `crates/chess-app/src/session.rs` | 7 | `Message::{MarkAnalysisUsed, Shutdown}`, combined `SessionHandle::{context, game_snapshot, shutdown, mark_analysis_used}`, combined `SessionRegistry::{on_job_queued, shutdown}`, `context_error`, `stored_game_context`, `context_of`, `imported_context` | Part A `.204.5`/`.204.7` for registry lifecycle and worker integration; Part B `.204.9`–`.204.11` for session command/query routing and gateway context providers. `imported_context` is not assumed reachable in Part A. |

No Part A/Part B diagnostic is evidence that the symbol should be made public. The intended fix is to establish the approved call paths; do not use lint caps, `allow`/`expect` attributes, or broad visibility as a diagnostic workaround. The seven `analysis/flags.rs` items and `personality_to_engine` are outside the proposed scope absent a proven in-scope caller; `.204.13` should report them if still emitted instead of silently expanding scope.

## Prerequisite inspection [OBS]

### EngineFactory / FakeEngine

- `EngineFactory` is crate-private, has an associated `Handle`, sync engine acquisition methods, and an async trait `version` method at `gateway.rs:220-238`. This does not match accepted SDD §11.10.2, which calls for an object-safe factory returning `AppEngine` and a crate-private version accessor on `AppEngine`.
- Production `EnginePool` implements that current contract at `gateway.rs:241-275`.
- The `FakeEngine` implementation is inside gateway's tests at `gateway.rs:779-797`; it also defines `type Handle` and `async fn version`, so it requires adaptation under §11.10.2. Other test factories are also present (`AcquisitionFailureFactory` nearby; `TestEngine` in `analysis/worker/tests.rs:496`). The SDD explicitly says worker `TestEngine` must adapt to `FakeEngine` behaviors, and that insufficient FakeEngine behavior must be raised rather than introducing an unapproved third variant or changing `chess-engine` (§11.10.2, lines 1842-1848).
- `core.rs:37-45` currently adds `CoreEngine::shutdown_pool` as a separate async trait, while `Host::Engine` requires it (`core.rs:47-59`). SDD §11.10.3 requires a synchronous object-safe factory method returning an App-owned, awaitable shutdown handle tied to that factory. This is an observed conformance gap and justifies `.204.2`; no change is made here.
- `chess-app/Cargo.toml` declares `test-support = ["chess-engine/test-support"]`. No dependency change is part of this spike.

### DD-APP-16 diagnostic prerequisite

- `diag.rs` is absent: `rg --files crates/chess-app/src` contains no such file; `lib.rs:4-13` declares the existing modules and none named `diag`.
- Existing `protocol.rs:97-102` emits a correlation ID and reason through `tracing::error!` for internal query failures, and worker code has existing tracing events; this is not evidence that the approved startup diagnostic log/file behavior of DD-APP-16 exists.
- SDD §11.10.1 explicitly states UT-APP-53 log checks need the DD-APP-16 log and that `diag.rs` is absent; a public `open_default` without it is a recorded deviation. The same SDD section requires cleanup/log flushing on recovery-success/start-failure. Therefore `.204.4` is a genuine predecessor to `.204.5` and `.204.6`, not an optional cosmetic task.
- No startup diagnostic implementation, rotation behavior, or actual UT-APP-53 execution was verified in this read-only spike.

## Proposed B23 task estimates and dependencies [ESTIMATE]

Ranges below are re-estimates from the current 110-error baseline, observed source seams, and listed acceptance scope. They are active engineering hours for the task, exclude human/SA waiting time, and exclude the completed `.204.1` spike. Low confidence: no implementation prototype was run. Dependencies are taken from the B23 draft Beads graph and sequencing note; they remain proposed and blocked by `.204.18`.

| Bead | Proposed range | Evidence-based scope / dependencies |
|---|---:|---|
| `.204.2` | 3–5 h | `EngineFactory`, `AppEngine`, FakeEngine/test factory conformance and object-safe shutdown handle; depends on `.204.18` (and `.204.1` is now complete as this spike). |
| `.204.3` | 2–4 h | Public Core/config/state/errors and narrow exports; depends on `.204.18`; blocks `.204.8` and `.204.5`. |
| `.204.4` | 3–5 h | Startup diagnostic module and focused privacy/field tests under DD-APP-16; depends on `.204.18`; blocks `.204.5`. Estimate includes designing against the accepted logging contract, but no new dependency is presumed. |
| `.204.5` | 4–6 h | Wire production startup/recovery, worker readiness, first roster and Store ownership; depends on `.204.2`, `.204.3`, `.204.4`, `.204.18`; reuses closed `.3.184`. |
| `.204.6` | 3–5 h | Teardown, closed state/refusal, retained recovery report, reopen path after recovery success then start failure; depends on `.204.5` and `.204.18`. |
| `.204.7` | 3–5 h | Ordered shutdown and factory handle through public Core; depends on `.204.2`, `.204.5`, `.204.18`. |
| `.204.8` | 3–5 h | Part A protocol types/catalog and contract/serialization tests; depends on `.204.3`, `.204.18`; blocks `.204.9`–`.204.11`. |
| `.204.9` | 3–5 h | Setup command dispatcher/session routes; depends on `.204.5`, `.204.8`, `.204.18`; `.204.10` is sequenced after it to avoid shared-dispatcher edits. |
| `.204.10` | 3–5 h | Recovery and game command routes; depends on `.204.5`, `.204.6`, `.204.8`, `.204.9`, `.204.18`. |
| `.204.11` | 4–6 h | Part A queries, game and global subscriptions, snapshot/gap/lag/unsubscribe semantics; depends on `.204.5`, `.204.8`, `.204.18`. |
| `.204.12` | 2–4 h | `ServerStopping` on global stream during shutdown; depends on `.204.7`, `.204.11`, `.204.18`. Any stream dependency requires separate vetting/review before adding it. |
| `.204.13` | 4–6 h | Named integration tests and both profile/build evidence, diagnostics mapping and per-finding closure readiness; depends on `.204.6`, `.204.7`, `.204.9`, `.204.10`, `.204.12`, `.204.18`. |

**Implementation subtotal:** 37–61 h, excluding spike and review/PM. The approved 4–7 h review/PM range includes `.204.14` independent SWE review, `.204.15` SA review, and `.204.16` PM package, yielding **41–68 h before contingency**. Applying the approved plan’s 20% contingency gives approximately **49–82 h** (rounded). The approved v0.2 estimate was **43–68 h including contingency**. This is a proposed estimate impact comparison only; it does not change Beads estimates, the approved baseline estimate, B23, or the plan. Human decision latency and `.204.17` Brian gate remain excluded as in the plan. These are planning ranges, not commitments.

## Legacy mapping, overlaps, and reachability [OBS]/[INF]

| Existing issue | Proposed target(s) | Current overlap/reachability and constraint |
|---|---|---|
| `.3.12.6` — B20 lifecycle implementation, in progress and assigned SWE | `.204.2`–`.204.7`, `.204.13` only to the extent its acceptance evidence covers lifecycle | Its source areas overlap the open modified `core.rs`, `core/tests.rs`, and `session.rs` in this worktree. Fresh checks show those modules' current lifecycle seams are unreachable from crate roots in both profiles. This does not establish the old assignment is inactive or that work is abandoned. Do not supersede, reassign, or close before Brian's `.204.18` decision. |
| `.3.182` — B20 Core/protocol implementation, in progress and assigned SWE | `.204.3`, `.204.8`–`.204.12`, `.204.13` | Protocol and dispatcher source areas are likewise currently unused in normal and `test-support` library checks; future call paths should reach the mapped symbols. Existing in-progress edits overlap files, so simultaneous ownership is a concrete coordination risk. `.204.18` decides whether there is any stale-work mapping. |
| `.3.183` — recovery succeeds, following start fails | `.204.6` (with `.204.5`, `.204.4` prerequisites) | Direct behavioral overlap with `.204.6`; not independently dispatched until ownership/mapping is settled. SDD §11.10.1 adds teardown/logging specifics. |
| `.3.12.11` — open Major build finding | `.204.13` evidence, with fixes in whichever mapped task owns each in-scope diagnostic | Both fresh checks fail with 110 errors; therefore it is reachable and unmet now. Close only if its own acceptance criteria pass on the normal package build and relevant tests. Out-of-scope diagnostics need explicit disposition; do not broaden implementation silently. |
| `.3.172` — startup definitions / EngineFactory divergence | `.204.3` for public types; `.204.2` for EngineFactory, plus `.204.13` evidence | The types amendment and factory conformance are distinct design items; current code confirms the EngineFactory mismatch. Existing assignment/supersession remains Brian's decision. |
| `.3.173` — `.3.14a` before Part B / split protocol | `.204.8`–`.204.12`; build evidence in `.204.13` | The `.204.9`/`.204.10` dispatcher overlap is explicitly addressed by sequencing `.204.10` after `.204.9`. Part B `.3.14b` is excluded. Current protocol module is query-only and crate-private; this does not make the full future contract reachable yet. |
| `.3.174` — recovery success then startup failure behavior | `.204.6` | Direct duplicate behavior scope. Keep the existing acceptance trace and map only after `.204.18`. |
| `.3.175` — atomic first-launch roster | `.204.5` consuming closed `.3.184`; `.204.13` verifies integration | `.3.184` is closed and its close evidence states Store atomicity/race/fault checks passed, while explicitly excluding parent App build. Do not duplicate or reopen Store work. Current Core `ensure_roster` remains unused in the package build; reaching it is `.204.5`. |

The B23 plan itself says `.3.12.6`/`.3.182` status and assignee are not proof of abandonment and delegates the reconciliation to `.204.18`. This spike makes no stale-ownership or supersession decision. No other existing task's ownership was adjudicated.

## Risks and unresolved questions

- **RSK-001 — source overlap/live ownership:** current working tree contains pre-existing modifications in Core, tests and session code, while legacy assignments remain in progress. Their authorship/current activity is not determined here. Human `.204.18` is a hard implementation hold.
- **RSK-002 — diagnostic reachability:** all 110 observed errors are dead-code errors; future wiring should remove many, but `.204.13` must rerun both exact profiles to find residuals and must not mask them. Scope is especially uncertain for diagnostics currently attached to broad `gateway.rs` logic.
- **OQ-001 — `FakeEngine` behavior coverage:** accepted SDD says adapt worker's `TestEngine` double to `FakeEngine` behaviors and stop if FakeEngine cannot express needed behavior. This spike inspected the contracts and usages, but did not establish that every test scenario is representable.
- **OQ-002 — logging implementation detail:** DD-APP-16 startup record fields/rotation and integration with current `tracing-subscriber` setup were not fully inspected or exercised. `.204.4` must use the approved SDD contract and must not invent a dependency or logging policy.
- **OQ-003 — residual out-of-scope errors:** only the implementation/integration pass can establish whether analysis flags and `personality_to_engine` have accepted callers in the approved CR. If not, record them as remaining errors for Brian/PM scope disposition.
- **Unverified:** no tests, builds beyond the two requested checks, `FakeEngine` contract tests, logging behavior, or implementation prototype were run. No Beads status/assignee was changed. No stale task was closed/superseded. No SA or human approval is asserted.

## Evidence and scope boundary

Inputs read: `.pm/CR-AppCore-G2-draft-2026-12-06.md`, `.pm/B23-baseline-record-2026-12-06.md`, `docs/design/SDD-chess-app.md` §§11.10–11.10.3, `crates/chess-app` source and manifest, and Beads `.3.12.6`, `.3.182`, `.3.183`, `.3.12.11`, `.3.172`–`.3.175`, `.3.184`, plus proposed `.204.2`–`.204.13` descriptions/dependencies. The currently modified source files and other existing modifications were preserved.

**Not done:** source/manifest/SDD/requirements edits; Beads status, assignee or dependency edits; code implementation; tests; dependency vetting; issue ownership reconciliation; self-approval.
