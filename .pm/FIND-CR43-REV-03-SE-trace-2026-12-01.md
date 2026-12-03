# FIND-CR43-REV-03 — Systems Engineering Requirements and Verification Trace

**Artifact:** FIND-CR43-REV-03-SE-TRACE, v1.0  
**Date:** 2026-12-01  
**Owner / stance:** Systems Engineer / Reviewer  
**Baseline context:** B10  
**Scope:** Read-only trace of the interrupted Store set-aside finding to approved requirements, decisions, design, and available verification evidence.  
**Disposition:** Accept with comments; requirement intent is not explicit enough to treat the finding's expected `Store::open` result as a confirmed system requirement. A verification gap is confirmed.

## Result

The approved system requirement DAT-5 does not explicitly state what the application must do when `Store::create_fresh` is interrupted after moving some provenance files but before completing the set-aside. DAT-5 defines startup integrity and recovery behavior, and its dated notes define missing-store and empty-database cases. The later D-137 / SDD note 29 rule nevertheless permits an empty or schemaless database with only `store.id` and an empty layout to complete first launch. `missing-*` is excluded from provenance detection. Therefore, after `journal/` has moved into `missing-*` while a valid `store.id` remains at the root, the root can satisfy the accepted first-launch rule.

The expected outcome in FIND-CR43-REV-03—`Store::open` returns `Missing`, writes nothing, and a retry safely completes the operation—is supported by the older SDD §3.9.1 note 14 text (“while any trace remains”) but is not reconciled with the later, controlling D-137 / note 29 classification. It is not an unambiguous requirement-level obligation today.

The verification gap is confirmed. Existing NF4 and CT-ST-016 tests cover remaining provenance traces at the root, refused opens, and retry/set-aside behavior. They do not test an interruption after a real journal is moved but before `store.id` is moved, followed by `Store::open` before retry. The existing modeled retry test also does not inject a rename failure or kill a process.

**Recommended change-control path:** Do not alter DAT-5, D-126/D-127, the SDD, or code under this trace task. Raise/continue a CR that asks Brian to choose whether interrupted set-aside must be distinguished from valid first launch. If that behavior is chosen, add a controlled requirement clarification or derived requirement and verification case, reconcile the superseded SDD note 14 text with note 29, then obtain the required G2 design decision and G3 stored-state/release acceptance before implementation and closure. The Architect's marker recommendation is a candidate design, not an approved requirement or implementation direction.

## Source register

| Source ID | Authority / status | Evidence used |
|---|---|---|
| DAT-5 | Approved system requirement in `docs/requirements.md` | Startup integrity check, user notification, restore offer, damaged-file preservation; missing-store prompt; dated verification cases. |
| DAT-5 dated notes, CR-26/CR-29 | Decision history recorded under DAT-5 | Empty/schemaless database with provenance traces is refused; `store.id` alone remains first launch; the statement and existing pass criteria remain unchanged. |
| D-119 / D-126 / D-127 / D-137 | Architecture decision records in `docs/architecture.md`, Addenda M–O; CR-43 ruling in `chess-a0r.3.80/.81` | D-126 trace classification; D-127 empty database accepted by `create_fresh`; D-137 sidecars are not provenance traces and `store.id` alone is first launch. CR-43 confirms D-127 and retains D-126. |
| DD-ST-005; SDD Store §3.9.1 notes 14, 22, 23, 29, 32 | Approved/dated design record; note 14 predates and is inconsistent with later note 29 on the partial state | Note 14 says an interrupted split leaves `Store::open` answering `Missing` while any trace remains; note 29 says `missing-*` is ignored and `store.id` alone is first launch. |
| NF4-1…NF4-19, Store rework specification §2.6 | Proposed/implemented component verification cases in `docs/engineering/store-rework-specs.md` | Root-level empty database, `store.id`, provenance trace, repeat refusal, `create_fresh` and concurrency cases; no moved-journal-plus-root-`store.id` open case. |
| CT-ST-016 | Component-test specification and evidence `docs/engineering/step2-store-CR43-evidence.md` | Current test suite includes a modeled collision/partial-destination retry; evidence states no process kill or injected rename failure and no `Store::open` check in that intermediate state. |
| FIND-CR43-REV-03 | Independent software review and finding `chess-a0r.3.81.8` | Identifies journal moved, valid root `store.id` remaining, and missing `Store::open` observation before retry. |
| DAT-5 verification row | `docs/requirements.md` | Inspection of corrupt-file message/restore offer and byte preservation; experiment deleting the store after first use and checking fresh/import choices; restore/backup cases. It does not include partial set-aside interruption. |

