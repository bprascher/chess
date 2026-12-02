# CR-47 `analysis_used` requirement and verification trace proposal

**Artifact:** CR-47-SE-TRACE, v1.0  
**Date:** 2026-12-01  
**Owner / stance:** Systems Engineer / Engineer  
**Baseline context:** B12; CR-47 Option A approves the change request and work graph only  
**Bead:** `chess-19w.2`  
**Status:** Proposal; no controlled requirement, SDD, or RVTM was edited; no test was run.

## 1. Authority conclusion

The approved sources establish the required data meaning, but do not fully approve the App allocation/source contract:

| Source | Verbatim source text | Authority and trace conclusion |
|---|---|---|
| DAT-3, `docs/requirements.md` §5, agreed 2026-10-26 | “Store for each game … whether analysis was used” | Approved system-level requirement. It requires the persisted per-game fact; it does not state the App's terminal/replay data source or failure behavior. Parent of this proposed trace. |
| D-138, `docs/architecture.md` §D-138; human decision bead `chess-a0r.3.52` | “`analysis_used` is a **latch**: `finalize_game` stores `max(stored, request)`; the flag never goes from true to false … `set_analysis_used` is the only durable record of a Training grant until `GameEnd`; an overwrite after a crash could erase it.” | Approved architecture decision recorded as decided by Brian on 2026-11-23. It establishes monotonic stored meaning and specifically identifies the durable Store value before `GameEnd`. The decision table classifies the meaning of this stored value as G3. |
| App SDD §7.6 / §11.1, `docs/design/SDD-chess-app.md` | The `GameEnd` payload includes `analysis_used`; §11.1 says the gateway sets `GAME.analysis_used` at first grant and “a store failure here is logged and does not block the analysis.” | Existing App SDD material describes grant-time storage but leaves an inconsistency: analysis can be granted despite failure to persist its latch. The terminal/replay source is not stated in the normative text reviewed. |
| App SDD §11.5 dated note, `docs/design/SDD-chess-app.md:1588` | “`analysis_used` is a latch (D-138). Read `set_analysis_used` (idempotent) as `latch`. The gateway calls it at grant time and also puts the accumulated value in `GameEnd`; the store ORs it.” | This provides a candidate App allocation that aligns with D-138, but the containing note is explicitly “not reviewed, not approved” (`§11.5` header at lines 1594 onward). It is not treated as a baselined App contract. |
| SWE classification / independent review | Both live terminal persistence and terminal replay construct `FinalizeInputs { analysis_used: false }`; Store OR preserves its row but cannot reconstruct a `true` fact from a `false` `GameEnd`. Review FIND-APP-A-REV-001 calls the breach conditional until App contract authority is resolved. | As-built evidence identifies a trace gap. It does not by itself approve the proposed source rule. See `.pm/CR-47-analysis-used-classification-B12.md` and `docs/engineering/review-chess-app-A-partial-2026-12-01.md`. |

**Resolution:** DAT-3 + approved D-138 establish that a granted Training analysis fact must remain true in stored game data and must not be overwritten to false. The precise App allocation and failure behavior remain unresolved because §11.5 is unapproved and §11.1 allows analysis to continue after a grant-time Store write error. Brian must decide at the proposed G3 review whether to adopt the §11.5 handoff as the controlled App contract, or return it for an alternate contract. The PM must not infer approval from CR-47 Option A.

## 2. Proposed trace (not controlled)

| Link | From → To | Link type | Rationale / status |
|---|---|---|---|
| TR-47-01 | DAT-3 → App terminal/replay `GameEnd.analysis_used` | allocated-to (proposed) | The App assembles the journal fact that lets Store reconstruction preserve per-game analysis usage. The element allocation/source is pending Brian's G3 decision. |
| TR-47-02 | D-138 → Store `GAME.analysis_used` latch / `GameEnd` application | constrains (proposed) | The Store result is monotonic: `max(stored, request)`; once true it cannot become false. The D-138 decision is approved. |
| TR-47-03 | App SDD §11.5 → grant-to-`GameEnd` handoff | source / proposed adoption | Aligns with D-138 and DAT-3, but is currently unapproved. Do not record as confirmed until G3. |
| TR-47-04 | `GameEnd.analysis_used` → journal replay / Store reconstruction | verified-by (proposed) | Applying an existing `GameEnd` must reconstruct the same Boolean in the Store row; no result exists in this proposal. |

