# CR-47 App `analysis_used` classification

**Bead:** `chess-19w.1`  
**Baseline:** B12  
**Status:** Engineer proposal; no SDD or source changes authorized by this artifact  
**Scope:** classify the live and replay `GameEnd` handoff and identify the governing contract and gate tier.

## [Engineer] Findings

### Observed contract and call paths

| Path | Current flow | Evidence |
|---|---|---|
| Grant-time latch | In Training mode, `EngineGateway` handles `LiveAnalysis` and `WhatIf`; it calls its `AnalysisUsedSink` at grant time. `Store::mark_analysis_used` checks the existing row and sets the flag to true. A Store error is logged as a warning and analysis proceeds. | `[OBS crates/chess-app/src/gateway.rs:337-355]`; `[OBS crates/chess-app/src/gateway.rs:208-222]`; `[OBS crates/chess-store/src/repo/game.rs:188-208]` |
| Live terminal persistence | When `persist_step` sees `Fact::Ended`, it constructs `FinalizeInputs { analysis_used: false }`. The same inputs are passed to `assemble_game_end` and then to `Store::finalize_game`. | `[OBS crates/chess-app/src/session.rs:555-579, 617-633]` |
| Terminal replay without a `GameEnd` | `finalize_terminal_replay` also creates `FinalizeInputs { analysis_used: false }`, assembles and appends a `GameEnd`, and passes the same false value to `finalize_game`. | `[OBS crates/chess-app/src/session.rs:656-705]` |
| Journal replay of an existing `GameEnd` | Store replay maps `GameEndPayload.analysis_used` into `FinalizeRequest.analysis_used`. | `[OBS crates/chess-store/src/repo/apply.rs:420-438]` |
| Store finalization | `finalize_game` writes `max(analysis_used, request)`; therefore a true Store row remains true when passed false, but the false journal payload cannot reconstruct that fact if the row must be rebuilt from the journal. | `[OBS crates/chess-store/src/repo/finalize.rs:107-108, 188-205]` |

The existing journal payload already contains the boolean, and the codec copies `FinalizeInputs.analysis_used` into `GameEndPayload.analysis_used`; this proposal does not currently identify a schema or journal-version change. `[OBS crates/chess-app/src/journal_codec.rs:39-48, 163-196]`

### Requirement and design authority

- **System requirement:** DAT-3 is AGREED and requires storing, per game, “whether analysis was used.” It does not define how that value is sourced at terminal time or specify the live/replay verification cases. `[OBS docs/requirements.md:647-649]`
- **Approved architecture decision:** D-138 was decided by Brian on 2026-11-23 (recorded in `chess-a0r.3.52`). It defines `analysis_used` as a latch: finalization stores the maximum of the stored flag and the request, because the Store flag is the only durable record of a Training grant until `GameEnd`. D-138 is explicitly classified G3 for the meaning of a stored value. `[OBS docs/architecture.md:2196; bead chess-a0r.3.52]`
- **App SDD:** §7.6 lists `analysis_used` in the existing `GameEnd` payload; §11.1 says the `GameEnd` assembler supplies it and live finalization and finalization from journal inputs should yield the same Store row. However, it does not specify an approved source for the value. `[OBS docs/design/SDD-chess-app.md:1091, 1212]`
- **Unratified App note:** §11.5's dated D-138 note says the gateway puts the accumulated latch in `GameEnd`; the section is expressly marked “not reviewed, not approved” and says no normative row is rewritten. The independent App review therefore treated the behavior as a design-contract question, not a confirmed breach. `[OBS docs/design/SDD-chess-app.md:1579, 1588-1599; docs/engineering/review-chess-app-A-partial-2026-12-01.md:34-40]`

**Authority conclusion:** DAT-3 states the required per-game fact, and Brian's approved D-138 establishes the Store latch semantics. Those are strong governing sources for preserving the fact through reconstruction. The specific App requirement/source-selection and verification trace still need the Systems Engineer's reconciliation in `.19w.2`; I do not treat the unreviewed §11.5 note alone as approved normative text. This classification does not decide that open authority question for Brian.

### Proposed design delta for classification only

