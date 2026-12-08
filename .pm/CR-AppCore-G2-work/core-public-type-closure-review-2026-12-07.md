# B25 public Core type-closure review

**Mode:** Architecture review, Review Board stance. **Scope:** SDD Core API closure against exact IFP-APP-06 exports, before `.3.204.3` source work. **Baseline:** B25. **Gate:** GATE-APP-CLOSURE-01, R1 (estimated score 8: blast 2, reversibility 1, novelty 1, regulatory 0, cost 2, data 0, coupling 2). This is a public Rust API contract affecting three front ends; no runtime or persistence behavior is assessed.

## Finding FND-APP-CLOSURE-01 — Core error/state graph is incomplete

**Severity: Major.** IFP-APP-06 §4.7.1 (SDD lines 405–408) calls the curated root `pub use` list exact. Its Core row names `CoreState` and `OpenError` and the two cause enums, but omits three named public field/payload types specified in §11.10.1 (starting at line 1790):

| Missing root name | Consumer operation required by contract | Evidence |
|---|---|---|
| `StoreProblem` | Match `CoreState::NeedsRecovery(problem)` and distinguish `Missing` from `Corrupt`. | IFP-APP-01 line 368; §11.10.1 OpenError mapping says `NeedsRecovery(Missing/Corrupt)`. |
| `BlockReason` | Match `OpenError::Blocked(reason)` and distinguish schema-too-new, another version running, and backup failure. | §11.10.1 line ~1805 field mapping and failure table. |
| `CorrelationId` | Receive and retain `OpenError::Internal { id }`, and render the same identifier when presenting/supporting a diagnostic. It should be opaque to consumers: no public constructor or mutable/raw numeric access. | §11.10.1 line ~1805 defines `id: CorrelationId`; source `crates/chess-app/src/diag.rs:57` is currently `pub(crate) struct CorrelationId(u64)` with a private field and no `Display`. |

**Recommended representation for `CorrelationId`:** public opaque newtype with a private `u64` field; provide a stable, read-only `Display` representation (decimal rendering of the numeric ID is the smallest extension consistent with the current representation), and no public construction API. The SDD currently specifies neither formatting nor a consumer rendering method, so decimal is a recommendation requiring explicit acceptance in the B26 delta, not an existing contract. Consumers need to match/transport the ID and display it; they do not need to construct it or inspect its numeric value.

No other omissions were found **inside the Core runtime error/state graph**. `StoreUnavailableCause` and `BackupFailureCause` are named and listed; nested fields are standard scalar/String/`std::io::ErrorKind` types. `FrontEndKind` is already present in B25. `BuildInfo.protocol_version: u32` has no additional type dependency; its constant/value behavior belongs to later protocol work and is outside this closure finding.

## Finding FND-APP-CLOSURE-02 — Test-support `Seams` graph is also not closed

**Severity: Major before external test consumers use `Core::open`.** IFP-APP-01 §4.7.1 (SDD lines 354–356, 363) exposes `Seams` fields typed as `Arc<dyn EngineFactory>`, `Arc<dyn TimeSource>`, and `Arc<dyn Rng>`, plus `DataDir`. IFP-APP-06 lines 412–415 lists `Seams`, `Core::open`, and a proposed helper returning `Arc<dyn EngineFactory>`, but does not name `EngineFactory`, `TimeSource`, or `Rng` in its exact list. `DataDir` is explicitly an intentional exception: the SDD says the test helper returns it and it is not root-re-exported.

The current source makes this more than a missing-export-row issue: `EngineFactory` is `pub(crate)` (`crates/chess-app/src/gateway.rs:221`), and its signatures expose `AppEngine` and `EngineShutdownHandle`, both crate-private (`crates/chess-app/src/seams.rs:15`, with uses in `gateway.rs:221–232`). The SDD’s §11.10.2–.3 (lines 1830–1859) explicitly says the visibility/interface must be settled before `Seams`/`Core::open` become public, then specifies `AppEngine` returns and a factory-supplied shutdown handle; those decisions do not themselves make the types reachable from external test crates. Simply adding `EngineFactory` to the root list does not produce a usable external trait-object contract. `TimeSource` and `Rng` are domain traits; external implementations would also need names and a supported construction path.

This is a separate test-support boundary, not another omission from the runtime Core error/state graph. IFP-APP-06 also lists calibration names (`CalibrationPlan`, `CalibrationReport`, `CalibrationError`) but the SDD presents no current `crates/chess-app/src/calibration.rs` implementation to inspect; their nested public field/variant closure is therefore unverified and must be included in the same contract-resolution task before claiming the entire test-support API is closed. The coherent choices are: (1) specify and export the complete test-only seam graph, including the types needed to implement/return factory methods; or (2) make `Seams` opaque and expose supported test-support constructors/builders that hide internal return types. Option 1 is broader public surface. Option 2 changes the interface shape and needs design/consumer impact analysis. The current exact-list contract and current crate visibility cannot both support the described external `fake_engine_factory() -> Arc<dyn EngineFactory>` without one of these resolutions.

## Recommendation and change control

Prepare a **B26 change request against B25** before editing SDD or `.204.3` acceptance: B25 fixes the exact root interface and `.204.3` is explicitly paused on the newly discovered names. The smallest coherent delta for the Core runtime graph adds exactly `StoreProblem`, `BlockReason`, and `CorrelationId` to the Core IFP-APP-06 row and specifies the opaque ID display operation. In the same CR, resolve the test-support Seams contract (export the whole usable graph or replace it with an opaque supported helper); do not silently export only `EngineFactory`.

Impacts: update `.204.3` acceptance/API contract checks to cover the approved Core graph and the chosen test-support contract; add a preceding SA SDD amendment task and dependency, leaving `.204.3` blocked until that task is accepted. Add no source work until the interface baseline is approved. A narrow three-name SDD-only amendment is estimated at 15–30 SA minutes (opinion, not measured); the Seams redesign/export scope is unestimated pending the option selected. No evidence here supports changing runtime behavior, dependencies, or protocol-version work.

### Review Board verdict

**Rework before `.204.3` implementation.** IFP-APP-06 is internally inconsistent with IFP-APP-01/§11.10.1 for the three runtime names and with the test-support Seams signatures. B25 cannot be treated as authorizing extra root items because its exact-list rule is explicit. Human approval is required for B26 baseline scope and the CorrelationId rendering contract.

**Not analyzed:** implementation design beyond the stated visibility facts; error mapping behavior; the later protocol-version constant; non-Core exports unrelated to the Core and test-support type graphs. No source, SDD, or Beads changes were made for this review.
