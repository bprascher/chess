# App A Core lifecycle sequencing and readiness

**Date:** 2026-12-01  
**Mode:** Architecture review / implementation-readiness assessment  
**Target:** `chess-app::Core` lifecycle in App A, bead `chess-a0r.3.12.7`  
**Baseline:** B9; no baseline scope or task status changed here  
**Reviewer stance:** System Architect; read-only. No independent Review Board pass was performed; estimated gate tier is R1.

## Engagement profile

```yaml
engagement:
  id: ENG-APP-A-CORE-2026-12
  system: chess desktop / CLI / server application core
  intent: brownfield-extend
  phase: build
  criticality: C4 internal convenience [ASM-1]
  regulatory: [none identified in this assessment]
  scale: not applicable to this sequencing question
  organization: one shared repository and one software-engineering owner [OBS]
  constraints_refs: [B9, CR-43, DD-APP-01, SEQ-APP-07, IFP-APP-05]
  risk_appetite: medium [ASM-2]
  time_horizon: first release
  decision_authority: Brian Prascher for baseline/CR approval
  evidence_level: repository text, live Beads state, and source inspection; no new test run
```

`ASM-1` is a provisional assessment classification, not a project-approved criticality rating. Validate against the project risk register if one exists. `ASM-2` is a review default; it does not authorize accepting a lifecycle gap.

## Decision summary

**The full Core lifecycle is not ready to complete under the current B9 ordering.** The startup contract requires `AnalysisWorker` to start before `Core::Ready` (SDD-chess-app §4.8 `SEQ-APP-07`, steps 6–8; §5.1 `DD-APP-01`). The worker is assigned to App Part B `.3.13`, while `.3.13` depends on App Part A `.3.12`. The Core lifecycle child `.3.12.6` is a prerequisite to closing `.3.12`. That creates a dependency cycle for completing the specified `Ready` path. Returning a `Core` in `Ready` before the worker is ready would violate the approved sequence.

The other lifecycle dependency is Store fresh-start recovery. A missing/corrupt Store must produce RecoveryMode, and `CreateFreshStore` must complete the store and rerun startup before Ready. Store task `.3.81.3` is currently implementing this approved CR-43 behavior and is already a direct blocker of `.3.12.6` and `.3.12.2`. This is an approved B9 dependency; it does **not** need another CR.

**Recommendation:** Continue the App A service and actor work that is already independently specified. Keep `.3.12.6` from claiming lifecycle completion or returning `Ready` until its full startup sequence is available. Ask the PM to prepare a narrow sequencing CR that breaks the `.3.12` / `.3.13` cycle, preferably by making the AnalysisWorker implementation available before lifecycle completion while retaining the existing worker contract. Do not change `Core::Ready` semantics to hide the missing prerequisite without a separate approved design change.

Confidence: **High** that the B9 task dependency and SDD startup sequence conflict; **Medium** on the narrowest work-breakdown remedy because the AnalysisWorker's exact internal start/stop interface is not yet implemented.

## Evidence and trace