## 3. Proposed verification cases

These identifiers and criteria are proposed for controlled registration after G3. They are not existing test IDs or evidence. **Definition coverage:** proposed cases cover the source and state transitions below. **Achievement coverage:** 0%; all are Not Run.

| Proposed ID | Requirement / decision | Method / level / phase | Setup and objective | Fixed pass criteria | Evidence / status |
|---|---|---|---|---|---|
| `CT-APP-AU-01` live grant to terminal journal | DAT-3; D-138; proposed App allocation | Test / App-Store integration / development | For a Training game, grant `LiveAnalysis`, confirm grant success, then end the game and inspect `GameEnd` and Store `GAME` row. Repeat with `WhatIf`. | For each grant kind, if grant success is acknowledged before terminalization starts, `GameEnd.analysis_used == true` and the Store row is true after finalization. With no successful grant, both values remain false. Zero mismatches in each deterministic case. | Journal payload and Store row captured from same build/config; Not Run. Exact grant acknowledgment linearization is TBR to App/SA before G3. |
| `CT-APP-AU-02` terminal replay synthesis | DAT-3; D-138; proposed App allocation | Test / App-Store integration / development | Replay a valid terminal journal whose `Ended` is present but whose `GameEnd` is absent, through the existing path that synthesizes finalization. Exercise true and false latch fixtures. | In the true fixture, synthesized `GameEnd.analysis_used == true` and Store row is true. In the false fixture, both are false. Zero mismatches per fixture. | Replay input, synthesized journal record, and Store row; Not Run. Fixture construction must use the approved latch authority. |
| `CT-APP-AU-03` rebuild from persisted `GameEnd` | DAT-3; D-138 | Test / Store component / development | Build an empty Store from journals containing `GameEnd(true)` and `GameEnd(false)` for separate games. | Replay produces true for the true payload and false for the false payload; one application of the same journal again does not change either result. Zero mismatches. | Exact journal bytes and resulting rows; Not Run. Confirms the Store-side reconstruction contract independently of live source selection. |
| `CT-APP-AU-04` failed grant-time latch write | DAT-3; D-138; App SDD §11.1 conflict | Test / App-Store integration / development | Inject a deterministic Store failure in `set_analysis_used` before the gateway reports grant success; then exercise the decided grant outcome and terminalization. | **Decision-dependent:** under the recommended G3 contract, a grant whose latch is not durable is not acknowledged as successful (or an approved equivalent preserves the fact in a crash-safe way). No execution may produce an acknowledged analysis grant with `GameEnd=false`. If analysis is allowed to continue despite failure, the behavior and crash window must be explicitly accepted and bounded by Brian; no test can prove crash recovery of an unpersisted fact. | Fault injection result, grant acknowledgment, journal/row values, user-visible outcome; Not Run. Current SDD says failure is logged and does not block analysis, which conflicts with the recommended pass rule. |
| `CT-APP-AU-05` grant/finalize ordering | DAT-3; D-138 | Test / App-Store integration / development | Exercise all scheduler-controlled orderings of grant request, durable Store latch completion, grant acknowledgment, and terminalization start; include a concurrent finalize attempt. | For every ordering in which grant success is acknowledged before finalization starts, final `GameEnd` and Store row are true. A grant after the Store has ended the game is refused as an ordering defect and does not alter a false terminal fact. No ordering may produce an acknowledged grant followed by a false journal value. Repeat each deterministic ordering 100 times; zero mismatches. | Event/lock trace and persisted payloads; Not Run. The 100 repetitions are a stability check, not statistical reliability evidence. Exact actor/lock model is TBR to SA/SWE. |

### Verification boundaries

