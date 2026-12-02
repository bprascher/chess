# CR-45 — Recoverable interrupted Store set-aside

**Status:** DRAFT — Brian authorized preparation only  
**Baseline modified:** B11; proposed next baseline B12 if approved  
**Source:** `chess-a0r.3.81.8` and decision `chess-a0r.3.81.8.3`  
**Tracker:** `chess-a0r.22`  
**Prepared:** 2026-12-01 (America/Chicago)

## Iteration 1 — baseline correction

B11 is now the current baseline after CR-46 approval. This draft now targets B11 and proposes a B12 baseline on approval; no scope or task acceptance changed.

## Decision requested

Review and approve, return, or defer this CR. Approval would authorize recording B12 locally and opening its deferred tasks; it would **not** approve the marker design, implementation details, or release acceptance. Those remain behind the proposed G2 and G3 human gates. No local baseline update has been made.

## Goal and proposed change

Require a partially completed `Store::create_fresh` set-aside to remain distinguishable from a valid first launch until the operation is safely resumed or reconciled. Clarify DAT-5 and its verification basis, reconcile conflicting Store SDD notes, and evaluate the Architect's durable pending-operation marker as a candidate. Implement only after the design and compatibility contract pass the required review gates.

The marker is a **candidate**, not an approved design. The decision issue Option A only authorized drafting this CR.

## Evidence and rationale

- Systems trace: `.pm/FIND-CR43-REV-03-SE-trace-2026-12-01.md`.
- Architecture options and crash-window analysis: `.pm/FIND-CR43-REV-03-design-options-2026-12-01.md`.
- Human disposition: `.pm/FIND-CR43-REV-03-human-disposition-2026-12-01.md`.
- Approved constraints to recheck before implementation: DAT-5; architecture D-126/D-127; `docs/design/SDD-chess-store.md` notes 14, 22, 23, and 27; NF4 in `docs/engineering/store-rework-specs.md`.

The reported failure window is after `journal/` has moved beneath a benign `missing-*` directory but before the valid root `store.id` moves. The resulting root may satisfy the existing empty-first-launch classification. Existing evidence does not execute `Store::open` at every intermediate rename state or establish power-loss durability and concurrent-operation guarantees.

## Scope and impact

| Area | Proposed impact |
|---|---|
| Requirements / verification | Clarify the required disposition of every interrupted set-aside state; add traceable verification cases to DAT-5/RVTM as approved. |
| Architecture / SDD | Reconcile conflicting first-launch/recovery wording and define the approved marker/recovery contract if the design review selects it. |
| Store | Potential marker format and changes to `create_fresh`, `Store::open`, locking, recovery, and error reporting. No specific public error or marker schema is selected yet. |
| App Core | `.3.12.14` and its dependent recovery path remain blocked until Store behavior and review evidence are complete. |
| Verification | Inject process termination at each rename boundary; test retry/idempotence, archive conflicts, malformed/unknown markers, concurrency, valid first launch, completed archive, and supported durability assumptions. |
| Baseline | Adds the deferred delta below to current B11. On approval, record local B12 before opening implementation work. No other phase scope is proposed to change. |

## Proposed deferred work breakdown

Estimates are planning estimates, not commitments. All items remain **deferred** until CR approval and B12 recording.

| Proposed item | Owner | Deliverable and acceptance | Estimate / basis | Dependency |
|---|---|---|---:|---|
| `.22.1` Clarify interrupted-set-aside requirement and verification trace | Systems Engineer | DAT-5/RVTM change proposal with permanent ID, requirement text, verification method/level/success criteria, and links to existing D-126/D-127; no edit before approval. | 90 min; one requirement and focused verification trace | Existing `.3.81.8.2` trace |
| `.22.2` Design marker-backed Store recovery contract | System Architect | Compare marker, transaction/atomic-replacement, and compatibility alternatives; define marker lifecycle, durability ordering, locking, unknown/corrupt state, downgrade, rollback, API and failure behavior; state supported-platform evidence gaps. | 180 min; cross-cutting persistence design and alternatives | Existing `.3.81.8.1` analysis; runs in parallel with `.22.1` |
| **Human G2 design gate** | Brian | Review requirements/SDD delta, chosen architecture and durability assumptions before implementation. | Gate wait; not estimated | `.22.1`, `.22.2` |
| `.22.3` Implement approved set-aside recovery design | Software Engineer | Implement only the approved contract; inject termination at all rename/marker durability boundaries; prove `Store::open` does not misclassify in-progress state and retries converge without data loss. | 360 min; estimate based on Store recovery path and failure-injection matrix | G2 pass; approved B12 |
| `.22.4` Independently review Store recovery change | Software Engineer, fresh Reviewer invocation | Review compatibility, corruption, crash windows, concurrency, and rollback; rerun focused tests and report unverified scope. | 120 min; independent Store review | `.22.3` |
| `.22.5` Verify recovery trace and prepare G3 evidence | Systems Engineer | Close requirements-to-test trace, record results and residual risks; no risk acceptance. | 60 min; trace/evidence reconciliation | `.22.4` |
| **Human G3 stored-state/release gate** | Brian | Review stored-state compatibility, rollback and evidence before acceptance. | Gate wait; not estimated | `.22.5` |

