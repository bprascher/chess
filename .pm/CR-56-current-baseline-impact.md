# CR-56 DAT-7 carry-forward assessment

**Review task:** `chess-w7n.1`  
**Scope:** Read-only architecture impact review for bringing approved CR-56 DAT-7 ruling A implementation into a future B35 baseline after B34.  
**Inputs:** `.pm/CR-56-DAT7-design.md` v0.3; `.pm/CR-56-DAT7-ruling-A-plan.md`; Beads `.3.137`, `.3.137.1`, `.3.137.2`, `.3.137.2.1`, `.3.137.2.2`, `.3.137.3`, `.3.137.4`, `.3.137.6`, `.3.137.7`, `.3.137.8`, `.3.137.10`, `.3.12.11`, `.3.12.14`; current `docs/requirements.md` DAT-7; current Store/App SDDs and source.  
**Method:** Desk review against current interfaces and code; no build, test, source edit, or SDD edit performed.

## Engagement and gate

Brownfield recovery behavior in the Rust Store and App. Data integrity is the primary concern. The approved requirement remains DAT-7 and its V54-05 scenarios; this assessment does not propose to weaken it.

Gate factors for the carry-forward decision: blast radius 2 (product behavior); reversibility 2 (persisted projections and journal/filesystem recovery); novelty 2 (semantic journal validation before Store projection); regulatory 0; cost 1; data sensitivity 1; cross-component coupling 3 (Store, App/domain replay, restore and front-end outcome) = **11, R2**. A current design reconciliation and independent review are needed before implementation. Human approval is required for a B35 change request and for any requirement trade-off; no such approval is inferred here.

## Finding and verdict

**Verdict: Rework before implementation.** Carrying `.3.137.2.1` forward as a Store-only code task is not sufficient to achieve DAT-7, and the old CR-56 v0.3 implementation prescription is not safe to apply unchanged to current code.

### [Architect]

CR-56's approved end state remains the right target: resume from the longest readable, semantically valid run held by the journal or Store; preserve the original journal bytes; tell the user the recovered-move count; exclude rejected and later records; and make a second resume idempotent. The B35 proposal should preserve that target and reopen only the design details needed to make it implementable against the current code and unresolved provenance evidence.

The smallest valid B35 path is:

1. **Reconcile the recovery design before coding.** SA and SE update the CR-56 design against the present Store/App recovery order. Resolve the semantic-rejection versus Store-ahead oracle with source-backed evidence; specify fail-closed handling when the evidence cannot prove the longest run. The design must not delete Store rows or choose a shorter run solely because the journal prefix is replayable.
2. **Return the updated cross-component design for the required human G2 decision and independent review.** This affects Store recovery, App/domain replay, and persisted recovery outcomes. Any choice that permits discarding acknowledged moves, voiding despite a possible Store-held run, or weakening DAT-7 remains Brian's decision.
3. **Implement and verify the approved Store/App path together.** Store must expose a pre-mutation inspection/validation path (or other reviewed mechanism), and App/domain must supply the semantic replay result. Persist and surface the recovery notice as designed. Restore, startup recovery, and every opener that can apply/finalize journal records must follow the selected contract.
4. **Run focused Store and App tests plus V54-05**, preserve byte-level evidence for the original journal, test Store-behind/equal/ahead and rejected-suffix cases, and inject failures at the recovery boundary. Then conduct independent implementation review and continue to the existing G-4 acceptance path.

The assessment does **not** authorize work on item 2, which the current CR-56 record holds for redesign. The original CR-56 rollup acceptance, build dependency, or estimates must not be copied forward without reconciling current compiler and test readiness.

### [Review Board]

**FND-CF56-01 — Major / Data.** The current Store startup path applies journals before the App semantically replays them. `Store::open` calls `journal::recover::startup` (`crates/chess-store/src/store.rs:175-179`); startup dispatches `recover_one` for each journal (`crates/chess-store/src/journal/recover.rs:1184-1216`), which reaches `recover_game` and applies journal records. App replay occurs later in `resume_game` (`crates/chess-app/src/resume.rs:53-70`). A rejected suffix may therefore already have changed Store rows or finalized a game before CR-56's proposed callback could reject it. **Required:** reconcile and verify an inspect-before-apply design before implementation; preserve inputs on unresolved outcomes.

**FND-CF56-02 — Major / Data.** The CR-56 v0.3 semantic-rejection path says “journal prefix wins exactly” and deletes rows beyond that prefix (`.pm/CR-56-DAT7-design.md`, §5.2). DAT-7 requires the longest intact run held by journal **or Store**, whichever is longer (`docs/requirements.md:584-591`). The current Store projection folds events into `GAME`/`MOVE` state; the Store SDD records that current rows do not by themselves prove source provenance or preserve full event history (`docs/design/SDD-chess-store.md:1479-1485`, `1512`). Therefore neither deleting the Store-ahead rows nor treating them as valid facts is currently justified. **Required:** an independently reviewable candidate-admission/old-target-conflict oracle that preserves source and prior projection; if evidence cannot distinguish the histories, stop and obtain a human decision without presenting recovery as successful.

