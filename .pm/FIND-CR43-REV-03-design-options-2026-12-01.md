# FIND-CR43-REV-03 — Recovery Design Options

**Mode:** Decision / architecture analysis (read-only)  
**Baseline:** B10  
**Finding:** `docs/engineering/reviews/REV-store-create-fresh-2026-12-01.md`, finding 03  
**Status:** Architect recommendation for review; no human gate passed  
**Skills:** `architecture-governance`, `interface-contracts`, `decision-records`, `se-change-config-management`; supporting `data-architecture`, `architecture-evaluation`.

## Scope and evidence

This assessment considers only recovery semantics for an interrupted fresh-store set-aside. It does not change code, SDD, requirements, or B10.

Evidence reviewed:

| Evidence | Relevant point |
|---|---|
| `fresh.rs` (`create_fresh`, `prepare_fresh`) | Fresh creation prepares the existing root, then calls `Store::open`. Existing candidates are renamed individually; `store.id` sorts last. |
| `open.rs` NF4 | Empty DB plus `store.id` can be accepted as first-launch state; `missing-*` is excluded from recognized provenance traces. |
| `datadir.rs` | `missing-*` is intentionally benign; named data traces determine recovery disposition. |
| SDD §3.9.1 notes 14, 22, 23, 27; §11.4.23 | D-119 set-aside semantics, D-126 empty-DB disposition, D-127 acceptance of empty DB, and benign `missing-*` are recorded. |
| Approved `.pm/CR-43-D119-empty-database-reconciliation.md` | Approved D-126/D-127 constraints used here; exact approved wording should be rechecked by the PM before any change request. |
| Review finding 03 | Identifies the intermediate case where journal data has moved but a valid root `store.id` remains, leaving an empty DB and no recognized provenance trace. |

**Unverified:** I did not execute the implementation or reproduce a crash. The precise rename ordering, durability guarantees (file and directory sync), concurrent-call behavior, and full approved D-126/D-127 text require implementation/package confirmation. The evidence above is source inspection only.

## Finding analysis

The root can be observationally identical in two histories:

1. A legitimate empty first-launch database with a valid `store.id`, which D-126/D-127 permit `Store::open` to accept and complete.
2. A partially completed set-aside in which journal/provenance files have already moved beneath a `missing-*` directory, while the root still contains the valid `store.id` and empty DB. Since `missing-*` is benign and excluded from provenance detection, root-only inspection yields the same accepted state.

Renaming `store.id` earlier does not eliminate ambiguity: after it is moved, an empty DB with no remaining trace may also satisfy the accepted empty-first-launch rule. Reordering individual renames is therefore insufficient unless a durable discriminator or atomic root-level transaction is added.

## Drivers and constraints

| ID | Driver | Measure / constraint |
|---|---|---|
| QAS-01 | Do not silently treat an interrupted set-aside as a normal first launch. | Every recoverable interruption state must cause `Store::open` to return the documented non-open disposition, or prove set-aside completion. |
| QAS-02 | Retry fresh creation safely. | Repeated `create_fresh` converges on one completed state without overwriting or losing prior user data. |
| CON-01 | Preserve approved D-126/D-127 behavior. | Valid empty-first-launch layouts remain accepted; approved boundary wording controls. |
| CON-02 | Retain set-aside data. | No automatic deletion of the archived store; restore remains possible. |

These are derived analysis drivers, not new approved requirements. Validation by Systems Engineering is recommended below.

## Options — [Architect]

