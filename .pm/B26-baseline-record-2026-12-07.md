# B26 baseline record — close App Core public type graph

## Approval and scope

Brian approved CR-AppCore-G2 option 1 on 2026-12-07: add the missing runtime payload exports, specify opaque `CorrelationId` with stable decimal `Display`, replace the unusable public test-support `Seams` field graph with a feature-gated opaque builder, and update `.3.204.3`. The independent SA review is `.pm/CR-AppCore-G2-work/core-public-type-closure-review-2026-12-07.md`; the approved plan is `.pm/CR-AppCore-G2-public-type-closure-delta-2026-12-07.md`.

B26 modifies B25. It adds CR `.3.207`, decision `.3.207.1`, SA task `.3.207.2`, and SWE task `.3.207.3`. It updates `.3.204.3` acceptance and dependencies. `.204.2` remains closed. Calibration receives a bounded signature inventory only; a separate gap is tracked separately and does not authorize calibration behavior changes.

## Baseline mechanics

- Dolt branch: `baseline-b26`.
- Local Dolt commit: `46gpll8f`.
- Snapshot: `.pm/baseline-b26.jsonl`, 625 issues.
- B25 remains preserved at `baseline-b25` / `.pm/baseline-b25.jsonl`; B24/B23/B22 also remain preserved.
- `bd diff baseline-b26 HEAD`: no changes at checkpoint.
- `bd dep cycles`: none. Targeted `bd lint` reports no warnings for `.207` or its children.
- Program `baseline_current=B26`; Phase 3 metadata is B26. `.204.3`, `.207`, `.207.1`, `.207.2`, `.207.3` are B26.
- No remote Dolt sync, Git commit, or push.

## Impact

- B26 adds 60 SA minutes and 180 SWE minutes. With the existing 20% contingency, the prior B25 estimate of about 44.1–69.3 agent hours increases by 3–6 hours to about 47.1–75.3 hours. These are planning estimates, not measured effort.
- Critical path: `.207.2` SA contract amendment → `.207.3` SWE test-support builder → `.204.3` Core types/errors/API tests.
- No production dependency, stored format, protocol behavior, or release-build API is added by the test-support builder; the runtime type exports are the approved Core contract delta.
- `.204.4` remains blocked pending profile-check reevaluation after `.204.13`. `.204.17` remains the final human G2 gate.

## Execution status

- `.207.1` is closed with Brian's exact approval comment. `.207.2` is open and ready for SA; `.207.3` is open but depends on `.207.2`.
- `.204.3` is open and depends on `.207.2` and `.207.3`. Its prior dispatches ended before source edits.
- `.204.4` diagnostics implementation is complete and 119 focused test-support tests pass, but both normal/test-support cargo checks exit 101 with 133 dead-code diagnostics, including 20 private diagnostic items awaiting production Core integration. The task remains blocked until `.204.13` build verification. Evidence: `.pm/CR-AppCore-G2-work/diagnostics-evidence.md`.
- Phase 3 had 156/206 children closed at the B25 checkpoint. Current count may change as B26 issues close.

## Next action

Dispatch `.207.2` to SA, verify the SDD contract amendment and bounded calibration inventory, then dispatch `.207.3` to SWE. After both pass PM verification, resume `.204.3`. Continue through `.204.17`; do not commit/push application code or sync Dolt remotely.