The CR-47 implementation task should preserve one accumulated value across the existing flow: determine it from the durable Store-backed latch (and any already-defined in-memory source, if one exists), place that value in `FinalizeInputs`, use the same inputs for the `GameEnd` journal record and `FinalizeRequest`, and preserve Store's existing OR behavior. Apply the same contract to live terminal finalization and terminal replay that synthesizes a missing `GameEnd`. Existing journal replay already consumes the payload field. This is a proposal to guide SE/SA reconciliation; it is not an approved source-selection design.

The Store's current latch write can fail while the gateway logs and continues. Therefore an implementation must not silently claim the journal can preserve a grant that was never durably recorded; the required behavior for that failure path must be checked against the approved contract and surfaced to SE/SA. `[OBS crates/chess-app/src/gateway.rs:345-354]`

### Gate classification

| Question | Assessment |
|---|---|
| Q1–Q7: components, external semantics, ownership, concurrency, or architecture | The proposed code path appears implementable within existing App and Store interfaces and the existing `GameEnd` field. No new component, API, payload field, or dependency edge is presently proposed. The App SDD's source-selection contract is unresolved, so this is conditional rather than a final G1 finding. |
| Q8: irreversible/persisted meaning | **Yes, conservatively.** The value is persisted in journal `GameEnd`; D-138 explicitly classifies this stored-value meaning as G3, and architecture says `analysis_used` stored-format rules become one-way at first release. `[OBS docs/architecture.md:2196, 3246]` |
| Q9: one existing component with architecture intact | Potentially G1 only if SE/SA confirm the change merely implements already-approved DAT-3/D-138 semantics without changing the persisted meaning. That lower tier does not control while Q8 remains applicable. |

**Recommended classification: G3, human approval, before implementation of the persisted-value contract.** This follows the existing D-138 tier and the persistence/recovery impact, even though the field and journal schema already exist. Brian's approval of CR-47 Option A approved the change request and B12 work graph; the CR package expressly does not approve implementation or SDD edits. It does not satisfy a G3 gate. The gate package should include options, consumer/recovery impact, rollback/recovery strategy, a named independent reviewer, and verification evidence for live, replay, and rebuild cases. No release or currently deployed-journal state was inspected; if legacy records or format compatibility make the choice materially different, stop and return to Brian.

No G1/G2/G3 gate is passed by this classification. No human G3 gate was created here; PM should establish the gate from the accepted SE/SA classification outputs before opening `.19w.3`.

### Verification and failure questions for downstream tasks

1. Verify live Training analysis → terminal `GameEnd` records the accumulated true value and Store row remains true.
2. Verify terminal replay that synthesizes `GameEnd` uses the same contract.
3. Verify applying a journal containing a true `GameEnd` rebuilds the Store row as true; verify false remains false when no analysis was used.
4. Exercise grant-time Store failure and terminalization ordering; determine the user-visible/recorded outcome without losing an acknowledged grant. Current gateway behavior logs the Store error and continues, so tests must distinguish this from a successfully latched grant.
5. Confirm the chosen value source does not allow a concurrent grant/finalization race to journal false after a grant was acknowledged.

These are verification proposals, not test results. No tests were run in this classification task.

## Not analyzed, assumptions, and open questions

- No source files, SDDs, requirements, architecture, or tests were edited; no test/build command was run.
- The full task is not a Reviewer pass; no independent review, runtime reproduction, or test evidence was performed.
- `[UNV]` Whether the App note in §11.5 was accepted elsewhere as an explicit App contract; the available review calls it unreviewed/unapproved.
- `[UNV]` Whether `GameSession` can safely read the Store latch at terminalization under its actor/locking/ordering rules; no full concurrency analysis was performed.
- `[UNV]` Whether any existing journal records or external consumers require migration/compatibility handling; no data inventory or release-state check was performed.
- `[UNV]` Whether the current gateway warning path can race with finalization in a way that affects an acknowledged grant; only the local code path was inspected.

**Handoff:** Systems Engineer `.19w.2` should resolve the DAT-3/D-138-to-App SDD trace and verification wording. System Architect/PM should reconcile this G3 classification with CR-47's conditional gate language and establish a human gate before implementation. Keep FIND-APP-A-REV-001 open until independent review and evidence are accepted.
