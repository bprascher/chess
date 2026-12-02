# Independent Code Review — App A REV-004

**Stance:** Reviewer, independent of the implementation author.  
**Scope:** G1 EngineGateway acquisition-failure audit change, Beads `chess-a0r.3.12.16`; review task `chess-a0r.3.12.17`.  
**Intent:** `.pm/CHG-APP-A-REV-004-G1-proposal.md`; System Architect desk approval `.pm/APP-A-REV-004-G1-review-2026-12-01.md`.  
**Baseline:** B10.  
**Verdict:** APPROVE for this scoped implementation; this is not GATE-114, G2/G3, or App A completion approval.

## Baseline and tool runs

- `[RAN] cargo test -p chess-app --features test-support --lib gateway::tests` — passed, **18 passed; 0 failed; 23 filtered out**.
- `[RAN] rustfmt --check crates/chess-app/src/gateway.rs` — passed (exit 0).
- `[RAN] cargo test -p chess-app --features test-support --no-fail-fast` — failed before test execution (exit 101), `chess-app` compilation stopped on 35 denied dead-code diagnostics from App A modules not yet wired through Core. This is the separately tracked REV-002 limitation; it is not evidence against the isolated gateway tests and is not claimed fixed here.
- `[RAN] cargo clippy -p chess-app --features test-support --lib --tests -- -D warnings` — failed (exit 101): the library build reports 43 dead-code errors, and the test build reports 10 other lint errors. The output includes `gateway.rs:267` (`type_complexity`) and `gateway.rs:1144` (`expect_used`); neither location is in the reviewed acquisition-failure logic. Because `gateway.rs` is untracked in this shared worktree, a clean version-control diff against the task start is unavailable; I do not attribute those existing-file diagnostics to this change.
- Tool versions: `rustc 1.99.1 (58cf8f9c3 2026-10-13)`; `cargo 1.99.1 (5f94df478 2026-08-27)`; `rustfmt 1.10.0-stable (58cf8f9c35 2026-10-13)`.

The shared worktree contains unrelated uncommitted changes. The scoped task reports changes only in `gateway.rs`; a filesystem modification-time check during the task found no other file under `crates/chess-app` modified in the task window. Since the file is untracked, this cannot substitute for a clean commit diff.

## Gate check

The Architect approved the proposal at engineering G1, limited to `chess-app::EngineGateway`, reusing `AuditDecision::EngineFailure` and the existing `EngineError` path. The reviewed implementation preserves those limits: no signature, protocol, audit schema, Store contract, cross-crate interface, dependency, or concurrency changes were observed in the reviewed paths. The SA conditions require one failure audit entry, the same error, no `Allowed` entry, and no search for acquisition failures; existing success, denial, and search-failure behavior must remain intact.

## Findings

**No findings within the reviewed REV-004 scope.**

Observed acquisition handling:

- Analysis factory error appends one `EngineFailure` and returns the original error at `gateway.rs:329-334`.
- Computer-move factory error appends one `EngineFailure` and returns the original error at `gateway.rs:437-445`.
- Computer-draw factory error appends one `EngineFailure` and returns the original error at `gateway.rs:526-534`.
- Successful acquisition still appends `Allowed` before search at `gateway.rs:337` and `:447-448` / `:536-539`.

The factory double returns `EngineError::SpawnFailed` and tracks acquisition calls (`gateway.rs:731-765`). Each new test checks the returned `SpawnFailed`, a single acquisition call, zero searches, one audit entry, the expected purpose, and `EngineFailure`: analysis (`:934-958`), computer move (`:1314-1378`), and computer draw (`:1436-1493`). Because each test asserts exactly one entry and that entry is `EngineFailure`, an additional `Allowed` entry would fail the test. The 18-test reviewer run also exercised the existing engine-search failure, denial, cancellation, and successful computer-move/draw tests.

## Conformance statement

The project profile requires standard Rust checks with warnings treated as errors and CERT-informed review practice; it makes no CERT conformance claim for Rust. No MISRA, AUTOSAR, or formal CERT conformance claim is made here. The scoped change introduces no unsafe Rust or dependencies. Rustfmt passed; the Clippy invocation did not pass because the partial App A crate currently has dead-code and other lint diagnostics. I manually reviewed the three changed error branches and their tests only; this is not a whole-crate conformance audit.

## Test adequacy assessment

The failure-injection tests exercise each acquisition entry point with an `EngineFactory` double, not a mock of `EngineGateway`. Assertions cover propagated error variant, one factory call, exactly one audit entry with the expected purpose and `EngineFailure`, and zero engine searches. Existing tests in the same run cover success, denial, and a failure after search begins. The focused evidence supports the approved behavior.

## Limits

- The normal package test and full App A integration tests cannot execute until REV-002 Core wiring is completed; no claim is made for those tests.
- Clippy could not provide a clean crate-wide result; no linter or conformance claim is inferred from the focused tests.
- Mutation testing, coverage measurement, sanitizers, and failure behavior for EngineError variants other than `SpawnFailed` were not run. The production match handles all `EngineError` values through the same branch, but the test double exercises only `SpawnFailed`.
- No source was edited in this Reviewer stance. No human gate was passed. GATE-114, CR-44 G2, and whole App A acceptance remain open.
