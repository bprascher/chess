# CR-AppCore-G2 startup verification sequence — local B30 delta

**Baseline modified:** B29; local B30  
**Affected tasks:** `.3.204.5`, `.3.204.13`  
**Authority:** PM decision under Brian’s standing delegation rule (2026-12-07)

## Reason

The `chess-app` crate currently fails before tests execute because private implementation items trigger 187 denied `dead_code` diagnostics while the approved Core implementation is being integrated. `.204.5` requires startup failure cleanup to be verified, so requiring executable tests in this task would recreate the dependency loop already resolved for `.204.3`, `.204.4`, and `.207.3`.

## Decision — Option 1

Keep all startup/recovery behavior and regression coverage mandatory. `.204.5` owns the implementation, focused regression test sources, formatting, source/contract checks, and captured normal/test-support compiler attempts with diagnostics mapped and no lint caps or visibility widening. `.204.13` executes the startup/recovery regression tests with the other approved Core tests after integration restores a buildable crate.

Add `.204.5` startup/recovery regression tests to `.204.13` acceptance. No test is waived, no runtime/API/design/requirements change is made, and no dependency or estimate changes. This affects only the `chess-app` component.

## Impact

- No source is changed by this CR; only verification allocation changes.
- `.204.5` remains the implementation owner; `.204.13` remains downstream of `.204.5` and runs the tests after integration.
- No dependency cycle or added work item is required.
- The G2 gate and independent reviews remain unchanged.

## Baseline record

PM selected Option 1 under Brian’s standing decision rule and recorded local B30. B29 is preserved. Startup/recovery tests remain mandatory and must pass in `.204.13` before the Core integration gate.
