# CR-48 UT-APP-16 verification trace proposal

**Artifact:** CR-48-SE-TRACE, v1.0  
**Bead:** `chess-i82.2`  
**Date:** 2026-12-01  
**Owner / stance:** Systems Engineer / Engineer  
**Baseline context:** B12; CR-48 Option A approved the change request and its task graph  
**Status:** Proposal only; no controlled requirement, App SDD, RVTM, source, or tests changed

## Result

Propose revising UT-APP-16's success predicate from strict equality with the input `Fact` to equality with a documented canonical form:

`record_to_fact(fact_to_record(f, ctx(f))) == C(f)`

`C(f)` is identity for every `Fact` except `Fact::Move { think_ms: None, .. }`, for which `C(f)` preserves every field except changing `think_ms` from `None` to `Some(0)`. This matches the currently observed integer journal payload and decoder behavior. The encoding and decoding behavior is not proposed to change.

DAT-3 is the parent requirement source for stored per-move time; the CR-48 human decision `chess-a0r.25` is the explicit authority for the proposed `None` → `Some(0)` canonicalization. DAT-3 does not itself define the distinction between absent time and measured zero. CR-48 Option A authorizes changing the App contract under the approved change path, but the System Architect must review the semantic impact before a controlled SDD/test-contract edit. If that review finds a consumer or requirement that relies on preserving the distinction, stop and return through change control.

## Authority and trace sources

| Source | Authority / status | Trace use |
|---|---|---|
| DAT-3, `docs/requirements.md` §5, agreed 2026-10-26 | Approved system requirement. It requires each game to store “per-move time,” among other game data. | Parent/source for preserving move-time information. It does not state whether absent time is semantically distinct from measured zero. |
| CR-48 human decision `chess-a0r.25` and CR bead `chess-i82` | Brian approved Option A on 2026-12-01; local B12 authorized. | Specific change authority for defining the codec's canonical form and revising UT-APP-16. This is not a G1 SA approval or permission to edit the controlled SDD directly. |
| Finding `chess-a0r.3.12.23` | Open major finding. | Identifies the exact strict-equality counterexample and requirement conflict. Must remain open until the approved contract is verified and the authorized finding disposition is applied. |
| App SDD §7.6 / §11.1 and UT-APP-16 | Current controlled design states the strict property for every `Fact`; UT-APP-16 table states `record_to_fact(fact_to_record(f, ctx)) == f`. | Existing claim to be revised under CR-48 only after SA review. Do not silently reinterpret it. |
| Architecture FF-3 / NFR-2 and App SDD RULE-5 | Existing replay/codec context for the conversion property. | Retain the existing assembler/context preconditions and the separate `record_to_replay_item` and supplemental-payload properties. |
| SWE classification `.pm/CR-48-think-ms-classification-B12.md` | Engineer proposal; no controlled changes. | Confirms the current integer payload and the Move-only normalization by static inspection; recommends G1 with SA approval before controlled App SDD/test-contract edits. |

### Proposed trace links

| Link ID (proposal) | From → To | Type | Rationale / status |
|---|---|---|---|
| TR-CR48-01 | DAT-3 → App journal codec's `Fact::Move.think_ms` mapping | `allocated-to` (proposed) | DAT-3 requires per-move time; App serializes the domain fact. The exact absence/zero semantics are not specified by DAT-3 alone. |
| TR-CR48-02 | Human decision `chess-a0r.25` → canonicalization `C(f)` | `derives-from` / decision basis (proposed) | Brian's Option A explicitly selected `None` → `Some(0)` normalization while preserving the integer payload. |
| TR-CR48-03 | App SDD FF-3 / RULE-5 and UT-APP-16 → revised canonical property | `refines` (proposed) | Replaces the known false strict equality with a property matching existing codec behavior; controlled wording awaits G1 SA approval. |
| TR-CR48-04 | UT-APP-16 → the variant/partition matrix below | `verified-by` (proposed) | The item covers variant completeness, canonicalization, Move adjunct data, and existing assembler preconditions. The matrix is a proposal; any additional permanent test IDs must be allocated through SWE/SA SDD review. |
| TR-CR48-05 | Finding `chess-a0r.3.12.23` → UT-APP-16 and its evidence | `addresses` (proposed) | The counterexample must be explicitly included; do not mark the finding closed based on the design change alone. |