| Source | Evidence | Assessment |
|---|---|---|
| `docs/design/SDD-chess-app.md:678-704`, `SEQ-APP-07` | On usable Store, startup scans and replays journals, creates the first-launch roster, starts `AnalysisWorker`, then returns `Core Ready`. | All listed steps are startup preconditions to Ready. The worker is not an optional post-start task in this sequence. |
| `docs/design/SDD-chess-app.md:962-972`, `DD-APP-01` | Core owns open/recovery/shutdown; after recovery it reruns `SEQ-APP-07`. Code is planned at `crates/chess-app/src/core.rs`. | Recovery success is not sufficient to transition to Ready; the whole startup sequence must rerun. |
| `docs/design/SDD-chess-app.md:1141-1147`, `DD-APP-13` | The worker is one background task per process, claims leased jobs, evaluates finished-game plies through the background engine lane, and must yield to interactive work. | This is a named, owned component with runtime behavior; an absent worker cannot be treated as already ready. |
| `docs/design/SDD-chess-app.md:399`, `IFP-APP-05` | Shutdown stops admission, emits `ServerStopping`, durably suspends sessions, and returns; the five-second limit is an `ESTIMATE`. | This defines the external shutdown behavior, but does not say how the process-wide AnalysisWorker is stopped, canceled, drained, or prevented from using the Store after shutdown. This remains a contract gap for full lifecycle completion. |
| `bd show chess-a0r.3.12` | Parent App A is in progress; its dependencies include Store C and D2/D3/D4. The child list includes `.3.12.6`; `.3.13` is blocked by `.3.12`. | Baseline ordering places Part B after Part A. |
| `bd show chess-a0r.3.13` | App Part B is open and depends on `.3.12` and Store D5. PM's comment assigns actual background-worker requeue behavior to this Part B implementation. | The worker is sequenced downstream of the App A lifecycle that must start it. |
| `bd show chess-a0r.3.12.6` | Lifecycle child accepts successful startup, Missing/Corrupt recovery, successful restore/create followed by startup before Ready, and ordered shutdown. It currently depends on `.3.81.3`. | Correctly broad acceptance; it cannot be completed by a startup stub that skips obligations. |
| `bd show chess-a0r.3.81.3` | In-progress CR-43 task implements `Store::create_fresh` and CT-ST-016; it blocks `.3.12.2` and `.3.12.6`. | This approved task supplies the Store recovery capability; integration must await it. |
| `crates/chess-app/src/lib.rs:1-10` | Exports gateway, journal codec, recovery, resume, session, and setup modules; no `core` module is declared. | Core facade, dispatcher, and its lifecycle entry points are not present in source. |
| `crates/chess-app/src/recovery.rs:1-4, 13-22, 37-56, 67-95` | Module comment says only restore is provided; fresh-store creation/import require other Store APIs. It maps only Missing/Corrupt to `NeedsRecovery` and has restore/reopen primitives. | Recovery building blocks exist, but the accepted recovery command set and complete Core transition do not. The existing primitive reopens Store; it does not rerun the Core startup sequence. |
| `crates/chess-app/src/session.rs:240-253` | `SessionRegistry::shutdown` durably shuts down each live actor and releases its journal lock. | This primitive can be reused for IFP-APP-05; it does not implement Core command admission, global `ServerStopping`, or worker lifecycle. |
| `rg --files crates/chess-app/src` and source search | No `core.rs`, `analysis/worker.rs`, `AnalysisWorker`, `Core::open`, or `Core::open_default` implementation is present. | Current code cannot yet satisfy the complete startup sequence or its required Ready gate. |

### Store recovery interface card

| Layer | Current contract and evidence |
|---|---|
| Provider / consumer | Provider: `chess-store`; consumer: Core recovery handler (`DD-APP-01`). |
| Interaction | In-process Rust library calls; request/reply. `Store::open` returns an opened Store/report or a `StoreError`. |
| Failure semantics | `Missing` and `Corrupt` permit RecoveryMode; other startup failures remain blocked/no-Core as specified by DD-APP-01. |
| Recovery operation | CR-43/B9 `.3.81.3` implements `Store::create_fresh`; an existing empty/schemaless readable DB completes first launch, while schema-bearing or unreadable DB is refused. D-126 still makes empty DB with provenance traces return `Missing` on ordinary open. |
| Completion condition | After restore or create, the Core must reopen and rerun all `SEQ-APP-07` obligations before Ready. The Store operation alone does not authorize a Ready transition. |
| Idempotency / versioning | Not a network interface; use the versioned Store API and its existing error types. No new API/version change is recommended by this assessment. |

## B9 safe-to-proceed boundary

### Can proceed under current B9 allocation

