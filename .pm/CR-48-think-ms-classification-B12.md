# CR-48 `think_ms` canonicalization — SWE classification

**Bead:** `chess-i82.1`  
**Baseline:** B12  
**Stance:** Engineer / classification only  
**Status:** Proposal; no SDD, source, test, or RVTM edits authorized by this artifact  
**Change scope:** define the existing `JournalCodec` round-trip contract for `Fact::Move.think_ms` and revise UT-APP-16 under CR-48.

## Result

The canonical form for a decoded Move is `think_ms: Some(value)`. In particular, `None` encodes as integer `0` and decodes as `Some(0)`. Define `C(Fact::Move { think_ms: None, ... }) = Fact::Move { think_ms: Some(0), ... }`; all other `Fact` variants and all other Move fields are unchanged by the proposed canonicalization. The property becomes:

`record_to_fact(fact_to_record(f, ctx(f))) == C(f)`

for each convertible/assembled Fact, with the existing context and assembler preconditions retained. This is a change to the normative App codec/verification contract; it does not change the current codec behavior.

**Proposed gate classification: G1, System Architect approval before controlled App SDD/test-contract edits.** The delta is confined to one existing App component and does not change the journal payload, function signatures, dependency structure, data ownership, or deployment/concurrency architecture. The established `Payload::Move.think_ms` field is already a `u64`; code inspection shows `None` is already written as zero and every decoded integer is already wrapped in `Some`. [OBS `crates/chess-store/src/journal/format.rs:288-295`; `crates/chess-app/src/journal_codec.rs:52-77,275-280`]

This classification assumes CR-48 remains within its approved scope: no journal representation/schema/version change and no semantic change to another Fact field. Any such change requires stopping and returning for reclassification and revised change control. The CR-48 approval authorizes its plan and B12 task graph; it does not approve controlled SDD edits, satisfy the proposed G1 SA review, or close the finding.

## Observed evidence

- `Fact::Move.think_ms` is `Option<u64>`. The domain comment says a missing value counts as zero in `TimeTotals::seed_from_facts`. [OBS `crates/chess-domain/src/game.rs:34-41`; `crates/chess-domain/src/totals.rs:65-86`]
- Encoding calls `think_ms.unwrap_or(0)`; decoding constructs `Some(p.think_ms)`. [OBS `crates/chess-app/src/journal_codec.rs:57-77,275-280`]
- The persisted Move payload declares `think_ms: u64`, not `Option<u64>`. [OBS `crates/chess-store/src/journal/format.rs:288-295`]
- The current UT-APP-16 test loop asserts strict Fact equality for every generated variant, while a separate counterexample test demonstrates the `None` → `Some(0)` result. [OBS `crates/chess-app/src/journal_codec.rs:628-636,692-724`]
- The App SDD currently states strict equality for every Fact under UT-APP-16. It already defines context/assembler preconditions for Start, Move, and terminal facts. [OBS `docs/design/SDD-chess-app.md:1221-1223`]

These are working-tree observations. I did not establish whether each inspected source file matches a committed revision or the approved B11 source baseline.

## Other Fact fields assessed

| Fact / field group | Codec path and proposed treatment |
|---|---|
| `Start` | Uses `assemble_start`; setup and start time decode to `Fact::Start`. `rated` and `self_play` are assembler-only journal data, not fields of `Fact`. Retain the existing assembler/context precondition. [OBS `journal_codec.rs:54-56,242-274`; UT-APP-16 generator at :509-515,608-624] |
| `Move` fields other than `think_ms` | `ply`, UCI move, clock pair, and played time map through the existing codec. `san` and `fen_after` are supplemental `MoveCheck` data and are asserted through `record_to_replay_item`; retain the existing context precondition. `clocks_after=None` maps to `(None,None)` and back; a partially-null pair is rejected. [OBS `journal_codec.rs:57-77,275-280,336-343` and UT-APP-16 loop :631-650] |
| `Takeback` | `to_ply` maps directly. [OBS `journal_codec.rs:79,282`] |
| `Clock` | Clock values and optional running side map directly; absent clock is represented by a null pair, and a partial pair returns `CodecError`. [OBS `journal_codec.rs:80-87,283-286,336-343`] |
| `DrawOffer`, `DrawDeclined`, `DrawDropped` | Side and drop-cause enum mappings are explicit and symmetric. [OBS `journal_codec.rs:88-96,287-295`] |
| `Suspend`, `Pause`, `PlayResume`, `SuspendResume` | Cause/kind mappings are explicit; the three payload-free facts retain their existing empty payload form. [OBS `journal_codec.rs:97-106,296-305`] |
| `Ended`, `Aborted`, `Voided` | Use assemblers. End outcome decodes to the Fact; abort is unit; void reason/reset player decode to the Fact. Hash, timestamps, finalization values are supplemental and are checked by existing separate SDD properties. Retain assembler inputs/preconditions. [OBS `journal_codec.rs:107-118,306-314` and SDD :1221] |

This is a code-path assessment, not proof that every input vector passes. UT-APP-16 must continue covering all Fact variants and their relevant optional-field partitions after its oracle is updated. Other observed mappings are not proposed to change.

## Compatibility and impact