No standalone RVTM, VCRM, or verification matrix file was found in the repository file search. `docs/test-strategy.md` is the general verification strategy; requirements and component cases are distributed across `docs/requirements.md`, the Store SDD, and `docs/engineering/store-rework-specs.md`. Accordingly, this report does not claim a complete project-wide traceability audit.

## Trace assessment

| From | Link / evidence | To | Status and rationale |
|---|---|---|---|
| DAT-5 | Explicit source/design allocation | DD-ST-005 / Store open and recovery | **Confirmed** — SDD element table explicitly allocates the integrity check and restore path to DD-ST-005 and cites DAT-5. |
| DAT-5 | Explicit dated verification references | DAT-5 inspection / experiment cases | **Confirmed** — source requirement lists corrupt-file preservation and missing-store choices; these do not cover an interrupted partial set-aside. |
| DAT-5 | Explicit related reference in decision record | D-126 / D-127 | **Source/decision link confirmed; derivation not asserted.** The dated DAT-5 text cites the decisions, but that is not proof that DAT-5 requires the finding's exact intermediate-state disposition. |
| D-126 / D-137 | Decision rule | SDD note 29 and `Store::open` NF4 behavior | **Confirmed** — root provenance traces cause `Missing`; `missing-*` and `store.id` alone do not. |
| D-127 | Decision rule | SDD note 23 and `Store::create_fresh` | **Confirmed** — a readable empty/schemaless database may remain in place and first launch may complete. |
| SDD note 14 | Design statement | FIND-CR43-REV-03 expected `Missing` on split set-aside | **Conflicting / superseded in part.** Later D-137 / SDD note 29 permits the described root state. The approved documents need controlled reconciliation; this report does not select which statement governs the finding. |
| NF4-4…NF4-9, NF4-14 | Verification cases | Empty database with root provenance traces | **Confirmed coverage of listed root states only.** Not equivalent to files already moved under `missing-*`. |
| NF4-15 / CT-ST-016 | Verification cases | `create_fresh` set-aside and retry | **Partial.** Retry/collision is covered; the evidence says the current interruption case models a pre-existing partial destination and checks a second create call, not `Store::open` between moves. |
| FIND-CR43-REV-03 | Finding expectation | New verification case for interrupted rename + `Store::open` + retry | **Suggested link.** It directly addresses the identified hole, but no approved requirement or RVTM record currently links this case. Human/design disposition is required before treating it as normative. |

### Trace graph

```mermaid
flowchart LR
    DAT5[DAT-5 approved system requirement]
    D126[D-126 provenance trace decision]
    D127[D-127 empty DB create_fresh decision]
    D137[D-137 sidecar and store.id classification]
    SDD14[SDD note 14: split traces -> Missing]
    SDD29[SDD note 29: missing-* benign; store.id alone -> first launch]
    NF4[NF4-4..9 / NF4-14 root trace tests]
    CT[CT-ST-016 set-aside / retry]
    FIND[FIND-CR43-REV-03 intermediate-state finding]
    NEWTEST[Suggested: injected interruption -> Store::open -> retry]

    DAT5 -->|allocated to| SDD14
    DAT5 -->|related decision; derivation not asserted| D126
    D127 --> SDD29
    D126 --> SDD29
    SDD14 -. conflicts with later state rule .-> SDD29
    SDD29 --> NF4
    D127 --> CT
    FIND -->|coverage gap| NEWTEST
    SDD29 -->|current behavior permits first launch| FIND
```

## Verification coverage by state

| State / transition | Existing ID(s) | Expected / recorded coverage | Gap |
|---|---|---|---|
| Pristine first launch; empty DB only | NF4-1, NF4-2 | First launch completes. | None identified for this analysis. |
| Empty DB + valid `store.id`, no provenance traces | NF4-3 | Opens as first launch and keeps ID bytes. | This is the accepted comparison state that makes the finding ambiguous. |
| Empty/schemaless DB + journal/backups/backup-file traces still at root | NF4-4…NF4-9 | `Missing`; no writes. NF4-14 repeats refusal and checks unchanged directory. | Does not cover a trace already moved to `missing-*`. |
| `create_fresh` after a `Missing` refusal | NF4-15; CT-ST-016 | Set-aside and successful first launch; preserve data. | Does not simulate a true interrupted sequence and then call `Store::open` before retry. |
| Interruption after journal rename, before `store.id` rename | FIND-CR43-REV-03 requested case; none found in NF4 list | Required by finding: `Store::open` returns `Missing`, writes nothing; retry safely completes. | **Not covered.** Current implementation test is a modeled pre-existing partial destination, then direct retry; no open observation. |
| Crash after marker durability / between each marker-aware rename / before finalization | Suggested by Architect Option A | No current test IDs because marker design is not approved or implemented. | Requires approved design, allocated verification IDs, and process-crash tests. Power-loss durability additionally needs suitable platform evidence. |
| Schema-bearing or unreadable DB in `create_fresh` | NF4-16; CT-ST-016 | `StoreExists`, nothing moved. | Not the finding state. |

