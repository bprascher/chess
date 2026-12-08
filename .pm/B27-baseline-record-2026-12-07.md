# B27 baseline record — Core API implementation order

## Approval and scope

Brian approved option 1 on 2026-12-07 for CR `.3.208`: keep B26 scope and estimates, implement runtime Core types in `.3.204.3` before the dependent test-support builder `.3.207.3`, and narrow acceptance to each task's deliverable. This corrects an impossible build order identified before source edits.

B27 modifies B26. The approved order is `.3.207.2` (closed SA contract) → `.3.204.3` (Core runtime public API) → `.3.207.3` (opaque test-support builder). `.204.3` retains its other already satisfied prerequisites. No task, public API, runtime behavior, or estimate was added.

## Baseline mechanics

- Local Dolt baseline branch: `baseline-b27-final` (current B27 pointer; `baseline-b27` is the initial pointer created before the final runtime-only acceptance boundary was recorded).
- Snapshot: `.pm/baseline-b27.jsonl` (627 issues).
- `bd dep cycles`: none.
- `bd diff baseline-b27-final HEAD`: execution-only change to `.3.204.3` (`dispatch_n=4`) after dispatch preparation; plan fields match the baseline.
- B26 remains preserved at `baseline-b26`; no remote Dolt sync or Git commit/push.

## Execution readiness

- `.3.204.3` is open and ready for SWE; its acceptance is limited to runtime Core types, exact curated exports, typed error mapping and API contract tests. It does not implement the test-support builder.
- `.3.207.3` is open and depends on `.3.204.3`; it implements the approved opaque `TestCoreBuilder`/`TestCore`/`FaultPlan` support after runtime types exist.
- CR `.3.208` is closed after approval and baseline recording. Decision `.3.208.1` records Brian's exact choice.

## Monitoring note

Three earlier dispatches of `.3.204.3` paused before source edits because the builder contract depended on Core types the same task was meant to create. PM recorded this as a plan/input defect; B27 corrects the order. Dispatch 4 uses the corrected boundary. The independent issue `.3.204.4` remains blocked pending `.3.204.13` build verification, and final human G2 gate `.3.204.17` remains pending.
