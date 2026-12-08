# CR-AppCore-G2 public type closure — proposed B26 delta

**Status:** APPROVED and BASELINED B26 on 2026-12-07  
**Baseline:** B26, modifying local B25  
**Affected work:** `.3.204.3`, test-support interface for `Seams`, SDD IFP-APP-06  
**Source work:** `.204.3` is blocked before source edits.

## Decision requested

Choose one interface resolution so Core implementation can proceed without another piecemeal export decision. Recommendation: **option 1, close the runtime and test-support graph with one B26 delta**.

## Evidence

The approved SDD says IFP-APP-06 is the exact root export list.

- IFP-APP-01/§11.10.1 use `StoreProblem` in `CoreState::NeedsRecovery` and `BlockReason` in `OpenError::Blocked`; both are needed to distinguish the specified variants.
- `OpenError::Internal.id` is `CorrelationId`, currently a crate-private type without a public rendering operation. SA recommends an opaque newtype, no public constructor or raw-value accessor, and stable decimal `Display` formatting; decimal is a new contract detail requiring approval.
- The test-support `Seams` fields use `EngineFactory`, `TimeSource`, and `Rng`, but the exact export list omits them. `EngineFactory` returns crate-private `AppEngine` and `EngineShutdownHandle`; exporting the trait alone would not make the graph usable. SA recommends an opaque, feature-gated test-support builder instead of exporting engine internals.
- IFP-APP-06 also lists calibration types, but the SDD leaves their signatures incomplete (OQ-APP-011). B26 would include a bounded signature inventory; it would not authorize calibration behavior changes. Any separate gap found remains separately tracked and does not block the Core API task.
- Independent SA review: [.pm/CR-AppCore-G2-work/core-public-type-closure-review-2026-12-07.md](CR-AppCore-G2-work/core-public-type-closure-review-2026-12-07.md).

## Options

1. **Recommended: close the runtime graph and use an opaque test-support builder.** Add `StoreProblem`, `BlockReason`, and opaque `CorrelationId` to IFP-APP-06, including approved decimal display behavior. Replace direct external construction of `Seams` with a feature-gated builder that supplies fake engine, temporary store, clock, and RNG controls required by front-end fixtures. Add an SA contract amendment, a SWE builder task, and then resume `.204.3`. Planning estimates: SA 30–60 minutes; SWE 2–4 hours; total baseline effort increase including 20% contingency about 3–6 hours. Current B25 estimate 44.1–69.3 hours becomes approximately 47.1–75.3 hours. No production dependency or runtime behavior changes.
2. **Resolve runtime types only; defer test-support.** Add the three runtime names and correlation rendering rule, then resume `.204.3`. Leave test-support Core construction blocked and create a later change request before external front-end fixture consumers rely on it. This is faster now but leaves the accepted test-support interface unusable and requires another baseline change.
3. **Export the complete seam graph.** Make the engine factory and all signature dependencies public behind `test-support`. This could expose engine handles, errors, personalities, priorities, domain traits, and other lower-crate types; SA estimates 45–90 minutes plus 4–8 SWE hours. This has the broadest API and is not recommended.

## Recommended B26 task sequence

1. SA task: amend IFP-APP-06 and specify the runtime error/state exports, CorrelationId rendering, and opaque test-support builder contract; inventory calibration signatures without expanding behavior scope. Estimated 60 minutes (planning midpoint).
2. SWE task: implement/test the approved opaque test-support builder and front-end fixture construction. Estimated 180 minutes (planning midpoint).
3. Resume `.3.204.3` with updated acceptance for `StoreProblem`, `BlockReason`, `CorrelationId`, `FrontEndKind`, `StoreUnavailableCause`, and `BackupFailureCause`; depend on the SA amendment and builder task.

Keep `.204.2` closed. Its factory implementation is not reopened by this change. Keep `.204.4` out of this delta. The final human G2 gate `.204.17` remains unchanged.

## Impact against B25

- B25 remains preserved. Approval would add a CR, human decision, SA task, and SWE task, and update `.204.3` acceptance/dependencies under local B26.
- No completed `.204.3` code is invalidated; there are no source edits from its three paused dispatches.
- Option 1 changes the consumer-facing test-support construction surface, but adds no production dependency, stored format, protocol behavior, or release-build API.
- No Git commit/push or remote Dolt sync is proposed.

## Tracker/process check

At draft review, `bd dep cycles` is clean; targeted `bd lint` reports no warnings for `.207` or its children. `bd find-duplicates` found only existing generic/similar issue pairs and no duplicate for `.207`. `bd diff baseline-b25 HEAD` shows the four deferred `.207` issues and expected execution holds on `.204.3`/`.204.4`; no approved B25 task acceptance or dependency was changed. No in-progress task or source edit is associated with the proposal.

## Recommendation

Approve option 1. It resolves the Core runtime types and test-only Core construction boundary in one change-control step, while keeping engine implementation types internal. SA confidence is high that the B25 lists are incomplete; the exact fixture controls need to be specified in the B26 amendment before SWE edits.

## Approval record

Brian replied “Approve option 1 (Recommended)” on 2026-12-07. B26 adds the SA contract task `.3.207.2` and SWE test-support builder `.3.207.3`, and updates `.3.204.3` acceptance/dependencies. Local Dolt branch `baseline-b26` points to commit `46gpll8f`; snapshot `.pm/baseline-b26.jsonl` contains 625 issues. B25 remains preserved. No remote Dolt sync, Git commit, or push.
