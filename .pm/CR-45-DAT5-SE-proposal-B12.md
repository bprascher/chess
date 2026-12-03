# CR-45 DAT-5 / Verification Trace Proposal

**Artifact:** CR-45-SE-DAT5-PROPOSAL, v1.0  
**Date:** 2026-12-01  
**Owner / stance:** Systems Engineer / Engineer  
**Baseline context:** B12; CR-45 Option A approved for controlled analysis and future requirement/design work  
**Status:** Proposal for human G2 review; not a controlled requirements or SDD amendment  
**Bead:** `chess-a0r.22.1`  
**Change log:** v1.0 — initial proposal; no controlled artifact edited.

## Result

Propose one new system requirement, candidate ID **DAT-8**, as a child of DAT-5. It makes the human-approved intent for interrupted set-aside explicit without selecting a marker, error code, or recovery mechanism. It requires that an in-progress set-aside cannot be treated as a completed first launch. Proposed verification covers every architecture-defined interruption boundary, the first open before retry, completion/retry, and controls for valid first launch and completed set-aside.

The existing approved DAT-5, D-126/D-137, D-127, and Store SDD text conflict or leave the intermediate state unspecified. That conflict must be resolved through controlled requirements/SDD reconciliation at G2. DAT-8 is proposed, not approved or baselined as a requirement. No verification has been run for this proposal.

## Authority and source text

| Source | Authority/status | Relevant source text or decision |
|---|---|---|
| DAT-5, `docs/requirements.md` §5 | Approved system requirement, v1.0 Amendment 8 | “On start-up, the Game shall check the integrity of the data store. If the check fails, it shall tell the user, offer to restore the most recent backup, and leave the damaged file unmodified.” The 2026-11-23 note says an empty/schemaless `chess.db` beside provenance traces is refused with `Missing`, while an empty database with only `store.id` remains first launch. It says the requirement statement and existing pass criteria are unchanged. |
| Human disposition, `.pm/FIND-CR43-REV-03-human-disposition-2026-12-01.md` | Brian's selected finding disposition, prior to CR approval | Option A selects the behavior that an interrupted set-aside remain distinguishable from a valid first launch until safely resumed/reconciled; it authorized drafting a CR and did not select a marker design. |
| CR-45 approval, Bead `chess-a0r.22` | Human-approved CR, B12 | Brian approved Option A, authorizing the controlled delta and local B12. This is the authority for this proposal; it does not approve this requirement wording or pass G2/G3. |
| D-126 / D-137, `docs/architecture.md`; Store SDD notes 22 and 29 | Existing recorded decisions/design | D-126/D-137 define provenance traces at the root and exclude `missing-*`; the empty-DB plus `store.id` state can therefore be treated as interrupted creation/first launch. The described partial set-aside is not explicitly addressed. |
| D-127, `docs/architecture.md`; Store SDD note 23 | Existing recorded decision/design | `create_fresh` may keep an empty DB in place and complete first launch. It does not define behavior if that same directory contains evidence of an interrupted set-aside. |
| Store SDD note 14, `docs/design/SDD-chess-store.md` §3.9.1 | Older text, later text conflicts in part | Says an interrupted set-aside leaves `Store::open` answering `Missing` while a trace remains. Later note 29 ignores `missing-*` and allows the relevant root-only state as first launch. Requires explicit reconciliation; precedence is not inferred here. |
| Finding `chess-a0r.3.81.8`; evidence `docs/engineering/step2-store-CR43-evidence.md` CT-ST-016 | Independent finding and current implementation evidence | The reported window follows the journal rename into `missing-*` and precedes moving root `store.id`. The modeled retry case does not call `Store::open` in that intermediate state and does not kill a process during a rename. |

## Proposed requirement record

| Attribute | Proposed value |
|---|---|
| ID | **DAT-8** (candidate; no DAT-8 found in `docs/requirements.md`; reserve permanently if approved) |
| Title | Interrupted Store set-aside is not a completed first launch |
| Statement | **While a Store set-aside operation is incomplete, the Game shall not report the affected data directory as a successfully initialized first-launch store.** |
| Rationale | A partially moved prior Store can leave an empty/schemaless DB and a root `store.id` while the data-bearing journal is under `missing-*`. The current first-launch classification cannot distinguish this state from valid first launch. This requirement captures Brian's approved Option A intent and prevents a new initialization from obscuring an unresolved recovery operation. |
| Type / level | Functional; system requirement, Store recovery behavior |
| Parent / source | `DAT-5` (refines); CR-45 human approval `chess-a0r.22` (decision authority); finding `chess-a0r.3.81.8` (problem source) |
| Related decisions / conflicts | D-126/D-137 and D-127 are related constraints requiring reconciliation; the derivation is from DAT-5 recovery need plus the approved CR-45 decision, not from those decisions. Conflicts with the current root-only first-launch classification in SDD note 29 / D-137 and potentially note 14. |
| Allocation | Provisional system allocation to Store open/create-fresh recovery and the App's Store recovery outcome; element IDs and interface split are **TBR** pending SA G2 design. Existing SDD element `DD-ST-005` is a candidate allocation, not confirmed for all App-visible behavior. |
| Priority / criticality | Must for CR-45 scope; no safety classification assigned. |
| Verification | Test + analysis; verification IDs proposed below. |
| Owner | Systems Engineer for trace; Store/App owners for implementation evidence; Brian is G2/G3 decision authority. |
| Status / version | Proposed v1.0, not approved or baselined. |
| Change reference | CR-45, `chess-a0r.22`, B12. |

