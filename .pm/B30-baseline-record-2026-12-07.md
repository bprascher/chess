# B30 baseline record — Core startup verification sequence

## Authority and scope

The PM selected Option 1 of CR `.3.211` under Brian’s standing decision rule on 2026-12-07. B30 modifies B29 and only reallocates when `chess-app` startup/recovery tests execute.

- `.204.5` owns startup/recovery implementation, regression test sources, formatting, source/contract checks, and captured normal/test-support compiler attempts with diagnostics mapped and no suppressions.
- `.204.13` executes the startup/recovery regression tests with the already assigned Core API, builder, and diagnostics suites after integration.
- All behavior, tests, supported profile checks, and prior G2 reviews remain required. No runtime, API, requirements, architecture, design, dependencies, estimates, or component ownership changed.

## Baseline mechanics

- Local Dolt branch: `baseline-b30`.
- Snapshot: `.pm/baseline-b30.jsonl` (633 issues).
- B29 preserved at `baseline-b29`.
- `bd dep cycles`: clean.
- `bd diff baseline-b30 HEAD`: clean immediately after baseline creation.
- No remote Dolt sync or Git commit/push.

## Current execution

- `.204.3` closed after PM inspection of implementation/evidence; API tests remain unexecuted and are mandatory in `.204.13`.
- `.204.5` is ready for startup/recovery implementation under B30.
- `.204.13` acceptance now includes `.204.5` regression tests.
- `.204.8` protocol catalog and other implementation tasks remain open; their own tests and verification remain mandatory.
- Final G2 gate `.204.17` remains unchanged.