- **Payload compatibility:** confirmed by static inspection for the proposed delta. The serialized field remains the existing integer `think_ms`; `None` and `Some(0)` already serialize to the same numeric zero. Decoding an existing zero already produces `Some(0)`. No payload schema, journal version, migration, or persisted representation change is proposed. [OBS `journal_codec.rs:72,278`; `MovePayload` at `format.rs:288-295`]
- **Runtime behavior:** no production behavior change is proposed; current code already applies this normalization. The normative codec/verification contract changes from strict equality to equality against `C(f)`.
- **Data semantics:** this intentionally does not preserve the in-memory distinction between “no measurement” and measured zero when a Fact is encoded then decoded. Domain `TimeTotals` treats missing as zero, but that alone does not establish equivalence for every consumer. SE must confirm the source/requirement trace, and the SA review must ensure no other App contract relies on preserving the distinction.
- **Consumers:** the review must search App call sites and test assertions for logic that distinguishes `None` from `Some(0)`, beyond totals. No complete consumer/release data inventory was performed here.
- **Stop condition:** if review finds a requirement that needs to preserve `None`, a journal schema/format change, a codec API change, or changes to other Fact fields, stop and return to Brian under revised change control; those are outside CR-48.

## Gate assessment

| SWE question | Assessment |
|---|---|
| Q1 — multiple components? | No, for the approved contract/test delta: one existing App codec component; Systems Engineering reviews traceability. If implementation must change Domain or Store behavior, reclassify. |
| Q2 — external interface or wire-format change? | No payload/signature change proposed. The App codec's stated round-trip semantics change; treat this as a G1 component-contract change and require SA review. |
| Q3 — new component? | No. |
| Q4 — dependency edge? | No. |
| Q5 — shared schema/data ownership/persistence technology? | No persisted schema or ownership change; numeric field and decode behavior remain as observed. |
| Q6 — concurrency/deployment/protocol? | No. |
| Q7 — architecture/ADR contradiction? | No architecture decision change identified. The existing App SDD strict UT-APP-16 property conflicts with the proposed canonical property; CR-48 is the authorized path to propose that SDD correction. SA must approve before the controlled edit. |
| Q8 — irreversible/persisted semantic change? | No new persisted meaning or migration is proposed: existing zero records already decode as `Some(0)`. The in-memory distinction is intentionally normalized, so assess consumers before accepting this as the complete design. |
| Q9 — one existing component, architecture intact? | Yes, subject to the scope/consumer checks above. |
| Q10 — docs/tests only? | The planned work is primarily SDD/test-contract correction; classification remains G1 because the contract's observable codec semantics are being clarified, not merely formatting. |

**Decision:** G1; SA approval is required before changing the controlled App SDD/UT-APP-16 contract. No human G2/G3 gate is indicated by this bounded delta. If the SE trace or SA review finds persisted-format, cross-component, or data-meaning changes, stop and return for reclassification. The planned classification task is not that approval.

## Verification proposal for downstream work

After SE trace review and SA approval, update the UT-APP-16 oracle to compare against `C(f)` and verify:

1. For `Move.think_ms`, `None` → encoded `0` → decoded `Some(0)`; `Some(0)` remains `Some(0)`; representative positive values remain unchanged.
2. The property continues across every other Fact variant and the existing Start/Move timestamp, MoveCheck, and terminal assembler preconditions.
3. Clock optionality remains distinct and valid: `None` maps to a null pair, `Some(ClockValues)` round-trips, partial null pairs remain rejected.
4. All other fields of `Move` and all supplemental terminal inputs are still checked by their existing properties.
5. A legacy payload fixture with `think_ms: 0` decodes as `Some(0)`; no format/version change is introduced.
6. Search/test evidence covers consumers that distinguish `None` from `Some(0)`; SE traces the chosen property to the approved requirement and measurable criteria.

These are proposed checks; no tests were run for this classification task.

## Findings, assumptions, and limits

- **F-CR48-01 (Major, authority/contract):** the approved SDD's strict-equality statement is inconsistent with the observed canonicalization counterexample. CR-48 authorizes proposing the corrected contract, but the exact wording requires SE trace review and SA approval before controlled edits.
- **F-CR48-02 (Major, domain meaning):** `None` and measured zero become indistinguishable after journal round-trip. Existing totals treat both as zero, but no complete consumer analysis was done. Acceptance depends on confirming the intended meaning and lack of other distinction-sensitive consumers.
- **ASM-01:** “canonical form” is scoped to the existing App codec round trip, not a change to the domain `Fact` type or all constructors. Validate by reviewing all consumers and the SE trace.
- **UNV:** full repository consumer search for `None` versus `Some(0)` semantics; actual persisted journal corpus/release-state inventory; whether current uncommitted source matches B11; runtime behavior, tests, and SDD/review history beyond inspected files.

**Not run:** tests, builds, linters, or mutation tests.  
**Not changed:** source, tests, SDD, requirements, RVTM, payload format, gate state, or finding status.  
**Next:** Systems Engineer completes `.24.2` trace; System Architect reviews the G1 contract proposal before `.24.3` edits. Keep finding `chess-a0r.3.12.23` open until verification and the authorized human finding disposition.