| Option | Behavior | Compatibility and trade-offs |
|---|---|---|
| **A. Durable pending-set-aside marker (recommended)** | Before the first rename, atomically create and durably sync a versioned marker in the root identifying the operation/archive. `Store::open` sees it and returns Missing/RecoveryRequired without opening or mutating. `create_fresh` detects it and resumes/reconciles the same operation. Remove the marker only after all moves and relevant directory syncs complete; sync the root after removal. | Preserves normal D-126/D-127 layouts because only in-progress operations carry the marker. Adds a persistent format, marker corruption/version policy, locking, and sync requirements. Must never silently ignore a present or unknown marker. |
| **B. Stricter `Store::open` disposition based on `missing-*`** | Treat any `missing-*` directory as evidence of unfinished set-aside. | Alone, incompatible with completed set-asides if archives remain under `missing-*`: ordinary opens would remain blocked indefinitely. A completion signal is still required, making this effectively Option A or a new archive manifest. |
| **C. Keep current behavior and accept ambiguity** | Preserve D-126/D-127 interpretation; a partial state may open as first launch. | No compatibility cost, but fails the finding’s safety intent and allows fresh initialization to obscure the interrupted operation’s disposition. Only viable as an explicit human risk acceptance, not a technical correction. |
| **D. Atomic root replacement / directory transaction** | Build a complete new root in a sibling location and atomically switch it into place. | Could avoid per-file intermediate states, but portability, open handles, filesystem semantics, and preservation of the old root complicate it. No evidence here that the supported filesystems provide the required atomicity. Higher implementation and rollback risk. |

### Recommendation

Select **Option A**, subject to SDD/design and requirements trace review. It directly distinguishes an in-progress operation from both valid first launch and completed archive state. Use a stable operation identifier and archive destination in the marker; make the operation idempotent; serialize competing `create_fresh` calls; define a fail-closed policy for malformed/unknown marker versions. The marker must be durable before any source rename, and its removal must follow durable completion of all renames. Exact sync primitives and guarantees are **unverified** and must be established for supported platforms before implementation.

Option B by itself does not satisfy completed-store availability. Option D is not justified without a filesystem portability spike. Option C leaves the reviewed ambiguity open.

## Interface and state implications

- `Store::open`: add recognition of the pending marker before first-launch acceptance. Return an explicit existing non-open disposition if its API supports one; otherwise propose a typed error/disposition through design review. Do not silently initialize, repair, or remove the marker.
- `Store::create_fresh`: if a valid marker exists, resume/reconcile that operation, not create a second archive. If corrupt/unknown, stop and preserve all data for explicit recovery.
- Filesystem state: marker contains format version, operation ID, and intended archive name; avoid relying on timestamps as identity. Marker creation should use temp-file + atomic rename and parent-directory sync where supported. Archive moves and marker deletion need documented durability ordering.
- Concurrency: acquire the existing store operation lock (or introduce a store-root lock) across marker creation, moves, and finalization. Confirm current lock scope; source inspection in this analysis did not verify it.

## Crash windows and recovery

| Crash point | Required next `Store::open` result | Required retry behavior |
|---|---|---|
| Before marker is durable | Existing pre-operation layout remains authoritative; no rename should have started. | Begin a new operation. |
| Marker durable, before first rename | Non-open recovery disposition. | Resume same operation. |
| Between any two renames, including after `journal/` moved and before `store.id` | Non-open recovery disposition, regardless of remaining root traces. | Resume remaining moves without duplicating or overwriting archive entries. |
| All moves done, before completion durability | Non-open recovery disposition. | Verify archive, complete required syncs, then finalize. |
| Marker removal in progress / after removal | Marker removal must be atomic. After durable removal, normal D-126/D-127 disposition applies. | If marker remains, resume; if absent after durable finalization, treat as completed. |
| Marker malformed, unknown version, or archive conflict | Fail closed; preserve root and archive; surface actionable recovery error. | No automatic overwrite/delete. |

Power-loss behavior across actual supported filesystems is not established by this analysis. A design-level ordering claim is not proof of persistence.

## Rollback and verification

Rollback before release: remove the marker behavior only if no marker-bearing state can be produced or after a migration/recovery tool can safely interpret every emitted marker. After release, code rollback must remain marker-aware; otherwise an older binary could misclassify an in-progress operation. Preserve marker and archived data on downgrade. This makes marker format/version handling a one-way-door consideration.

