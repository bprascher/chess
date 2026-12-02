# App A REV-002/003 Design and Gate Assessment

**Mode:** Assessment, System Architect stance; read-only.  
**Architecture risk tier:** R1, qualitative desk estimate for this broader assessment: blast radius 2 + reversibility 1 + novelty 0 + regulatory/safety 0 + cost 1 + data sensitivity 1 + cross-component coupling 2 = 7. The higher score reflects the alternatives that include changing a crate interface used by multiple App A consumers; no regulatory or safety driver was identified. The separate REV-004 gateway-only proposal has a different score (R0, 1) because it changes neither interfaces nor cross-component behavior.  
**Engineering gate classification:** Existing App SDD implementation is G1 within the crate and unchanged interfaces. Changes to a cross-crate interface or protocol are G2 and require Brian's approval per `docs/engineering/SWE-001-engagement-profile.md` §3.  
**Baseline:** B10. This assessment does not amend it or approve GATE-114, GATE-112, GATE-113, or CR-44 G2.

## Inputs and scope

- `docs/engineering/review-chess-app-A-partial-2026-12-01.md`, findings REV-002 and REV-003.
- `docs/design/SDD-chess-app.md`, DD-APP-01, DD-APP-02, DD-APP-04, DD-APP-08, §3 gate view, §4.1, §6 error catalogue, and §11.7.
- `docs/engineering/SWE-001-engagement-profile.md` §3.
- `.pm/CR-44-App-A-core-lifecycle-sequencing.md` and Beads `chess-4wb`, `.3.12.6`, `.3.95.2`, `.3.81.3`, `.3.81.8.3`.
- Current source `crates/chess-app/src/lib.rs`, `setup.rs`, and `crates/chess-domain/src/error.rs`.

Out of scope: authoring a new requirement, changing any SDD, implementing Core/worker behavior, modifying code, or deciding the pending human gates.

## Findings and assessment

### REV-002 — Strict-warning package build fails while App A remains partial

The review's test command fails before tests because private and crate-private helpers have no production call path yet. `lib.rs` currently declares the service modules without the planned `Core` facade. DD-APP-01 assigns Core startup, recovery, and shutdown wiring to the crate and identifies `core.rs` as planned. The workspace's `warnings = "deny"` is an explicit SWE-001 constraint; it prevents treating dead code as a successful build.

There is no conforming way to make the present partial production graph compile under that constraint **without** wiring the helpers into production or making them externally reachable. The latter would violate IFP-APP-06's curated public surface. A scoped dead-code allowance is technically possible—SWE-001 requires a written reason for a suppression, and `gateway.rs` already has one localized `allow`—but it is a deliberate suppression and does not demonstrate integration. A crate-wide allowance is not recommended.

| Option | Consequence | Gate / risk |
|---|---|---|
| A. Complete the planned Core wiring and then rerun the strict package tests (recommended) | Exercises production paths and retains warnings-as-errors | Core lifecycle `.3.12.6` is blocked pending the AnalysisWorker G2 gate and CR-43 Store prerequisites. Do not implement that sequence before the gates resolve. |
| B. Add narrowly scoped, explicitly temporary `allow(dead_code)` annotations to identified partial helpers | Could permit tests before full wiring without public API changes | Still suppresses warnings; requires G1 desk review of each scope and removal when the code is wired. It does not close the integration or App A acceptance gaps. |
| C. Export helpers or broaden the public module surface | May make Rust treat items as reachable | Conflicts with the curated public facade and crosses an interface boundary; G2 approval required. Not recommended. |

**Recommendation:** make the normal strict build and focused tests an exit criterion of the approved App A integration. Keep REV-002 open and defer the production wiring until `chess-4wb` is resolved and the `.3.12.6` dependencies are complete. If the team needs package tests before then, present Option B as a separate G1 proposal; do not silently add allowances or export implementation details.

### REV-003 — UUID reuse mapping belongs at the App error boundary

DD-APP-08 specifies the observable result for an existing UUID with a different setup: `ValidationFailed{field: game_uuid, reason: uuid_reused}`. The current service returns `GameSetupError::GameIdReused`; `SetupField` and `SetupReason` in `chess-domain` have no corresponding values. DD-APP-02 and DD-APP-04 place protocol error mapping at the AppError/ProtocolError boundary. That mapper and Core facade are not implemented in this partial source snapshot.

The internal service error does not, by itself, prove a protocol-contract breach if the planned AppError boundary maps it to the existing catalogue shape. The narrow conforming remedy is an App-local mapping from `GameSetupError::GameIdReused` to the existing `ValidationFailed` catalogue code, with a test of the public boundary. Do not add `GameUuid` or `UuidReused` to domain enums merely to make this internal error look like a protocol error: that would cross a crate interface and trigger G2 without being required by the approved design.

| Option | Consequence | Gate / risk |
|---|---|---|
| A. Keep `GameSetupError` internal and map it in the planned AppError boundary (recommended) | Preserves the existing protocol/error catalogue and crate boundaries | G1 implementation and desk review inside `chess-app`; depends on Core/error-mapper implementation. Verify through the public `StartGame` result. |
| B. Change domain `SetupField`/`SetupReason` or add a new cross-crate error representation | Makes the service error itself carry the desired code | Cross-crate public interface change; G2 approval required, consumer/serialization impact must be assessed. No evidence currently requires it. |
| C. Keep the distinct service error and document it as a different public contract | Avoids code changes but contradicts DD-APP-08 if exposed to callers | Requires explicit human-approved design change and G2; not recommended. |

**Recommendation:** retain REV-003 as an implementation finding until the AppError/ProtocolError mapping exists, then verify the exact field/reason at the public boundary. The review's concern is valid as a gap in the current partial slice, but changing domain enums is premature and not justified. If the curated facade intends `GameSetupError` to be externally consumable, resolve that exposure against IFP-APP-06 before calling the mapping complete.

## Dependency and gate state

- `chess-a0r.3.95.2` (AnalysisWorker implementation) is blocked by open human G2 gate `chess-4wb`.
- `chess-a0r.3.12.6` (Core startup/recovery/shutdown) is blocked by `.3.95.3` and CR-43 Store implementation/review prerequisites; `.3.81.3` is itself blocked on Brian's decision `.3.81.8.3`.
- Therefore neither complete Core wiring nor worker sequencing is presently authorized. This does not block an isolated, in-design G1 mapping or gateway change, but the public `StartGame` contract cannot be verified until its boundary is present.
- The existing gate `chess-4wb` remains unresolved. This assessment does not pass it.

## Review Board check

- **Interface:** no new public or cross-crate type is needed for the recommended REV-003 mapping.
- **Data/recovery:** adding a public error code would not change stored data, but exposing a different error shape would conflict with DD-APP-08.
- **Testability:** the eventual Core/AppError boundary must be testable with a changed setup under an already used UUID; a service-level unit test alone cannot prove protocol mapping.
- **Evolution:** broad public exports now would freeze implementation details before the designed facade exists.

No additional architectural finding is raised beyond these constraints. Unverified: the eventual AppError type and mapping implementation, the exact public `pub use` surface in its completed form, and the result of a strict package build after Core integration.

## Status block

Mode: Assessment | Gate: G1 for in-design App-only mapping; G2 for any cross-crate/public contract change | Confidence: Medium (source and SDD evidence are direct; final AppError boundary is not implemented).  
Delivered: REV-002/003 options and gate/dependency analysis.  
Needs a human: resolve `chess-4wb`, and choose the CR-43 disposition at `.3.81.8.3`; no new approval is inferred.

