# B25 baseline record — export FrontEndKind for CoreConfig

## Approval and scope

Brian approved CR-AppCore-G2 option 1 on 2026-12-07: add `FrontEndKind` to exact SDD IFP-APP-06 and `.3.204.3` acceptance, with an SA SDD amendment first. The conflict was confirmed by independent SA review in `.pm/CR-AppCore-G2-work/front-end-kind-interface-review-2026-12-07.md`.

B25 modifies B24. It adds CR `.3.206`, decision `.3.206.2`, and SA task `.3.206.3`; updates `.3.204.3` acceptance and adds its dependency on `.206.3`. No source edit was made for `.204.3` before the decision.

## Baseline mechanics

- Dolt branch: `baseline-b25`.
- Local Dolt commit: `g4qh7fmg`.
- Snapshot: `.pm/baseline-b25.jsonl`, 621 issues.
- B24 remains preserved at `baseline-b24` / `.pm/baseline-b24.jsonl`; B23 and B22 remain preserved.
- `bd diff baseline-b25 HEAD`: no changes at checkpoint.
- `bd dep cycles`: none. New CR/decision/SA issues produced no `bd lint` warnings.
- Program `baseline_current=B25`; Phase 3 metadata is B25. `.204.3`, `.206`, `.206.2`, `.206.3` are B25.
- No remote Dolt sync, Git commit, or push.

## Impact

- The approved public API delta is one already-defined enum name and its existing variants: `FrontEndKind::{Cli, Server, Desktop}`. No config field shape, runtime behavior, dependency, stored format, or wire protocol changes.
- `.206.3` is estimated at 15 SA minutes. Estimated program effort including the existing 20% contingency moves from approximately 43.8–69.0 agent hours (B24) to 44.1–69.3 hours (B25); this remains within the stated contingency. Critical path addition: `.206.3` → `.204.3`.
- `.204.4` scope and acceptance remain carried forward unchanged. `.204.17` remains the final human G2 gate.

## Execution status

- `.206.2` decision is closed with Brian's exact approval comment. SA amendment `.206.3` and CR `.206` are closed after PM verification.
- `.204.3` remains blocked after the full SA review found runtime payload exports (`StoreProblem`, `BlockReason`, `CorrelationId`), a test-support Seams graph gap, and calibration signature uncertainty. B26 proposal `.pm/CR-AppCore-G2-public-type-closure-delta-2026-12-07.md` and deferred issues `.207/.207.1-.3` await Brian's decision. Dispatches 1/2/3 made no source edits.
- `.204.4` diagnostic code and focused tests are complete; PM independently reran 119 test-support tests successfully. Both normal and test-support `cargo check` still exit 101 with 133 `dead_code` diagnostics (20 new diagnostics from private `diag.rs` items awaiting production Core integration). The issue is blocked and unassigned pending a profile-check reevaluation after lifecycle integration/build verification `.204.13`. Evidence: `.pm/CR-AppCore-G2-work/diagnostics-evidence.md`.
- At B25 checkpoint Phase 3 had 156/206 child issues closed (75% as displayed by `bd epic status chess-a0r.3`); critical `.3.141` and major `.3.159` remain open and out of B25 scope.

## Next action

Continue SWE implementation and tests in `.204.3`, then the remaining B25 tasks through `.204.17`; do not commit or push application code or sync Dolt remotely.
