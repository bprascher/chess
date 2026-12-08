# DAT-7 / V54-05 requirements and verification options

| Field | Value |
|---|---|
| Artifact | B35 change-request input; proposal only |
| Version / date | 0.1 / 2026-12-08 |
| Owner | Systems Engineer |
| Tracker | `chess-w7n.2` under draft CR `chess-w7n` |
| Status | Not baselined; no requirement, RVTM, SDD, source, or test edits authorized |
| Inputs | `docs/requirements.md` DAT-7; `docs/engineering/CR-54-DAT-verification-trace.md`; `docs/test-strategy.md`; `.pm/CR-56-current-baseline-impact.md`; `.pm/CR-56-DAT7-design.md` v0.3 |

## Result

DAT-7 and its CR-54 U1 ruling remain the binding target. V54-05 is recorded **Not Run** in the CR-54 trace because the ruling is not implemented. This proposal does not change the requirement or accept a failure-path waiver. Current Store startup applies/reconciles journals before App semantic replay, and existing Store projection does not establish the provenance of Store-ahead moves. Consequently, the V54-05 “store already holding all records” case has no verified implementation oracle yet. Resolve that in the B35 design review before coding; a fail-closed response to missing evidence does not, by itself, demonstrate DAT-7 compliance.

## Authoritative source text

**DAT-7, `docs/requirements.md` §DAT-7 (lines 584–588):**

> Each user action that changes the data store (register, rename, archive, change settings, generate computer Players, reset, import, restore) shall either complete in full or leave the store as it was, and when it fails, the front-end shall show a message that names the failure and the user's next step (NFR-9). When the move journal of an unfinished game cannot be read in full at resume, the Game shall resume the game from the longest intact run of moves that the journal or the store holds, and tell the user how many moves were recovered. If neither holds a readable game, the Game shall offer to void it: the game then has no result, termination reason "voided: unreadable", and no effect on any Elo or statistic.

**CR-54 U1 ruling A, `docs/requirements.md` §DAT-7 (lines 590–591):**

> A journal also "cannot be read in full" when its records are structurally intact but game replay rejects one of them. An intact run, held by the journal or by the store, ends before the first rejected record and includes nothing after it. In this case the Game shall keep the original journal byte for byte.

**V54-05, `docs/engineering/CR-54-DAT-verification-trace.md` §Verification cases:**

> A journal with a valid prefix, one rejected record and a later valid record, once with the store behind and once with the store already holding all records: the game resumes with exactly the prefix moves and their last recorded clocks; the user is told how many moves were recovered; the original bytes are unchanged and retrievable; no rejected or later record is in the resumed game or in the stored moves of that game; a second resume gives the same result. Rejection before any readable game, in both journal and store: the void offer appears (existing DAT-7 case).

The cited trace records V54-05 as **Not Run**. `docs/test-strategy.md` identifies crash-recovery and stored-format checks as integration-level work and keeps requirement-specific cases under `requirements.md`. The trace labels V54-05 `I:`; its method-code expansion should be confirmed in the approved B35 verification plan rather than silently reinterpreted here.

## Requirement-to-evidence mapping