The available evidence is component-level. DAT-5 is a system requirement: unit/component tests can provide lower-level evidence, but an app/store integration verification must also show the user-visible recovery disposition and that no first-launch path is exposed for the interrupted prior store, if that disposition is approved.

## Findings

| ID | Severity | Rule / characteristic | Evidence | Impact | Recommended action |
|---|---|---|---|---|---|
| SE-CR43-03-01 | Major | Traceability completeness / requirement ambiguity | DAT-5 and D-126/D-127 do not explicitly state the required result for a partially completed set-aside; SDD note 14 says `Missing`, while later D-137 / note 29 permits first launch when only `store.id` remains and `missing-*` is present. | The finding's required behavior cannot be claimed as an approved system-level requirement. A marker or changed open behavior would alter the current accepted state classification and needs human decision. | In a CR, ask Brian whether interrupted set-aside must remain distinguishable from valid first launch. If yes, author a controlled requirement clarification or derived requirement with rationale and trace to DAT-5/D-126, then reconcile SDD notes and RVTM. If no, disposition the finding accordingly; do not call the current behavior a DAT-5 violation without that decision. |
| SE-CR43-03-02 | Major | Verification coverage gap | NF4-4…9 exercise traces present in root; NF4-15/CT-ST-016 exercises retry but current evidence says it does not call `Store::open` in the intermediate state or inject a process stop/rename error. | The key state transition is unverified; existing passing tests cannot show whether `Store::open` misclassifies it. | If Brian selects the non-open disposition, add an allocated test ID and a fault-injected/process-crash sequence: move a real journal, retain a valid root `store.id` and empty DB, call `Store::open`, assert non-open/no writes, retry, and compare root/archive content. Add unknown-marker/corruption/concurrency cases only if the marker design is approved. |

## Recommended change-control path

1. Keep this trace read-only and keep `.3.81.3` blocked pending the design disposition already recorded in Beads.
2. Present the confirmed design conflict and coverage gap to Brian as a choice: preserve current D-126/D-137 first-launch classification, or require interrupted set-aside to remain non-openable until safely completed. Option A (durable marker) is the Architect's recommendation, not the SE's approval.
3. If the non-openable behavior is selected, raise/approve a CR that includes: requirement/decision trace update; SDD reconciliation and marker state contract; error/recovery command mapping; test IDs and component plus integration verification; rollback/downgrade handling; concurrency and durability analysis; independent review; G2 before implementation and G3 acceptance before release. Do not rewrite historic notes.
4. Verify process-crash states at each relevant transition. Do not claim physical power-loss behavior from process-kill tests; the separate accepted power-loss risk remains governed by `chess-a0r.3.71`.

## Assumptions

- The Beads issue and project documents cited above are the controlling B10 records available in this checkout.
- The current later D-137 / SDD note 29 text controls the empty-DB classification over earlier descriptions in note 14 where they conflict; whether note 14's interruption promise remains independently binding is unresolved and belongs in the human/CR disposition.
- The absence of an RVTM/VCRM file in this checkout means traceability cannot be verified beyond the distributed requirement, SDD, specification, and evidence records.

## Open items (TBD/TBR/TBC)

- **TBD — Brian / PM, before `.3.81.3` resumes:** decide whether the interrupted set-aside state must be distinguishable from a valid first launch.
- **TBD — Systems Engineer / PM, if behavior is selected:** allocate a permanent requirement/verification ID and update the RVTM only under the approved CR.
- **TBD — System Architect / Software Engineer, if marker option is selected:** establish supported filesystem sync guarantees, exact failure disposition, concurrency/locking behavior, marker version/corruption policy, and rollback/downgrade handling before implementation acceptance.

## Questions for you

None are needed to complete this read-only trace. A human design/requirements decision is required before the finding's expected behavior can be treated as normative or implemented.

## Next step

PM verifies this trace against `chess-a0r.3.81.8.2`, then presents the CR-43 finding disposition and proposed change-control path to Brian. No requirement, SDD, RVTM, code, or baseline was changed by this assessment.