- Component work whose own SDD contract is available and does not claim a complete Core lifecycle: JournalCodec conversion, EngineGateway policy/integrity, GameSession and SessionRegistry behavior, GameSetupService, and recovery primitives already split into their modules.
- SessionRegistry shutdown behavior can be used as the Core shutdown primitive; the implementation of Core admission control and `ServerStopping` publication still belongs to Core.
- `.3.81.3` Store implementation and tests can proceed under approved CR-43/B9. The Core integration must consume its resulting Store contract rather than reimplementing file movement.
- Existing app work may prepare types/helpers that do not expose a new public API, crate edge, state, or altered baseline contract. If a task requires one of those changes, stop for PM/architect routing.

### Must stop before claiming complete Core lifecycle

1. **Do not implement an externally usable `Core::open/open_default` that returns `Ready` before `AnalysisWorker` is initialized.** SEQ-APP-07 explicitly puts worker start before Ready.
2. **Do not claim CreateFreshStore recovery works until `.3.81.3` is complete and integrated.** For D-126 `Missing`, the current recovery helper does not create a fresh Store. Once it does, restart all startup obligations before Ready.
3. **Do not call restore/reopen success equivalent to Ready.** The existing `restore_and_open_store` helper only restores and reopens Store; Core startup orchestration, roster/journal steps, worker startup, and state transition remain.
4. **Do not claim full IFP-APP-05 shutdown until Core admission and event publication are integrated and AnalysisWorker shutdown behavior is decided/implemented.** The session primitive alone is insufficient.
5. **Do not silently move AnalysisWorker into App A or defer its startup to after Ready.** The first alters the B9 task allocation/order; the second changes the accepted lifecycle sequence.

## Readiness checklist

This uses the `detailed-design-readiness` R1 checklist as an assessment aid. It is not a new software design or code authorization.

| Check | Result | Evidence / gap |
|---|---|---|
| Requirements R1/R2/R10: IDs, verification, trace | Pass | `DD-APP-01` traces DAT-5/6/7, PLAT-3, PLY-4 and named CT-APP-11/15/05; SDD §9 maps DAT-5/6 to CT-APP-11. |
| R3/R11: quantitative criteria and criticality | Partial | Shutdown has an at-most-5-second `ESTIMATE`; project criticality is not identified in this assessment (`ASM-1`). |
| R4/R5/R7: unambiguous, complete, consistent behavior | Fail for delivery sequence | SDD startup contract is explicit, but its worker prerequisite is assigned after its lifecycle consumer in the B9 task graph. Shutdown worker behavior is also unspecified. |
| R6: interface completeness | Partial | Core API and Store error paths are described; the implemented Core facade and `create_fresh` integration are absent. IFP-APP-05 omits process-worker shutdown semantics. |
| R8: TBD/TBR control | Partial | D-127 is confirmed under CR-43; restore/import behavior with an empty database remains `[UNV]` but is outside this fresh-start integration decision. |
| R9/R12: quality and verification environment | Partial | NFR-1/NFR-4 and CT cases exist; Core integration tests and worker lifecycle evidence do not yet exist. |
| Architecture A1/A5/A6/A7: boundary, drivers, runtime, constraints | Pass in design | `DD-APP-01`, `SEQ-APP-07`, and `DD-APP-13` identify ownership and runtime sequence. |
| A2/A3/A8/A12: interface, dependencies, decisions, consistency | Fail for current task order | Required module contracts exist, but code is absent and the B9 dependency order is cyclic for the Ready path. |
| A4: data ownership | Pass | Store owns DB, journal, backups, and fresh-start file handling; Core orchestrates the Store API. |
| A9/A10/A11: cross-cutting, budgets, testability | Partial | Logging and tests are specified, and shutdown has an estimate; worker shutdown contract and Core integration tests remain open. |

## Findings and recommended disposition

### Finding A — App task order blocks the specified Ready path (Blocker)

**Evidence:** SEQ-APP-07 requires AnalysisWorker startup before Core Ready; DD-APP-13 assigns the worker to App Part B `.3.13`; Beads orders `.3.13` after `.3.12`; `.3.12.6` is required to finish App A.  
**Effect:** The worker cannot be completed under its present task order before the lifecycle task that must start it. Returning Ready without it contradicts the SDD.  
**Recommendation to PM:** Prepare a narrow CR and human gate to adjust task sequencing/decomposition so the worker implementation is available before lifecycle completion, while preserving the already-approved DD-APP-13 contract. Do not apply the reorder to B9 without approval. A design alternative that starts the worker only after Ready would need a separate architecture/design change and is not recommended by this assessment.