- These cases verify application/component and integration behavior. A system-level claim that all analysis usage is stored requires trace to DAT-3 and G3 review of the persistence/recovery meaning.
- A Store write failure followed by a process crash before any other durable record cannot be repaired by later journal replay. Either prevent successful grant acknowledgment until the latch is durable, or ask Brian to accept a precisely stated residual gap. Do not mark the requirement achieved by passing only the happy path.
- Do not infer power-loss behavior from process termination tests. If the selected contract claims power-loss persistence, the responsible design must specify supported filesystems and durability evidence separately.
- If verification reveals a new journal record, field, payload meaning, or released-format compatibility effect, stop and return through change control; current evidence indicates an existing Boolean field, but no release-state inventory was performed here.

## 4. G3 decision request (for the later gate package)

**Question for Brian:** adopt the proposed App contract that an acknowledged Training analysis grant is represented in live and synthesized terminal `GameEnd`, with the Store latch as the durable authority, including a defined response when the grant-time write fails?

| Option | Effect | Assessment |
|---|---|---|
| A. Adopt controlled handoff (recommended) | Approve an SDD amendment under CR-47: the grant's accumulated latch reaches both live and replay-generated `GameEnd`; a successful grant cannot be acknowledged until the durable fact is preserved, or an equivalent crash-safe mechanism is explicitly designed. | Best alignment with DAT-3 and D-138; requires resolving the current §11.1 Store-error behavior and verifying failure/order cases. This option is a recommendation only. |
| B. Return the App source rule for redesign | Keep the requirement and D-138 intact, but require SE/SA to propose an alternate source/failure contract before implementation. | Appropriate if the current App allocation cannot guarantee the required data fact; adds design work. |
| C. Retain the current “log and continue” failure behavior and accept a possible lost analysis fact | Explicitly accept the condition where the latch write fails and a later rebuild cannot recover that grant. | Would need a documented waiver or requirement change; conflicts with the approved D-138 rationale and DAT-3 objective. Not recommended. |

No option is selected by this artifact. CR-47 approval is not a G3 decision. The G3 gate must remain open and block `.19w.3` implementation until Brian's decision and the agreed evidence/rollback package are recorded.

## 5. Findings, assumptions, and open items

| ID | Severity | Item | Owner / action |
|---|---|---|---|
| SE-CR47-01 | Major | App §11.5 handoff is unreviewed/unapproved even though DAT-3 and D-138 define the persisted fact. | Brian at G3: adopt or return the App source rule. |
| SE-CR47-02 | Major | §11.1 allows analysis after the grant-time Store latch write fails; a crash before terminalization can lose the only durable fact. | SWE/SA propose failure semantics; Brian decides residual risk at G3. |
| SE-CR47-03 | Major | No evidence yet establishes ordering between successful grant acknowledgment and finalization under concurrency. | SA/SWE specify serialization/linearization; verify CT-APP-AU-05. |
| SE-CR47-04 | Minor | No current verification trace or evidence was found for live/replay/rebuild parity. | Register proposed CT-APP-AU-01..05 only after G3. |

**Assumptions**

- A-01: `analysis_used` is meaningful for Training grants as described by DAT-3 and D-138; Strict/unrated behavior is outside this CR unless the App source contract says otherwise.
- A-02: Existing `GameEnd.analysis_used` Boolean is the persisted journal carrier; no schema change is proposed in this trace.
- A-03: “Successful grant” must have a defined acknowledgment point; this artifact leaves that point TBR rather than inventing actor/lock semantics.

**Open items (TBR/TBC)**

- TBR-SE-01 (Brian, at G3): approve adoption of the App handoff contract or return for alternatives.
- TBR-SA-01 (System Architect, before G3): identify the grant acknowledgment/terminalization serialization and Store interface that preserve the latch.
- TBR-SW-01 (Software Engineer, before implementation): specify user-visible and retry behavior if `set_analysis_used` fails.
- TBC-SE-01 (SE, before verification baseline): register unique test IDs and exact fixture/test procedure in the controlled verification source.
- Unverified: no test, build, runtime reproduction, concurrency experiment, release data inventory, or compatibility review was performed by this task.

## 6. Next step

Reconcile this trace with `.pm/CR-47-analysis-used-classification-B12.md`, then present the App source/failure contract as a G3 human decision package before `.19w.3`. Until Brian decides and applicable work is accepted, keep FIND-APP-A-REV-001 open; do not edit controlled docs or implementation.