**Original DAT-5 text is retained verbatim in the source table above.** No text in `docs/requirements.md` was changed.

## Requirement quality check

| Candidate | Characteristic | Result | Evidence / disposition |
|---|---|---|---|
| DAT-8 | Singular | Pass | One required outcome: do not report an incomplete set-aside as a successful first launch. Recovery mechanism is deliberately outside the statement. |
| DAT-8 | Unambiguous | Conditional | “Incomplete” and “successfully initialized first-launch store” need state/interface definitions in the approved SDD. Architecture must identify the completion point and observable open outcome before implementation. |
| DAT-8 | Verifiable | Conditional | Binary outcome can be tested at every defined interruption state. Verification setup and exact observables depend on the approved state model and Store/App interface. |
| DAT-8 | Solution-neutral | Pass | No marker, lock, rename order, error variant, or API is prescribed. |
| DAT-8 | Traceable | Pass as proposal | Parent DAT-5, selected CR-45 decision, finding, and candidate verification links are stated. Allocation and verification IDs remain proposed pending approval. |
| DAT-8 | Feasible | TBD | Feasibility depends on SA's design and evidence of filesystem/process behavior; no feasibility claim is made. |

## Proposed verification trace

No standalone RVTM/VCRM was found in the repository. These rows are proposed links to be entered into the project verification records under CR-45 after G2; they are not existing IDs or evidence.

| Verification ID (proposed) | Requirement | Method / level / phase | Objective and setup | Success criteria (fixed before execution) | Evidence / limits |
|---|---|---|---|---|---|
| `CT-ST-091` — Interrupted set-aside state matrix | DAT-8 | Test / Store component / development | For each interruption point enumerated by the approved architecture, run `create_fresh` on a directory with preserved prior-store provenance; terminate the process at the point; on a fresh process, call `Store::open` before any retry. Include the reported state (journal already in `missing-*`, root `store.id` remains). | For **every** enumerated boundary, the unresolved state is not reported as a successfully initialized first launch. The outcome must be either an explicit recovery-required/failure response or a completed, auditable recovery/reconciliation before any first-launch success. The test records that no prior data is deleted/overwritten and that every pre-operation file remains byte-identical or is present byte-identically in the approved recovery/archive location. Any extra benign files and allowed side effects must be listed by the approved design before running. | Test report, process termination point, before/after path+hash manifest, `Store::open` outcome. No physical power-loss claim. Exact failpoint/boundary list is TBR to SA. |
| `CT-ST-092` — Retry / reconciliation convergence | DAT-8 | Test / Store component / development | From each recoverable interrupted state, retry the approved resume/reconcile operation, then repeat the operation once. | First retry reaches the approved consistent final state without data loss, duplicate archive, or overwrite. The second retry is idempotent: same logical state and byte-identical preserved prior data; no additional archive or data mutation except explicitly permitted metadata recorded in design. | Test report and manifests; final state definition TBR to SA. |
| `CT-ST-093` — First-launch and completed-set-aside controls | DAT-8 | Test / Store component / development | Exercise pristine first launch, an empty DB with only valid root identity/layout and no incomplete operation, and a completed set-aside followed by the approved first-launch/recovery path. | Pristine and approved completed states retain the intended first-launch behavior; no false recovery-required result. An incomplete state differs observably from these controls. | Test report and outcomes; exact state fixtures trace to NF4-1..3, NF4-15 and approved design. |
| `IT-DAT5-01` — App-visible interrupted recovery outcome | DAT-8, DAT-5 | Test / Store-App integration / system verification | Launch the App with each representative interrupted state; exercise the Store result through the user-facing recovery route. | The App does not present or execute a silent new first launch while the set-aside remains incomplete. It presents the approved recovery outcome; choices do not delete/overwrite preserved prior data. After successful reconciliation, expected first-launch/recovery behavior matches the approved contract. | Integration report with App and Store configurations, UI outcome, preserved-file manifest. Exact UI wording/choice is TBR to App SDD review. |

