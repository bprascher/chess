# Phase 3 handoff · 2026-12-06 · B23 App Core implementation active

## Verified state

- Program `chess-a0r` has `baseline_current=B23`. B23 is local; B22 remains preserved. No Git commit/push or remote Dolt sync occurred.
- G1 `.190.5` passed with condition: retain the SA liveness limit, make no finite shutdown-bound claim, and keep `.3.159` open. `.3.141` Critical and `.3.159` Major remain open/out of scope.
- CR-AppCore-G2 v0.2 is approved and locally baselined B23. Spike `.3.204.1` is closed with output at `.pm/CR-AppCore-G2-work/estimate-spike.md` and compiler evidence at `.pm/CR-AppCore-G2-work/evidence/cargo-check-output.txt`.
- Brian chose option 1 for `.3.204.18`, confirming inactive B20 SWE assignments and approving the exact mapping. `.3.12.6`, `.3.182`, and `.3.183` were superseded with mapped B23 successors; inactive assignees were cleared after the decision; existing worktree changes were preserved. Finding `.3.200` is closed with reconciliation evidence.
- `.3.204.2` is closed after PM verification. Implementation is in `gateway.rs`, private `seams.rs`, `core.rs`, `lib.rs`, and app tests. Evidence: `.pm/CR-AppCore-G2-work/engine-factory-evidence.md`. PM independently reran `cargo test --offline -p chess-app --features test-support --lib --no-fail-fast`: 115 passed; `cargo fmt --check` and `git diff --check` passed.
- Normal and test-support `cargo check` remain exit 101 with 113 `dead_code` diagnostics. Evidence compares pre-task 110 to current 113: four private `seams.rs` reachability diagnostics added, obsolete `CoreEngine` diagnostic removed. The four are expected until Core integration, must be re-evaluated at `.204.13`, with no lint suppression or broad visibility.
- `.3.204.3` is now `in_progress`, claimed by `software-engineer`, `dispatch_n=1`. Work order is in Beads comments. Scope: accepted Core public types, curated exports, and related API tests in `core.rs`/`lib.rs`; output `.pm/CR-AppCore-G2-work/core-types-evidence.md`. Diagnostics `.204.4` and protocol work remain undispatched.
- `bd dep cycles`: none. Targeted `bd lint` passed for `.204.3` and `.204.4` before dispatch. Preserve all existing dirty worktree edits. Do not commit/push/sync.

## Next action

Monitor SWE task `.3.204.3`; verify exact IFP-APP-01/06 surface, error mapping/API contract tests, and build evidence independently before closure. Then dispatch `.204.4` in sequence. Preserve independent SWE review `.204.14`, SA review `.204.15`, PM package `.204.16`, and Brian human final G2 gate `.204.17`.