These are proposed links, not entries in a controlled RVTM. No standalone RVTM/VCRM was found in the inspected CR-48 materials; therefore no project-wide coverage percentages or orphan counts are claimed.

## Proposed verification record

| Attribute | Proposed value |
|---|---|
| Existing ID | UT-APP-16 (retain; do not renumber) |
| Title | Journal codec reconstructs each supported `Fact` in canonical form |
| Requirement / source | DAT-3; CR-48 approved decision `chess-a0r.25`; FF-3 / RULE-5; App SDD UT-APP-16 under CR-48 |
| Method / level / phase | Test / `chess-app` component (unit) / development verification; use code inspection as supporting evidence for field mapping and payload compatibility |
| Preconditions | Existing `RecordCtx` / assembler rules are honored: `Start` uses `assemble_start`; `Move` has a `MoveCheck`; `Ended`, `Aborted`, and `Voided` use their respective assemblers. `ctx.wall_ms` is derived from `started_at` or `played_at` where required. |
| Success property | For every tested supported `Fact` and valid context, decoded `Fact` equals `C(f)`; no other `Fact` field or variant is normalized by CR-48. |
| Success decision | Zero mismatches across every directed vector in the coverage matrix below. The test report records counts per variant and input partition. If a generative property test is used, its configured case count and generator constraints are recorded; the present source inspection did not identify a project-specific case-count rule. |
| Payload compatibility | Existing integer payload shape and version remain unchanged. A pre-existing `Move` payload with `think_ms = 0` decodes to `Some(0)`; no schema/version/migration change is introduced. If a serialized fixture reveals otherwise, stop and escalate. |
| Result state | Not Run; no test evidence exists in this proposal. |

### Canonicalization function

```text
C(f) = f                                             unless f is Move with think_ms = None
C(Move{..., think_ms: None, ...}) = Move{..., think_ms: Some(0), ...}
```

The ellipses mean all other source fields are copied without change. `C` does not change `Fact` constructors, persisted data, or non-Move fields.

## UT-APP-16 coverage matrix

The current `Fact` enum has 14 variants. Each row below is required coverage. Where a variant has finite enum alternatives or optional partitions, exercise each listed alternative. For data fields with broad domains, include directed boundary values and the approved test generator's domain; record actual case counts in the result. This is a proposal, not a test run.

