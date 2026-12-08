# CR-AppCore-G2 protocol verification sequence — local B31 delta

**Baseline modified:** B30; local B31  
**Affected tasks:** `.3.204.8`, `.3.204.13`  
**Authority:** PM decision under Brian’s standing delegation rule (2026-12-07)

## Reason

The approved Part A protocol catalog belongs to the same `chess-app` crate whose normal and test-support builds currently stop on denied `dead_code` diagnostics during Core integration. `.204.8` requires passing serialization/contract tests, which cannot execute until the crate is integrated and buildable.

## Decision — Option 1

Keep the exact approved protocol catalog and all serialization/contract test requirements. `.204.8` owns protocol implementation and test sources, formatting, source/contract checks, and captured normal/test-support compiler attempts with diagnostics mapped and no lint caps or visibility widening. `.204.13` executes the protocol serialization/contract tests with the existing Core API, builder, startup/recovery, and diagnostics suites after integration.

No protocol semantics, runtime behavior, API, requirements, architecture, design, dependency, or estimate changes. This affects only `chess-app`.

## Impact

- `.204.8` remains the implementation owner; `.204.13` runs its authored tests downstream.
- No dependency changes, new issues, or work outside the current B23 G2 scope.
- The G2 gate and independent reviews are unchanged.

## Baseline record

PM selected Option 1 under Brian’s standing decision rule and recorded local B31. B30 is preserved. Protocol tests and supported build checks remain mandatory in `.204.13`.