### Coverage and trace status

| Trace element | Current status |
|---|---|
| DAT-5 → DD-ST-005 / Store open and recovery | Confirmed by Store SDD element table. |
| DAT-5 → existing verification | Partial: DAT-5 inspection, deleted-store experiment, backup/restore checks exist; none covers partial set-aside interruption. |
| DAT-8 → CR-45 decision | Proposed/authorized derivation; CR approval is recorded, but exact requirement wording still requires G2 approval. |
| DAT-8 → DAT-5 | Proposed `refines` link; DAT-5 need/requirement is system-level recovery behavior. |
| DAT-8 → D-126/D-137 / D-127 | Related/conflicting constraints, not parent links. Controlled reconciliation required. |
| DAT-8 → `CT-ST-091..093`, `IT-DAT5-01` | Proposed `verified-by` links only; IDs must be checked/registered at G2. No result exists. |
| Datastore preservation → byte evidence | Supported by CT-ST-016 existing comparison approach, but no evidence yet covers `Store::open` after interruption. |

Definition coverage for the new requirement is proposed; achievement coverage is **0% / Not Run**. The project-wide requirement coverage percentage is not computed because no standalone RVTM or VCRM was found; no orphan/childless totals are claimed.

## Conflict and impact register

| ID | Severity | Conflict / gap | Evidence | Required action |
|---|---|---|---|---|
| SE-CR45-01 | Major | DAT-5's current statement and pass criteria do not normatively define the split-set-aside state; the new dated notes discuss empty/root provenance but not moved provenance. | DAT-5 §5; D-126/D-137; finding `.3.81.8`. | Approve or revise DAT-8 at G2 and add its trace/verification rows under CR-45. |
| SE-CR45-02 | Major | Store SDD note 14 and note 29 imply different `Store::open` outcomes for the same intermediate state. | SDD §3.9.1 notes 14 and 29. | SA proposes exact state and API; reconcile historical notes without erasing their change history. |
| SE-CR45-03 | Major | The finding's expected behavior currently lacks a system requirement and a test that opens the Store before retry. | CT-ST-016 evidence and `.3.81.8`. | Register CT-ST-091 and relevant integration verification after G2. |
| SE-CR45-04 | Major | DAT-8 completion state, recovery user interaction, and Store/App allocation remain unresolved. | Store SDD and absent standalone RVTM; SA work is concurrent. | Align with SA proposal; define user-visible response and state ownership before implementation. |
| SE-CR45-05 | Major | Process termination tests cannot establish power-loss durability. | Existing release risk `chess-a0r.3.71`; no power-loss test evidence. | Keep physical power-loss durability as an open risk; do not claim it is verified by CT-ST-091. Any guarantee/acceptance needs suitable platform evidence and human G3 disposition. |

## Assumptions and open items

- **A-01:** Brian's CR-45 Option A approval establishes that the interrupted set-aside must remain distinguishable from a valid first launch until safely resumed/reconciled. It does not approve the proposed sentence or implementation.
- **A-02:** The Store SDD's existing first-launch outcome has an observable result (`OpenedStore.first_launch`) in the software interface; the design review must confirm the exact system-level observable and App behavior.
- **TBR-01 — SA, before G2:** define “set-aside started” and “set-aside complete” state boundaries, and identify every transition boundary for CT-ST-091.
- **TBR-02 — SA/App, before G2:** identify the Store/App allocation and user-visible behavior for incomplete, resumed, and unrecoverable states.
- **TBR-03 — SE, at G2:** confirm DAT-8 ID availability and enter the approved requirement and verification IDs in the controlled requirement/RVTM source. DAT-8 appears unused in the available `docs/requirements.md` search; project-wide uniqueness is not claimed beyond that search.
- **TBD-01 — SA / platform owner, before any durability claim:** supported filesystem sync/rename guarantees and power-loss evidence. Process-kill tests do not close this item.
- **Unverified:** no implementation, test, concurrency, malformed-marker, downgrade, actual process-kill, filesystem durability, or system integration behavior was verified for this proposal.

## Questions for G2

1. Is the DAT-8 requirement statement and its “incomplete/completed” state boundary acceptable, or should it be revised to match the SA state model?
2. Does the SA design preserve the criterion that no successful first-launch result is observable until the set-aside is resolved, including error and downgrade cases?
3. Approve the proposed verification set and allocation, or return it for revision after the App-visible outcome is defined?

## Next step

The System Architect should align the proposed requirement with the marker/recovery state model, interfaces, failure outcomes, and downgrade behavior. The SE and SA proposals then form the human G2 review package. The task does not edit controlled requirements or SDDs, pass G2/G3, accept risk, or claim verification evidence.