**Estimate:** 810 minutes of planned agent work (13.5 hours), excluding human gate wait. **Critical path:** `.22.1` and `.22.2` in parallel → G2 → `.22.3` → `.22.4` → `.22.5` → G3; longest current estimate is 720 minutes (12 hours) plus gate wait. **Contingency:** 20% (162 minutes) for filesystem and concurrency unknowns; estimated total 972 minutes (16.2 hours) plus gate wait. Re-estimate after the G2 design review.

## Autonomy

The phase remains **run-to-gate**. The requirements and architecture proposals are reviewable outputs; implementation cannot start until Brian passes the proposed G2 gate. No agent may accept the durability or compatibility risk. G3 remains a human decision.

## Alternatives

| Option | Outcome | Cost / risk |
|---|---|---|
| **A. Approve this CR (PM recommendation)** | Authorize B12 locally, then conduct the controlled analysis, design, implementation and review sequence above. | Adds requirements/design/test work and delays `.3.81.3`; protects the recovery path. Marker format, durability, concurrency and downgrade risks stay open until G2/G3. |
| **B. Return for revision** | Keep all delta items deferred while Brian specifies changes to scope or acceptance. | Adds planning iteration; no implementation starts. |
| **C. Defer or reject** | Do not baseline the delta; leave `.3.81.8`, `.3.81.3`, and dependent Core recovery work open/blocked. | Avoids new format work now but leaves the first-launch ambiguity and conflicting SDD text unresolved. |

**Recommendation:** A, with medium confidence. The recorded trace identifies a real ambiguous crash state and conflicting Store design text. A durable marker is only a candidate; G2 must establish exact semantics and platform guarantees before any code is authorized.

## Risks and open questions

| Risk / question | Handling |
|---|---|
| Marker or rename ordering may not be durable across supported filesystems. | SA/SE must identify exact sync and atomicity guarantees; use platform-specific evidence and do not claim power-loss safety from process-kill tests. |
| A malformed or future-version marker could be ignored and misclassified. | Define fail-closed behavior and non-destructive recovery before G2. |
| Concurrent `Store::open` and `create_fresh` may interleave. | Trace and test lock scope; include concurrent operations in the design and verification matrix. |
| Older binaries may misclassify marker-bearing stores. | Define downgrade behavior; preserve marker and archive data; include an explicit compatibility decision. |
| Requirements and SDD currently differ on traces under `missing-*`. | SE must reconcile exact approved DAT-5 and D-126/D-127 text before proposing edits. |

## Change-control record

Brian approved **Option A of the finding disposition** on 2026-12-01, which authorized the PM to draft this CR. That is not approval of this CR or its plan. If Brian approves this CR, the PM will record the approved delta in local B12 and open the deferred tasks/gates. No commit, push, or remote Beads sync is requested or authorized by this package.


## Approval and B12 record

**Status:** APPROVED by Brian, Option A, 2026-12-01 (America/Chicago); recorded in local B12. The approved delta is controlled. This approval does not approve the marker design, implementation, power-loss guarantee, risk acceptance, or G2/G3 passage.

Baseline record: `.pm/B12-baseline-record-2026-12-01.md`. Human G2 is `chess-45r` (blocks implementation `.22.3`); human G3 is `chess-kn0` (blocks finding acceptance `chess-a0r.3.81.8`, after `.22.5`). Both remain unresolved.
