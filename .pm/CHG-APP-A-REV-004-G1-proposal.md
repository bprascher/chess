# CHG-APP-A-REV-004 — Record engine-pool acquisition failures in gateway audit

**Status:** proposed; GATE pending System Architect desk review  
**Component:** `chess-app::EngineGateway` only  
**Finding:** `chess-a0r.3.12.13` / FIND-APP-A-REV-004

## Goal

When an engine factory cannot provide an analysis or computer-side engine, the gateway records the failed attempt before returning the existing `EngineError`. The caller still receives the same error and no search is invoked.

## Gate classification

Q1 no (one existing component); Q2 no (no required or provided signature or error mapping change); Q3–Q8 no; Q9 yes (observable audit behavior within the component). **GATE: G1, System Architect approval required, PENDING.**

## Proposed design

For each engine acquisition site in `request_with_id`, `computer_move`, and `computer_draw_decision`, replace early `?` propagation with an explicit `match`. On acquisition error, append one `AuditDecision::EngineFailure` entry, then return the same error. On success, keep the existing allowed audit entry before search. Do not record both an allowed and failure entry for acquisition failure.

## Tests

Add factory doubles that fail `analysis` and `computer_side`. Assert the call returns the same engine failure, audit contains exactly one entry with `EngineFailure`, and no engine search occurs. Exercise both computer move and draw decision acquisition paths.

Test-only implementation is present in `crates/chess-app/src/gateway.rs` (three focused tests); it currently fails as expected because the production paths return before appending an audit entry. `[RAN]` `cargo test -p chess-app --features test-support --lib acquisition_failure -- --nocapture`: 0 passed, 3 failed; all three observe an empty audit log (`left: 0`, `right: 1`).

## Interfaces and rollback

No public interface, Store contract, data format, dependency, ownership, concurrency, or deployment change. If the focused tests reveal that an acquisition failure cannot be represented by the existing audit outcome, stop and return for a new design review. Rollback is a local revert of the gateway match arms and their tests; no stored data migration is involved.

## Evidence

- `[OBS]` `EngineFactory::{analysis,computer_side}` already return `Result<Handle, EngineError>`.
- `[OBS]` `AuditDecision::EngineFailure` and `AuditLog::append` already exist.
- `[RAN]` `cargo test -p chess-app --features test-support --no-fail-fast` currently fails before tests on 35 denied dead-code diagnostics; no feature test ran.
- `[RAN]` Focused unit tests compile using `--lib` and fail for the targeted behavior as described above; no dead-code lint override was used.

## Approval

System Architect: **PENDING**. No implementation started. No gate is passed by the engineer.
