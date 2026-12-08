# B31 baseline record — Core protocol verification sequence

## Authority and scope

The PM selected Option 1 of CR `.3.212` under Brian’s standing decision rule on 2026-12-07. B31 modifies B30 and only reallocates when `chess-app` protocol serialization/contract tests execute.

- `.204.8` owns the approved Part A protocol catalog, serialization/contract test sources, formatting, source/contract checks, and captured normal/test-support compiler attempts with diagnostics mapped and no suppressions.
- `.204.13` executes the protocol tests with the previously assigned Core API, builder, startup/recovery, and diagnostics suites after integration.
- All protocol behavior and tests remain mandatory. No requirement, architecture, design, runtime/API semantics, dependency, estimate, or component ownership changed.

## Baseline mechanics

- Local Dolt branch: `baseline-b31`.
- Snapshot: `.pm/baseline-b31.jsonl` (635 issues).
- B30 preserved at `baseline-b30`.
- `bd dep cycles`: clean.
- `bd diff baseline-b31 HEAD`: clean immediately after baseline creation.
- No remote Dolt sync or Git commit/push.

## Current execution

- `.204.5` startup/recovery implementation is in progress under B30; its tests remain required in `.204.13`.
- `.204.8` protocol catalog is ready under B31; its serialization/contract tests remain required in `.204.13`.
- `.204.13` remains the integrated run for the Core API (`.204.3`), diagnostics (`.204.4`), startup/recovery (`.204.5`), protocol (`.204.8`), and test-support builder (`.207.3`) suites. Other implementation tasks retain their own acceptance criteria.
- Final G2 gate `.204.17` and independent reviews remain unchanged.
