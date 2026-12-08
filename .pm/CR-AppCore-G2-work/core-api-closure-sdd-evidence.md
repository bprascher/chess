# B26 `.3.207.2` — Core public API closure

**Baseline:** local B26. **Decision:** Brian approved CR option 1 (`.3.207.1`). **Stance:** Architect. This is an SDD amendment only; no source, dependency, or runtime behavior change.

## Changes

- `docs/design/SDD-chess-app.md` IFP-APP-01 now specifies the opaque feature-gated `TestCoreBuilder`/`TestCore` fixture API. It configures an internal fake engine, isolated temporary store or caller path, optional `FaultPlan`, initial monotonic/wall clock values, and deterministic RNG seed; the returned harness exposes `core()` and clock advancement. It does not expose `Seams`, `EngineFactory`, `AppEngine`, `EngineShutdownHandle`, `TimeSource`, `Rng`, or `DataDir`.
- IFP-APP-06 lists `StoreProblem`, `BlockReason`, and `CorrelationId` in the exact Core root export row, and limits test-only names to the feature-gated `test_support::{TestCoreBuilder, TestCore, FaultPlan}` namespace. Calibration entries remain listed with an explicit bounded signature-inventory note.
- §11.10 startup definitions specify `StoreProblem::{Missing, Corrupt}`, all existing `BlockReason` variants and field types, and opaque `CorrelationId(u64)` with no public constructor/accessor and stable decimal `Display`.
- §11.10.1 records the B26 delta and the bounded calibration inventory. OQ-APP-011 remains open because public fields/variants of `CalibrationPlan`, `CalibrationReport`, and `CalibrationError` are not specified. This is an independent calibration contract gap; no calibration behavior was designed.
- DD-APP-17's test-support description now points to the opaque builder. The change log records CR-207/B26.

## Evidence

- Read the approved `.pm/CR-AppCore-G2-public-type-closure-delta-2026-12-07.md`, B26 baseline record, `.3.207.2` work order, and relevant SDD contracts/CT-APP-26/27/OQ-APP-011.
- Text assertions passed for runtime exports, exact `StoreProblem` variants, `BlockReason` field types, CorrelationId opacity/format, builder/FaultPlan names and controls, hidden implementation types, calibration gap, and B26 change-log entry.
- `git diff --check -- docs/design/SDD-chess-app.md .pm/CR-AppCore-G2-work/core-api-closure-sdd-evidence.md` passed.
- No tests or builds were run; no source was edited.

## Remaining limit

OQ-APP-011 is outside Core closure and remains open for a separate calibration contract decision. The SWE builder implementation and `.204.3` verification remain for their dependent tasks and PM review.