| Variant / partition | Encoding context / expected decode | Success criteria and supplemental checks |
|---|---|---|
| `Start` | `assemble_start`; standard and custom start; optional clock; UUID IDs | Decoded `Fact::Start` equals input. `started_at` matches record `wall_ms`; existing `rated` / `self_play` assembler-field property remains separate. |
| `Move` | `fact_to_record` with required `MoveCheck`; `think_ms` partitions `None`, `Some(0)`, positive `Some(n)`; `clocks_after` partitions `None` / `Some`; representative ply/UCI/time values | Decoded `Fact` equals `C(input)`. `None` encodes integer `0` and decodes `Some(0)`; `Some(0)` and positive values remain unchanged. `ply`, move, clocks, and `played_at` are unchanged. Record `wall_ms` matches context. `record_to_replay_item.fact == C(input)` and its `MoveCheck` equals the context `san`/`fen_after`. Partial-null clock pairs remain rejected by the existing error test. |
| `Takeback` | `fact_to_record`; representative `to_ply` values | `to_ply` unchanged; no other transformation. |
| `Clock` | `clocks`: `None` / `Some`; `running`: `None` / White / Black; both complete clock values | All legal combinations reconstruct exactly. Partial payload clock pair remains a typed decode error; it must not be mistaken for a canonicalization. |
| `DrawOffer` | `by`: White / Black | Side is unchanged. |
| `DrawDeclined` | `by`: White / Black | Side is unchanged. |
| `DrawDropped` | `by`: White / Black; both `EngineFailure` and `Suspend` causes | Side and cause are unchanged. |
| `Suspend` | `Detach`, `Shutdown`, `Recovered` | Cause is unchanged. |
| `Pause` | payload-free variant | Variant mapping remains `Pause` and reconstructs exactly. |
| `PlayResume` | payload `Resume` | Variant mapping remains `Resume` ↔ `PlayResume`; no implicit `SuspendResume`. |
| `SuspendResume` | payload-free `SuspendResume` | Variant remains distinct from `PlayResume`. |
| `Ended` | `assemble_game_end`; valid result/reason combinations | `Fact::Ended.outcome` reconstructs exactly. Existing separate supplemental-input property continues checking `ended_at`, ECO/name, `analysis_used`, hash, and time totals. |
| `Aborted` | `assemble_abort` | `Fact::Aborted` reconstructs exactly. Existing separate supplemental property continues checking `ended_at` and content hash. |
| `Voided` | `Reset` / `Unreadable`; `reset_player` None / Some UUID; `assemble_voided` | Reason and optional player reconstruct exactly. Existing separate supplemental property continues checking `ended_at` and written content hash; do not add a claim that hash recomputation is invariant. |

### Additional UT-APP-16 invariants retained

1. For all 14 variants, the decoded `Fact` is `C(f)` and the test does not assert the obsolete equality to the original `Move(None)` input.
2. Every non-`think_ms` field is checked for preservation; no unrelated codec mapping is weakened to make the canonical property pass.
3. `record_to_replay_item` continues to return the same Fact as `record_to_fact`; for Move, its `MoveCheck` still equals the stored `san` and `fen_after`.
4. Existing assembler preconditions and the separate supplemental-field properties remain in force. A `Fact` round trip alone does not prove supplemental `GameEnd`, `Abort`, or `Voided` fields round-trip.
5. Existing journal bytes use the integer representation. A fixture with integer zero decodes as `Some(0)`; no format version or schema changes are part of CR-48.
6. `None` versus `Some(0)` is intentionally not preserved across the codec boundary. Source-level consumers that distinguish these values must be searched and assessed by SWE/SA before controlled SDD edit; any meaningful consumer requires stop/escalation under change control.

## Coverage and gap analysis

| Check | Status | Evidence / gap |
|---|---|---|
| Parent/source trace | Partial, explicit | DAT-3 is the system parent for per-move time. CR-48 decision is the explicit authority for the specific canonicalization; DAT-3 alone does not state this rule. |
| Requirement/design conflict | Known, controlled change required | Existing UT-APP-16 strict equality conflicts with current codec output for `Move(None)`. The approved CR permits a proposed SDD correction, but the current text remains in force until SA approval and controlled edit. |
| Variant coverage | Proposed complete | Matrix enumerates 14 source `Fact` variants and identifies relevant option partitions. No result exists. |
| Verification coverage | Definition proposed; achievement 0% | UT-APP-16 and subcases proposed; all Not Run. A passing test result and evidence link are required to claim achievement. |
| Allocation | Proposed to `chess-app` journal codec | Static code paths are in `crates/chess-app/src/journal_codec.rs`; `MovePayload` is in `chess-store` and is unchanged. Store-level serialized fixture compatibility is included as a directed case. |
| Orphans / childless | Not computable project-wide | No standalone RVTM was found in the inspected files; do not claim totals. The proposed links above are not authoritative. |
| Supplemental record properties | Remain separately required | UT-APP-16 checks Fact equality; SDD separately requires assembler-only payload and MoveCheck data checks. Do not collapse or remove those properties. |

## Findings and required actions