Required verification cases: inject termination after marker sync and after each rename; specifically cover journal-moved/store.id-present; restart and assert `Store::open` does not return an opened first-launch store; retry `create_fresh` and assert convergence; repeat retries; conflict at destination; malformed and future-version markers; concurrent create/open; completed archive with marker removed; valid pristine first launch and valid empty DB per D-126/D-127; rollback/downgrade behavior. Add process-crash tests first; power-loss claims require platform-specific evidence.

**Fitness functions:** (1) Every injected in-progress state is non-openable by `Store::open`; (2) retry reaches completed state without data loss or duplicate archive; (3) valid completed and pristine states preserve approved disposition; (4) unknown marker never causes mutation. No test execution or prototype was performed.

## Change control and gates

This is a design recommendation, not approval to implement. Under B10, record the selected design as a CR delta and obtain required G2 design review and G3 verification/release review before baseline/closure, following project process. Reconcile any changed file-state/API contract with approved CR-43 D-126/D-127 language. Preserve baseline history and do not edit B10 in place.

**Gate estimate:** R2, score **10/14 (ESTIMATE)**: blast radius 2, reversibility 2, novelty 2, regulatory 0, cost 1, data loss 1, coupling 2. R2 is appropriate because persistent store state, compatibility, and crash recovery cross a release boundary. Score is an architect estimate, not a measured project classification. A filesystem durability spike could raise the gate if platform assumptions are not substantiated.

**Human decision required:** approve/reject Option A and its compatibility/API contract at the project’s G2/G3 gates. No human approval is claimed here.

## Systems Engineering handoff

Create a Systems Engineer task to trace this behavior to DAT-5 and the verification matrix: determine whether “an interrupted set-aside must not be accepted as first launch” is already implied by approved requirements and D-126/D-127, or whether a requirement clarification/change is needed; identify acceptance criteria and update RVTM only through the authorized change process. This analysis does not author or change requirements.

## [Review Board] desk pass

Review lenses: data integrity, failure recovery, interface contract, compatibility, testability, and change control.

**Findings only:**

1. **Open:** marker durability ordering and supported filesystem guarantees are not demonstrated; a process-crash test is not a power-loss test.
2. **Open:** marker version/corruption and downgrade behavior need a normative contract before release.
3. **Open:** current lock scope and concurrent `Store::open` / `create_fresh` interleavings were not verified.
4. **Open:** exact D-126/D-127 approved language and DAT-5 trace need PM/SE confirmation before treating compatibility as established.

No redesign or gate waiver is issued by this Board pass. Required evidence and human dispositions remain outstanding.

## Acceptance criteria disposition

| Criterion | Status | Evidence / gap |
|---|---|---|
| Read finding 03, SDD §3.9.1 notes 14/22/23/27, CR-43 package, `fresh.rs`, `store.rs` | **Met** | Reviewed requested artifacts; `store.rs` and related open/datadir logic inspected. |
| Explain why current state may be indistinguishable | **Met** | Empty DB + valid `store.id`; moved data resides in benign `missing-*`, excluded from provenance. |
| Compare at least two options including marker and stricter open disposition | **Met** | Options A–D above. |
| Assess D-126/D-127, crash windows, API/file state, rollback, test cases, G2/G3 and CR action | **Met with unverified evidence** | Analysis and verification matrix provided; exact approved text, sync guarantees and lock behavior remain unverified. |
| Recommend one | **Met** | Option A, conditional on design/review and durability evidence. |
| Identify SE task if requirement change implicated; do not author requirements | **Met** | SE handoff specified; no requirements authored. |
| Do not edit code/SDD or pass human gate | **Met** | Read-only assessment; no gate approval claimed. |

**Out of scope / not analyzed:** code execution, crash reproduction, power-cut testing, filesystem matrix, implementation design details beyond the recovery contract, requirement authorship, SDD amendment, and gate approval.
