# FIND-APP-A-001: App/store journal append contract assessment

**Assessment revision:** 2026-11-30 23:42 UTC; System Architect, read-only
**Baseline:** B8
**Related change and gate:** CR chess-a0r.3.67; GATE-112 (chess-7cq), approved 2026-11-29
**Status:** The earlier assessment in this file is superseded by the live-source recheck below. The reported input/return signature mismatch is no longer present in the current working tree. Existing App A evidence reports targeted Store journal tests passed; this assessor did not rerun them.

## ENG-002 scope and gate

This is a narrow audit of the `JournalWriter::append` boundary between `chess-app` and `chess-store`. The code was inspected but no tests were run. The working tree is shared and contains active App A changes; this assessment does not infer that those changes are accepted or complete.

Qualitative architecture risk score: blast radius 1, reversibility 1, novelty 1, regulatory/safety 0, cost 0 (estimate), data sensitivity 0, coupling 1; total 4, R1. This is an assessment score, not a project GATE approval. Project SWE gate classification and any required human disposition remain with the PM and designated approver.

## Current contract comparison

| Concern | Approved design | Current working-tree implementation | Assessment |
|---|---|---|---|
| Input | Store SDD §3.7.3 declares `append(rec: JournalRecord)` (`docs/design/SDD-chess-store.md:531`); App IFR-APP-03 also names `append(JournalRecord)` (`docs/design/SDD-chess-app.md:435`). | `pub async fn append(&self, record: JournalRecord) -> Result<Seq, JournalError>` (`crates/chess-store/src/journal/writer.rs:255`). | The previously reported parameter mismatch is absent in the current tree. The older assessment described `append(wall_ms, payload)`; that description is stale. |
| Return type | Store SDD declares `Result<Seq, JournalError>` (`docs/design/SDD-chess-store.md:531`). App IFR-APP-03 abbreviates the success result as `Seq` while describing error behavior in prose (`docs/design/SDD-chess-app.md:435`). | The implementation returns `Result<Seq, JournalError>` (`writer.rs:255`). `Seq` is an alias for `u64` (`crates/chess-store/src/journal/format.rs:37-39`). | Matches Store SDD exactly. The App SDD shorthand is less precise, but its prose acknowledges failure behavior. |
| Sequence ownership | SDD requires the append result to be `Seq`; D-82 rules require sequence advancement only after sync and reuse after successful cleanup (`SDD-chess-store.md:554`). The SDD does not explicitly say whether the incoming record's `seq` is authoritative. | The implementation selects `state.next_seq`, overwrites `record.seq`, encodes the record, and advances `next_seq` only after `write_and_sync` succeeds (`writer.rs:294-323`). App codec constructs records with `seq: 0` (`crates/chess-app/src/journal_codec.rs:123-127`). | Behavior appears consistent with provider-owned sequence allocation and the app's placeholder record. The contract should explicitly state that the writer ignores/replaces input `record.seq`; this semantic is currently present in code comments, not stated in the cited SDD interface. |
| Durable-before-ack and failure | Store §3.7.3 requires success only after `F_FULLFSYNC`, cleanup after write/sync failure, and poisoning if cleanup or outcome reporting fails (`SDD-chess-store.md:508-531, 554`). App IFR-APP-03 records durable return and the error behavior (`SDD-chess-app.md:435`). | `append` delegates to a blocking task (`writer.rs:255-271`); `write_and_sync` performs `fault::sync_file` before returning success (`writer.rs:326-340`); state advances only after that returns (`writer.rs:309-323`). | The inspected control flow aligns with the intended ordering. OS-specific durability and runtime behavior were not verified in this audit. |

## Architect assessment and options

The original finding identified a real divergence in an earlier code state. In the current working tree, the implementation signature has changed to the SDD's record-taking signature and `Seq` return type. This appears to be an in-flight code correction, not an SDD amendment. I observed this in the diff and source, but did not verify the change through a successful build/test run.

| Option | Disposition | Trade-off |
|---|---|---|
| A. Keep the current record-taking implementation and clarify sequence semantics in the SDD/evidence | Recommended, subject to implementation verification | Aligns the live method signature with the approved Store contract and retains provider-owned numbering; requires stating that `record.seq` is overwritten and testing that behavior. |
| B. Revert to the field-based API and amend both SDDs through change control | Not recommended on current evidence | Restores the earlier implementation shape but diverges from the approved Store SDD and requires a controlled cross-crate contract amendment and human gate disposition. |
| C. Keep a field-based provider and add only an app adapter | Not applicable to the current tree | Would retain the Store SDD mismatch; an adapter does not establish provider conformance. |

**Recommendation:** retain Option A. The repository contains a direct regression for input sequence replacement: `crates/chess-store/tests/journal.rs:211-222` passes `seq: 99`, expects append to return 1, and checks the stored sequence is 1. App A evidence reports `cargo test -p chess-store --test journal --no-fail-fast` passed 28 tests, plus journal crash/fault tests passed 18 (`docs/engineering/step-chess-app-A-evidence.md:33`). Those are engineer-reported results, not rerun by this assessor. The SDD owner should clarify provider ownership of `seq` through the established document-change process. Confidence: High that signature, sequence ownership, and sync-before-ack are implemented in the inspected tree; Medium on fresh runtime verification because this assessor did not rerun tests.

## Review Board findings

- **FND-A001-1 | Minor | Contract clarity:** The code deliberately overwrites input `record.seq` (`writer.rs:301-303`), and the direct regression test proves it (`tests/journal.rs:211-222`). Store SDD §3.7.3 gives the argument and return types but does not explicitly state this input-field rule. Clarify the contract in the normal documentation update; this semantic clarification does not restore the former signature mismatch.
- **FND-A001-2 | Verification limit, not a new code finding:** App A evidence records targeted Store journal and failure tests as passing (`step-chess-app-A-evidence.md:33`). This architect audit did not rerun them. Treat the recorded commands as engineer evidence pending independent verification through the active App A acceptance/review process.

## Limits and not analyzed

No code, SDD, architecture, or requirements were changed. No tests were run. This audit did not inspect end-to-end app write/recovery behavior, verify platform-specific full-sync guarantees, or disposition the reported Major severity. No gate is approved here. The prior Option A/B/C analysis of the old field-based implementation is superseded where it conflicts with the current source state.

## Status

Mode: Review / interface assessment | Gate: R1 (qualitative score 4) | Confidence: High on signature comparison; Medium on completion pending tests
Delivered: updated `.pm/FIND-APP-A-001-append-contract-assessment.md`
Needs human: no contract-change decision is indicated if Option A is verified; any gate approval or finding disposition remains with the designated human.
