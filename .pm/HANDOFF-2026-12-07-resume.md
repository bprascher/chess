# Handoff — Phase 3 / B25

## Goal

Finish Phase 3. User wants implementation and tests prioritized, Beads updated as work proceeds, and asked for this handoff before the 5-hour limit. Delegation to PM/SE/SA/SWE is authorized.

## Current baseline and decisions

- Local B25 approved by Brian on 2026-12-07 under CR `.3.206` option 1: add `FrontEndKind` to exact IFP-APP-06 and `.204.3` acceptance.
- Current B26 branch `baseline-b26`, Dolt commit `46gpll8f`, snapshot `.pm/baseline-b26.jsonl` (625 issues); B25/B24/B23/B22 preserved. No remote Dolt sync, Git commit, or push.
- B25 record: `.pm/B25-baseline-record-2026-12-07.md`; current record: `.pm/B26-baseline-record-2026-12-07.md`.

## Immediate work

- SA task `.3.206.3` and CR `.206` are closed after PM verification. SDD IFP-APP-06 exports the already-defined `FrontEndKind::{Cli, Server, Desktop}`; evidence: `.pm/CR-AppCore-G2-work/front-end-kind-sdd-amendment-evidence.md`.
- Brian approved B26 option 1. SA `.3.207.2` is ready; SWE `.3.207.3` depends on it; `.3.204.3` depends on both. B26 proposal `.pm/CR-AppCore-G2-public-type-closure-delta-2026-12-07.md` and review `.pm/CR-AppCore-G2-work/core-public-type-closure-review-2026-12-07.md` define the contract.
- `.3.204.4` is blocked and unassigned pending `.204.13` build verification. DD-APP-16 implementation/evidence are complete; PM reran test-support lib suite (119/119 passed). Normal and test-support `cargo check` both exit 101 with 133 `dead_code` diagnostics, including 20 new private diagnostic items not yet reachable through production Core. Reevaluate after lifecycle integration/build task `.204.13`; do not claim profiles are clean. Evidence `.pm/CR-AppCore-G2-work/diagnostics-evidence.md`.

## B24 completed

- CR `.3.205` option 1 approved and B24 baseline recorded; SA SDD cause-type amendment `.205.2` closed. Named cause types and IFP-APP-06 exports are in the SDD.
- B24 record `.pm/B24-baseline-record-2026-12-07.md`; interface package `.pm/CR-AppCore-G2-interface-delta-2026-12-07.md`.

## Limits and checks

- Do not alter unrelated dirty worktree changes; the workspace has broad pre-existing Phase 3 edits.
- No public widening beyond approved IFP-APP-06, no lint suppressions, no dependency changes without review, and preserve shutdown liveness limit without a finite shutdown-bound claim.
- `bd dep cycles` was clean at B25 checkpoint. `bd diff baseline-b25 HEAD` was empty. B25 baseline record has current snapshot/count and evidence.
- Final G2 human gate `.3.204.17` remains pending. Phase 3 `bd epic status chess-a0r.3`: 156/206 closed (75%) after adding the B25 CR/decision/task.

## Resume sequence

1. Read this file and `.pm/B25-baseline-record-2026-12-07.md`; run `bd prime`.
2. Dispatch SA `.207.2`, verify and close it; dispatch SWE `.207.3`, verify and close it; then resume `.204.3`.
3. Reevaluate `.3.204.4` profile checks after `.204.13`; continue implementation and tests through `.204.17` once `.204.3` is unblocked.