**FND-CF56-03 — Major / Evolution.** `.3.137.2.1` is not independent Store-only work. Its acceptance requires a combined CR-56 build and affected App call sites updated. CR-56 v0.3 changes `StoreOptions` and `RestoreService` constructors, calls all App openers, adds Store recovery-notice access and changes `Recovered` outcomes; its own estimate/scope table includes both Store and App implementation. **Required:** keep implementation acceptance integrated across components, with an explicit dependency on App recovery and all relevant opener/restore routes.

**FND-CF56-04 — Major / Testability.** The App package is still tracked as unable to compile under `warnings=deny` (`.3.12.11`, open), and `.3.12.14` remains blocked pending the gated Core/error-boundary work. A Store-only pass cannot provide the combined compile/test evidence required by `.3.137.2.1` or V54-05. **Required:** make successful normal-profile App compilation and focused tests explicit prerequisites to implementation acceptance; do not suppress denied warnings to claim readiness.

**Non-risk:** the old design's required replay callback is a plausible way to keep chess rule ownership in App/domain rather than making Store depend on domain replay. The current `StoreOptions::new(DataDir)` and `RestoreService::new(DataDir)` signatures show that this would be a public Store API change with many call sites, not a local recovery-only implementation. The current task already anticipates this kind of cross-component coupling.

## Evidence and boundary

| Concern | Current evidence | Consequence |
|---|---|---|
| Requirement | `docs/requirements.md:584-591`, DAT-7; V54-05 | Longest journal-or-Store run, byte preservation, user notice, exclusion of rejected/later records, idempotent resume remain required. |
| Startup ordering | `crates/chess-store/src/store.rs:175-179`; `crates/chess-store/src/journal/recover.rs:1184-1216` | Store recovery mutates/reconciles before App semantic replay. |
| Resume ordering | `crates/chess-app/src/resume.rs:53-70` | App replays after `open_for_resume` returns Store-recovered records. |
| Store constructor | `crates/chess-store/src/store.rs:49-77` | Store has no required semantic-check input today. |
| Restore constructor and behavior | `crates/chess-store/src/restore.rs:110-153` | Restore independently reads/applies retained journals; its path must be covered by any semantic rule. |
| Projection/provenance | `docs/design/SDD-chess-store.md:1479-1485`, finding at `1512` | Present `GAME`/`MOVE` projection cannot always establish whether Store-ahead rows are independently acknowledged valid facts. |
| Existing design status | `.3.137.1` is closed with Brian's G2 pass for design items 1, 3–6; item 2 is held; .137.4/.137.6/.137.7/.137.8/.137.10 remain open | Approval history is bounded. It does not prove the current implementation is built, tested, or compatible with later evidence. |
| Build/test readiness | `.3.12.11` open and `.3.12.14` blocked | No normal App build/test evidence is currently available for the combined implementation acceptance. |
| B34 sequencing | `.3.215` awaits Brian's GameDetails.tags decision and proposes B34 | Store carry-forward should be proposed as a separate CR after B34, targeting B35; it must not broaden the pending B34 package. |

## Minimum proposed B35 delta

| Work | Owner | Dependency / acceptance focus |
|---|---|---|
| Reconcile CR-56 semantic recovery design with current Store/App ordering and unresolved Store-ahead provenance | SA + SE, separate owned deliverables | Preserve DAT-7; no source mutation; exact candidate oracle, conflict behavior, retained evidence, startup/resume/restore coverage, gate classification. |
| Independent design review and Brian G2 decision | SA Reviewer; Brian at gate | Resolve findings before source changes. No waiver of DAT-7 or acknowledged-move loss by agent. |
| Implement the approved recovery behavior across Store and App | SWE | Begins only when the updated design passes G2 and build prerequisites are met. Preserve journal bytes and avoid treating unproven rows as valid. |
| Independent implementation review and V54-05 verification | SE / independent reviewer | Normal-profile build; Store/App focused tests; fault injection; byte comparison; idempotent second resume; report limitations. |

**Dependency note:** the current B34 CR is separate and pending. Any B35 baseline/task should depend on B34 being resolved and recorded first. `.3.12.11` and `.3.12.14` must be resolved or explicitly incorporated as build prerequisites; do not let the old B19 task metadata bypass them.

## Assumptions and limits

- `ASM-CF56-01`: DAT-7 and its V54-05 success criteria remain binding. Validation: compare the approved requirement and decision trace before B35 approval.
- `ASM-CF56-02`: CR-56's G2 pass for items 1, 3–6 does not authorize ignoring later major findings, later source changes, or the Store-provenance ambiguity. Validation: record the exact approved design version and open finding dispositions in B35 review materials.
- Not analyzed: supported-device power-loss behavior, all front-end UI copy/actions, production history distributions, complete cross-process lock behavior, and whether any external/back-up evidence can establish source provenance for a particular candidate. No build or tests were run.

## Gate record

**GATE-CF56-01:** R2 desk review of the carry-forward. Verdict **Rework**. B35 may proceed after a reviewed design and required human G2 decision; code implementation is not yet ready to dispatch. Human approval is required for the B35 change request and any data-loss/requirement trade-off. No human approval is claimed in this report.

**Confidence:** High that the current ordering and task coupling block a Store-only dispatch (direct code/task evidence); medium that the bounded path above is the smallest valid change (full validation of all Store callers and external evidence remains unperformed).