| ID | Severity | Finding | Recommended action / owner |
|---|---|---|---|
| SE-CR48-01 | Major | DAT-3 requires per-move time but does not define whether absent time is equivalent to measured zero. CR-48 Option A explicitly chooses normalization for the codec contract, while the domain type still represents `None`. | Preserve the exact CR-48 decision link in the controlled SDD; SA must confirm no App contract depends on the distinction. If a consumer does, stop and return to Brian instead of broadening this trace. Owner: SA / SWE before `.24.3`. |
| SE-CR48-02 | Major | UT-APP-16 is described as a property for every Fact, but the inspected test is a directed variant corpus and no `proptest!` use was found in `chess-app/src`. Universal wording could overstate finite test evidence. | SWE/SA must either define a generative property and record its generator/case bounds, or scope the claim to the explicit tested variant/partition matrix and supporting inspection. Owner: SWE/SA before controlled SDD/test edit. |
| SE-CR48-03 | Minor | A value-level test can pass while an unrelated field silently stops being checked. | Retain the matrix checks for all other fields, clock optionality, MoveCheck, and assembler supplemental fields; reviewer verifies coverage. Owner: SWE at `.24.3` / `.24.4`. |
| SE-CR48-04 | Minor | Static compatibility inspection does not verify real serialized journal fixture behavior or released journal inventory. | Include integer-zero fixture decode and document that no production journal inventory/release-state check was done. Owner: SWE at `.24.3` / `.24.4`; escalate if schema/version change is found. |

## Required G1 review and decision boundary

The SWE classification proposes **G1 with System Architect approval before the controlled App SDD/UT-APP-16 edit**. That is a technical review prerequisite, not a human gate and not satisfied by CR-48 Option A. The SA review should:

1. Confirm the canonicalization is limited to this codec boundary and does not alter other `Fact` semantics.
2. Search App consumers for behavior that distinguishes `None` from `Some(0)`; do not rely only on `TimeTotals` treating missing as zero.
3. Confirm the UT-APP-16 property type and finite/generative success criteria are accurately stated.
4. Confirm existing serialized integer payload compatibility and the separate assembler/MoveCheck properties remain intact.
5. Return to Brian under change control if any schema, API, persisted meaning, or cross-component change is needed.

No G1 review has occurred. No gate was passed by this SE trace. The CR-48 finding remains open.

## Assumptions

- A-01: Brian's approval of CR-48 Option A is the decision basis for the proposed codec normalization; it does not approve the controlled SDD wording.
- A-02: Current static source observations match the working tree inspected on 2026-12-01; the source tree is modified in the shared workspace, and no committed-revision equivalence was established.
- A-03: UT-APP-16 continues to own the `Fact`-round-trip property; supplemental assembled payload properties remain separate.

## Open items (TBD / TBR)

- **TBR-SE-01, System Architect, before `.24.3`:** approve or return the G1 canonicalization contract and report any consumer/semantic distinction found.
- **TBR-SW-01, Software Engineer, before `.24.3`:** choose and document a test implementation whose evidence matches the revised UT-APP-16 wording (directed matrix vs property-based generator); record generator domain/case count if generative.
- **TBR-SW-02, Software Engineer, at `.24.3`/`.24.4`:** include a legacy integer-zero fixture and confirm no payload/version change.
- **TBC-SE-01, Systems Engineer, at `.24.5`:** register the final trace and verification evidence in the controlled project trace source after the approved contract and test IDs are accepted.

## Questions for Brian

No additional choice is requested by this proposal: CR-48 Option A is recorded as the choice to canonicalize `None` to `Some(0)`. If the SA consumer review finds that any App behavior needs to distinguish “not measured” from measured zero, the change is outside the current assumption and will be returned to you under change control.

## Next step

System Architect performs the required G1 contract review after this SE trace is accepted. Only after SA approval may SWE make the controlled SDD/UT-APP-16 edit. Independent verification and the later acceptance decision remain required before closing `chess-a0r.3.12.23`.
