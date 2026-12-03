# Independent G1 Desk Review — App A REV-004 Proposal

**Review record:** Beads `chess-a0r.3.12.15`; reviewer stance: System Architect, independent of the Software Engineer proposal author.  
**Subject:** `.pm/CHG-APP-A-REV-004-G1-proposal.md`, engine acquisition failure audit behavior.  
**Baseline:** B10.  
**Disposition:** **G1 APPROVED for the scoped implementation described below.** This desk review does not approve GATE-114, any G2/G3 decision, or App A completion.

## Scope and gate classification

The proposed change is inside `chess-app::EngineGateway` only. It uses the existing `AuditDecision::EngineFailure` and existing `EngineError` return path. It changes no function signature, protocol/error mapping, Store contract, stored format, dependency edge, data ownership, or concurrency policy. `SWE-001` §3 classifies implementation within one crate and unchanged interfaces as **engineering gate G1**, with the System Architect as desk reviewer. Separately, the architecture-governance risk score is: blast radius 0, reversibility 0, novelty 0, regulatory/safety 0, cost 0, data sensitivity 1, cross-team coupling 0 = **1**, which is architecture risk tier **R0** under the 0–3 threshold. The audit contains internal identifiers and timestamps, so data sensitivity is conservatively scored 1. These are different scales: G1 is the required engineering approval; R0 is the architectural risk tier.

## Evidence reviewed

- Proposal `.pm/CHG-APP-A-REV-004-G1-proposal.md`.
- DD-APP-11 in `docs/design/SDD-chess-app.md`: the gateway owns engine access and appends audit entries; engine failures are returned as the existing engine error path.
- `crates/chess-app/src/gateway.rs`: acquisition in `request_with_id`, `computer_move`, and `computer_draw_decision` currently returns early with `?`; existing search/output failures are represented by `AuditDecision::EngineFailure`; `AuditLog::append` is already used for audit entries.
- `docs/engineering/SWE-001-engagement-profile.md` §3: one-crate, unchanged-interface implementation is G1.

## Architect disposition

**Approve the proposal as written.** On factory acquisition failure, append exactly one `EngineFailure` audit entry and return the same `EngineError`; do not append `Allowed`, and do not invoke search. On successful acquisition, preserve the existing `Allowed` entry before search. This is a correction to an unrecorded failure path using an existing outcome, not a new interface or audit schema.

Approval conditions for implementation evidence:

1. Inject analysis-factory failure and computer-side factory failure; exercise the computer-move and draw-decision paths that use the latter.
2. Assert one `EngineFailure` entry, no `Allowed` entry, unchanged returned error, and no engine search.
3. Retain existing tests/evidence that search failures mark the already appended entry and that denied requests remain `Denied`.
4. Keep changes limited to `gateway.rs` and its focused tests. If implementation requires a public signature, audit schema, or cross-crate change, stop and return for G2 review.

## Review Board check

- **Failure behavior:** explicit match avoids swallowing or translating the factory error.
- **Audit semantics:** one entry prevents both missing and double-counted attempts; the existing enum can represent the outcome.
- **Testability:** the current factory seam makes deterministic error injection practical; no engine process is required for the acquisition-failure case.
- **Evolution:** the internal audit ring is not a protocol or persisted record, so no consumer migration is introduced.

No unresolved Board finding blocks this scoped G1 proposal. This is an approval of the change proposal only; the implementation still requires its focused tests and independent verification. Whole-App-A acceptance and the separate human G2 gate remain open.

## Status block

Mode: Review | Engineering gate: G1 approved | Architecture risk: R0 (score 1) | Confidence: High (proposal uses existing types and stays within a single approved component).  
Delivered: independent desk review of `.pm/CHG-APP-A-REV-004-G1-proposal.md`.  
Needs a human: none for this bounded G1 proposal; GATE-114 and `chess-4wb` remain human decisions.

The separate `.pm/APP-A-REV-002-003-gate-scope-2026-12-01.md` assigns **R1 (score 7)** to the broader assessment of alternatives that include cross-component/public-interface changes. That score is not the score for this gateway-only G1 proposal.