### Finding B — Store fresh-start integration is a current, approved dependency (Blocker until `.3.81.3` completes)

**Evidence:** `.3.12.6` and `.3.12.2` depend on `.3.81.3`; source `recovery.rs` explicitly says fresh-store creation is not implemented. CR-43 Option A and B9 already authorize the Store operation.  
**Effect:** The `CreateFreshStore` path cannot transition `NeedsRecovery` to a successfully reopened Store today.  
**Recommendation:** Keep the existing dependency and wait for `.3.81.3` implementation/review per PM process; no additional CR is needed for this integration.

### Finding C — Shutdown contract omits AnalysisWorker disposition (Major)

**Evidence:** IFP-APP-05 says shutdown stops commands, emits `ServerStopping`, suspends sessions, and returns; DD-APP-13 defines one AnalysisWorker per process and leased Store jobs but does not specify shutdown/drain/cancel behavior.  
**Question for the architecture/design owner:** What observable shutdown behavior applies to an active background ply when Core shutdown begins, and how does worker termination fit the existing deadline and job lease?  
**Stop condition:** Do not invent a public shutdown behavior or report complete worker shutdown until this contract point is resolved. The session actor shutdown may be implemented as its existing primitive.

## Gate, options, and recommendation

**Gate assessment:** R1 estimate: blast radius 1, reversibility 1, novelty 2, regulatory 0, cost 1, data 1, coupling 2 = **8**. No C1/C2 criticality override identified; this is a sequencing assessment, not approval of a CR. No new `GATE-` or ADR number is assigned. Review Board pass is not required at this estimated tier.

| Option | Consequence | Disposition |
|---|---|---|
| A. Keep the B9 task order and return Ready without AnalysisWorker | Violates SEQ-APP-07 and leaves a specified service uninitialized. | Reject. |
| B. Change startup to start AnalysisWorker after Ready | Changes the accepted lifecycle ordering and exposes Ready before a startup dependency is active. Requires an approved design/CR decision. | Not recommended. |
| C. Preserve DD-APP-01/13/SEQ-APP-07; use an approved CR to make the worker implementation an available prerequisite before lifecycle completion | Changes execution ordering/decomposition while preserving the accepted contract. The CR must account for the existing `.3.12` / `.3.13` dependency and define evidence/owner boundaries. | **Recommended; Medium-High confidence** based on direct issue and SDD evidence. |

## Not analyzed

- No code was edited, compiled, tested, or independently reviewed in this assessment.
- No detailed design for `Core`, `AnalysisWorker`, dispatcher/event bus, logging implementation, or shutdown-worker protocol was produced.
- No Store implementation correctness review was performed; `.3.81.3` is treated as the approved in-progress dependency.
- No new requirements, API, dependency edge, task, baseline, or architecture decision was created.

## Skills and templates applied

- `architecture-governance` — engagement profile, seven-factor gate score, risk-proportional review stance, traceability and scope guardrails.
- `detailed-design-readiness` — requirement/architecture readiness checklist (R1–R12, A1–A12), blocker classification, verdict/hand-back structure.
- `interface-contracts` — provider/consumer, request-reply shape, behavior/error and completion-condition review for Store recovery and `IFP-APP-05`.

## Verdict

**NOT READY for completion of the full Core lifecycle under the current task order.** Independent App A component work may continue within existing contracts. Full lifecycle completion is unblocked only when (1) approved sequencing makes the AnalysisWorker available before the Ready gate, (2) `.3.81.3` is complete and integrated for fresh-start recovery, and (3) shutdown handling for the process-wide worker is resolved. PM owns any CR preparation and bead disposition; no human approval is claimed here.
