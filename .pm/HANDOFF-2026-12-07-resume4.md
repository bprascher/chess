# Phase 3 handoff — 2026-12-07 (B28 decision pending)

## Goal and direction

Finish Phase 3. Brian prioritizes implemented and tested code and asked to minimize unnecessary CR/document churn. Use Beads as requested (“Update beads as you go”). No Git commit/push or remote Dolt sync without explicit authority.

## Approved plan state

- Program `chess-a0r`; Phase 3 `chess-a0r.3` baseline B27.
- B27 approved option 1 on CR `.3.208`: Core runtime API `.204.3` before test-support builder `.207.3`; scope and estimates unchanged.
- Baseline pointer `baseline-b27-final`; authoritative snapshot `.pm/baseline-b27.jsonl`. B26 remains preserved.
- B27 change CR `.3.208` closed; no cycles.

## B27 implementation status

- SWE implemented `.204.3` source/test deliverable in `crates/chess-app/src/core.rs`, `diag.rs`, `lib.rs`, `src/core/api_tests.rs`, and `tests/core_api.rs`; evidence `.pm/CR-AppCore-G2-work/core-runtime-api-implementation-evidence.md`.
- `cargo fmt --all -- --check` passed. Normal/test-support Cargo checks fail before tests execute on 187 source dead_code diagnostics (133 before, +54); test build additionally has 4 test-only diagnostics. No non-dead-code errors found; no tests ran; no suppression was added.
- This reveals a dependency loop: `.204.3` blocks `.204.5`/`.204.8`; their Core/protocol integration feeds `.204.13`; package tests cannot compile before that integration.
- `.204.3` is now blocked and unassigned pending a human decision. Do not close or re-dispatch it before the decision.

## Decision package awaiting Brian

- Deferred CR `.3.209`; decision `.3.209.1`.
- Review: `.pm/CR-AppCore-G2-test-verification-sequence-delta-2026-12-07.md`.
- Recommended option 1: local B28 keeps all API/test/build requirements, lets `.204.3` and later `.207.3` close on verified source contracts, authored tests, formatting, and honest blocked build evidence; moves actual Core API and builder test execution to existing `.204.13` after integration; adds `.207.3` as `.204.13` prerequisite. No runtime API/scope/estimate change.
- Option 2 keeps B27 unchanged and leaves the path blocked pending an alternate design that removes dead_code failures without suppression or public widening.
- Do not apply B28 acceptance/dependency changes until Brian explicitly approves. If option 1 is approved, record local B28, update `.204.3`, `.207.3`, `.204.13`, then resume SWE work.

## Other constraints and status

- `.204.14` independent implementation review and `.204.17` human G2 gate remain later.
- `.204.4` diagnostics implementation is complete but blocked pending `.204.13` build verification; prior focused support suite was 119/119, but that predates this runtime API work.
- Shared worktree contains many unrelated dirty Phase 3 files. Preserve them.

## Latest monitoring check

- `bd epic status chess-a0r.3`: 158/209 children closed (75%); overall program 13/30, Phase 4 1/14, Phase 5 0/10.
- No implementation task is in progress. The only open Phase 3 item tagged B27 in the ready queue is parent CR `.3.207`; it is not a dispatchable engineering task. Other ready Phase 3 issues carry older baselines (B16/B19/B24/B21 or no baseline), so do not dispatch them under B27 without checking/approving carry-forward change control.
- `.3.204.3` is blocked/unassigned pending `.3.209.1`. `bd dep cycles` remains clean.