| Source outcome | Current gap / boundary | Proposed verification evidence for B35 | Acceptance constraint |
|---|---|---|---|
| DAT-7 all-or-nothing writes for register, rename, archive, settings, computer-player generation, reset, import, restore | Broader DAT-7 scope; not established by the CR-56 recovery audit and not all actions are part of this recovery change | Keep existing per-action verification and NFR-9 message evidence linked in the RVTM. Add recovery-specific cases only where the selected design changes a listed action. | Do not claim this B35 recovery work verifies all DAT-7 actions. Any changed behavior remains separately traced and tested. |
| Resume from longest intact journal-or-Store run when the journal cannot be read fully | Current Store startup applies records before App semantic replay; current `GAME`/`MOVE` projection does not always prove the provenance or full event history of Store-ahead rows. | Integration test with a valid prefix, one semantically rejected record, and a later valid record, first with Store behind and then with Store already holding all records. Record source bytes, admitted candidate/evidence, replayed moves and clocks, resulting Store projection, and user-visible recovered count. | Both configurations must satisfy the existing V54-05 result. Do not delete Store-ahead rows or count them as valid solely because they exist. The B35 design must define the evidence/oracle before this case is executable. |
| Stop before first rejected record; include no later record | Old CR-56 v0.3 proposes “journal prefix wins” and deletion beyond the prefix; this may contradict the required Store-longer case. | Assert the resumed game and persisted moves contain exactly the approved longest intact run; assert rejected and later facts are absent. Inspect DB rows and public resumed state separately. | Exact expected run is derived from the approved candidate-admission rule, not guessed from the journal alone. |
| Preserve original journal byte for byte and make it retrievable | The older design records preservation, but current startup mutation order must be reconciled; report did not run a test. | Capture exact bytes and cryptographic digest before recovery; after recovery and after retry, compare byte-for-byte and verify the preserved original remains at the approved retrievable path. | Digest is an identity aid; byte comparison is the acceptance oracle. No test result is claimed by this proposal. |
| Tell user how many moves were recovered | Current delivery path/presentation and persistence are not shown by V54-05 trace as executed; the earlier CR-56 design approved a saved notice until dismissed. | App integration test asserts correct count for zero and nonzero recovered moves; exercise dismissal and restart according to the approved notice design; check CLI/desktop/server consumers where they expose resume. | Count must equal accepted prefix/run length required by the selected design. Do not infer UI completion from Store tests. |
| Idempotent repeat resume | Not built/verified for the semantic-rejection cases. | Resume twice using the same fixture. Compare game state, clocks, stored rows, notice count/state, and source bytes after both executions. | Second resume yields the same required game result and does not duplicate or discard facts. |
| No readable game in journal or Store: offer to void; accepted void has no result, exact termination reason, no Elo/statistic effect, and frees slot | Existing V54-05 trace says Not Run. The old App design itself notes visible void-offer presentation is not verified. | Integration test with rejection before any readable run in both sources. Verify offer, accept path, stored terminal reason `voided: unreadable`, zero rating/statistic delta, slot release, and cancel path leaves game/store unchanged; exercise front-end presentation separately. | The void path is allowed only when neither source holds a readable game. It cannot be used to bypass an unresolved possible Store-ahead run. |
| Faulted Store recovery / failure messages | Recovery boundary fault-injection cases and NFR-9 message mapping remain to be defined after design selection. | Inject failure at each approved read/plan/archive/apply/commit boundary; verify original journal bytes and prior projection are retained, no partial successful resume is exposed, and the front end names failure and next step. | Exact points and retry behavior are TBR until the SA design identifies transaction boundaries. A failed operation must not be reported as successful recovery. |

## Integration prerequisites

1. Resolve the candidate oracle and operation ordering across `chess-store` startup/reconciliation, App/domain semantic replay, restore, and all openers that can apply or finalize journal records. The current audit identifies these as coupled interfaces, not a Store-only change.
2. Specify the evidence binding and conflict behavior for journal-behind / equal / Store-ahead cases. If the source evidence cannot establish which run is longest, stop and surface the unresolved state; do not call it a successful DAT-7 recovery or void while a readable Store run may exist.
3. Make normal-profile `chess-app` build readiness an implementation entry criterion. Current tracker issues `.3.12.11` (compile under denied dead-code warnings) and `.3.12.14` (related recovery readiness) are open/blocked; no combined build evidence is claimed here.
4. Integrate Store, App/domain, restore, and front-end behavior before V54-05 acceptance. Store component tests alone cannot prove the visible count, void offer, rating/statistic invariants, or idempotent App resume.
5. Freeze test procedures and expected data before execution. Record code/SDD baseline, fixtures, fault points, test logs, byte manifests, DB projections, anomalies, and independent review. Keep V54-05 Not Run until evidence passes all criteria.

## Decisions reserved to Brian

- Any proposal to discard acknowledged Store-ahead moves, accept a shorter journal-only run when the Store may hold a longer one, void despite possible readable Store evidence, weaken DAT-7/V54-05, or change rating/statistic outcomes.
- The exact cross-component design/API and persisted recovery outcome after SA/SE alternatives and independent review are presented at G2.

Routine verification case decomposition, fixture structure, and test execution details may be settled by SE/SA/SWE within the accepted DAT-7 result and approved design.

## Assumptions and open items

- **A-01:** DAT-7 and CR-54 U1 ruling A remain binding; validate against current baselines before B35 approval.
- **TBR-01:** Candidate-admission/provenance oracle for Store-ahead records; owner SA with SE input; close before design review/G2.
- **TBR-02:** Exact recovery failure/retry result when evidence is absent or conflicting; owner SA; any behavior that weakens the existing success result requires Brian's decision.
- **TBC-03:** Project verification marker `I:` expansion in the CR-54 trace; owner SE; define in B35 verification package without silently changing requirement text.
- **TBR-04:** Enumerated runtime openers, restore paths, and front-end count/void presentation impacted by the selected design; owner SA/SWE; close before implementation acceptance.
- **Not verified:** no code/build/tests run for this artifact; no V54-05 result is claimed; all current implementation evidence is from the read-only SA audit and cited source files.

## Trace and change boundary

Upstream: DAT-7, NFR-2, RULE-5, NFR-9, CR-54 U1 ruling A, and the approved CR-56 outcome. Downstream: the proposed B35 design, Store/App integration tasks, V54-05, CR-54 verification trace, and G-4. This artifact is a proposal input only. It does not alter the requirements baseline, verification criteria, SDD, source, or existing pass/fail status.

## Change log

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-12-08 | Initial SE mapping of DAT-7/V54-05 to current recovery gaps and proposed evidence; no baseline edits. |
