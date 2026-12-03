# APP-A Residual Verification Map

- **Artifact ID:** APP-A-RVM-2026-12-01
- **Version:** 1.0
- **Date:** 2026-12-01
- **Owner:** Systems Engineer (monitor/traceability)
- **Stance:** Reviewer / monitor; read-only trace of B10 scope
- **Baseline:** B10, `docs/design/SDD-chess-app.md` v1.0 (G2 baseline recorded at `chess-a0r.1.53`, 2026-11-05)
- **Change log:** 1.0 — initial current-source reconciliation; no source requirements, SDD, code, tests, or existing evidence report edited.

## Purpose and method

Trace the seven acceptance bullets on `chess-a0r.3.12` against the B10 SDD, `docs/test-strategy.md`, current `crates/chess-app` source/tests, and `docs/engineering/step-chess-app-A-evidence.md`. The named SDD design entities are `DD-APP-01`, `08`–`11`, and `18` (§4.2); Core lifecycle and recovery are described in §4.7.1 and §5.1. The evidence report contains earlier summary statements and later dated test addenda. Source/test existence was checked; test results below are attributed to the report where noted and were not rerun for this trace.

Status meanings: **met** means direct current implementation and verification evidence cover the stated acceptance; **partial** means a verified slice exists but an explicit scope remains; **not met** means required implementation is absent; **unverified** means evidence is insufficient to assert either. Confidence is confidence in this status, not a test-quality score.

## Acceptance trace

| Parent acceptance item | Source design / requirement | Current implementation evidence | Current verification evidence | Status / confidence | Exact residual gap |
|---|---|---|---|---|---|
| Per B10 `SDD-chess-app` | `DD-APP-01`–`20`, especially Core, protocol, services, recovery and lifecycle; SDD §4.2, §4.7.1, §5.1. Related traceability in §9. | Evidence report §§8, 12 and source tree show JournalCodec, partial GameSetupService, SessionRegistry/GameSession, EngineGateway, and restore-only `CoreRecovery`; report §12 explicitly lists missing Core/FrontEndSession wiring, services, full EnginePool lifecycle, background analysis integration and broad recovery/resume. The SDD’s design parts list is at `docs/design/SDD-chess-app.md:174-193`. | Evidence report §8 records focused unit/integration slices; §9 explicitly says no complete Core recovery suite, broader failure injection, end-to-end EnginePool suite, or full slot matrix. | **Not met / high** | Acceptance is the whole referenced SDD scope. Many designed entities and lifecycle integrations are absent; passing component slices cannot satisfy the whole-Part-A criterion. Later dated SDD addenda are explicitly unapproved notes and are not treated as baselined scope amendments. |
| One domain `Fact` maps to one journal record kind | `DD-APP-18`; UT-APP-16, UT-APP-24; SDD §5.7 and test table §8. | `crates/chess-app/src/journal_codec.rs` contains Fact/record assemblers and test `payload_field_names_match_the_sdd_record_kind_table` (around line 597), with a table covering each record payload key set (around lines 597-775). | Evidence report §10 says `[RAN] cargo test -p chess-app --features test-support journal_codec::tests -- --nocapture`: 5 passed, 0 failed, 33 filtered; it records every record kind key set, all nine reason mappings, `FinalizeInputs` field preservation, and half-null clock rejection for Move and Clock. | **Partial / high** | The later report addendum directly contradicts its earlier table (§9, row 62), which says UT-APP-24 field-name guard and partial-clock error test are missing. Current source contains the guard and partial-clock cases; the `[RAN]` addendum is the latest specific execution record. However the full parent criterion also invokes UT-APP-16 and every domain enum alternative; no current evidence located here establishes complete UT-APP-16/property coverage. Preserve as partial until mapped to each SDD test and scope. |
| Crash resume | `DD-APP-09`, `DD-APP-10`, `DD-APP-18`; SEQ-APP-09, CT-APP-24, UT-APP-32, UT-APP-34 (SDD §8 test table). `docs/test-strategy.md:53,55,61` require interruption-resume and persistence behavior. | `crates/chess-app/src/resume.rs::resume_game` and session resume path (`session.rs` around line 198) implement resume/replay slice; GameSession has shutdown suspend path (`session.rs` around line 242). `recovery.rs` has restore reopening test around line 167. | Evidence report §8 records targeted interrupted-Start suspend/resume, terminal replay/finalization cases, recovery restore reopen 1/1 and shutdown suspend/lock-release 1/1. It explicitly says no broad crash/failure injection or complete Core recovery tests (§9). | **Partial / high** | Full Core startup scan and recovery-to-Ready, unreadable-game protocol, complete clock/session restoration, injected append/finalize/close failures and full UT-APP-32/34 scope are not established. Report’s old acceptance row must be updated to reflect the later recovery/shutdown tests, while retaining these gaps. |
| Strict-mode spy proves no engine query for a human | `DD-APP-11`; UT-APP-05/38, CT-APP-01/34; strategy `docs/test-strategy.md:49-50`. | Gateway policy checks before engine operation; `gateway.rs` tests include `strict_live_analysis_is_denied_before_engine_search` (around line 869), asserting denial/audit and zero engine calls. Gateway uses context provider and analysis-used sink; session/Core ownership integration remains absent. | Evidence report §8 lists focused gateway policy/audit/context/lane/cancellation cases and strict zero-search spy. REV-004 reviewer report records focused 18 tests passed; that review is scoped to gateway factory acquisition only, not complete App A. | **Partial / high** | Evidence proves a gateway test-double slice, not complete production Core/FrontEndSession profile provenance or all action/mode/state combinations. Full `UT-APP-05`, `UT-APP-38`, `CT-APP-34` and worker/preemption integration are not shown complete. |
| Unfinished-game slot rules | `DD-APP-08`, `DD-APP-09`; UT-APP-04, CT-APP-01/08; strategy `docs/test-strategy.md:56`. | `setup.rs::GameSetupService::start` validates player rows, reserves through Store, maps `StoreError::SlotTaken` to the app setup error (around lines 57-116); conflict test is present. | Evidence report §8 records Store integration test proving SlotTaken mapping and no journal on conflict. | **Partial / high** | No evidence for full per-mode/per-matchup slot-holder table, cross-process persistence, all reset/release/resume interactions, or registry spawn/ack behavior. UT-APP-04 and CT matrix are not shown complete. |
| `Core::open` / `open_default` | `DD-APP-01`; IFP-APP-01, SEQ-APP-07; SDD §4.7.1 and §5.1. | No `Core` type/impl or `open`/`open_default` found in current `crates/chess-app/src`. `CoreRecovery` is a separate limited recovery component (`recovery.rs`); evidence report §9 says restore-only and no owning Core state transition. | Focused restore test establishes Store reopen before recovery may transition; it explicitly confirms state remains NeedsRecovery until Core exists (evidence report §10). This does not verify Core API/startup. | **Not met / high** | Core facade, production `open_default`, injected `open`, startup wiring, state transition, recovery command dispatch and orderly Core shutdown are absent. `.3.12.6` is blocked pending listed gates/dependencies below. |
| Coverage per test strategy | SDD §8/§9 and `docs/test-strategy.md:84-90`; ASM-APP-18 target for pure modules; strategy also requires all unit/integration tests green and mutation checks in specified areas. | Evidence report §9 reports JournalCodec line coverage 92.13%; no application-wide result is provided. | Report says no branch/MC/DC result (`cargo llvm-cov` reported zero branches), broader app coverage and mutation checks not run. The test-strategy threshold is ≥90% line coverage for listed module targets; it does not waive functional coverage of the remaining SDD suite. | **Partial / high** | Only one module’s line figure is reported. No full relevant module inventory/coverage, strategy matrix closure, mutation result, or evidence that all planned App A unit/integration cases pass. |

### Evidence reconciliation

1. The acceptance table in `step-chess-app-A-evidence.md:62` is stale for UT-APP-24 and partial-clock rejection. The same artifact’s later addendum at lines 84-86 records the recovery, shutdown and codec test runs. Current source includes the named tests. Treat the later specific test records plus current source as the current evidence state; do not retain the earlier “not implemented” assertion.
2. The addenda establish focused slices only. They do not close Core recovery, entire crash-resume behavior, complete slot matrix, full strict-mode integration, or the SDD-wide acceptance.
3. The report’s phrase “No independent reviewer or Systems Engineer has reviewed these changes” at line 83 predates the later REV-004 review artifact. REV-004 has an independent review scoped to its gateway-only finding and does not constitute a review/acceptance of all App A work.
4. The SDD v1.0 baseline is distinct from the later Addenda M/N dated notes. Those notes state they are unreviewed and not approved; no requirement or design baseline change is inferred from them.

## Remaining work and gates

### Dispatchable without a new human decision (G0/G1 bounded work)

| Work | Owner role | Acceptance | Inputs / prerequisites |
|---|---|---|---|
| Reconcile the *existing evidence report* summary table with its later test addenda; mark report scope/date and distinguish focused evidence from acceptance closure. | Software Engineer (artifact owner), independent Systems Engineer review | Contradictory UT-APP-24, partial-clock, recovery/shutdown claims become consistent; every pass is tied to exact test command/date and bounded scope; no claim that parent acceptance or G1 passed. | Current source, this map, recorded test results in evidence report. Documentation-only; no SDD change. |
| Prepare a test-to-acceptance delta for existing `GameSetupService`, `resume_game`, and `EngineGateway` tests, identifying which named UT/CT cases are fully or partly satisfied and which are absent. | Systems Engineer | Explicit row-level mapping from applicable SDD test IDs to test names, conditions, and evidence; unknown links marked unverified. | SDD §8/§9, `docs/test-strategy.md`, current tests/evidence. Do not broaden the baseline. |
| Finish any isolated service-level test gaps proven independent of Core/gates (e.g., remaining UT-APP-04 slot table cases), after an owning engineer confirms exact uncovered cases from the mapping. | Software Engineer | Named SDD vectors pass with bounded focused test command and no change to gated public interfaces. | Delta mapping above; claim/dispatch only after PM confirms actual Beads readiness and no active conflicting WIP. |

These are candidate dispatches, not claims that matching issues are currently open or ready. Beads was inspected; the parent `.3.12` is visible as ready but flagged `churn:flagged`; use `bd ready` and claim-time dependency checks before dispatch. The report’s previously completed focused tasks must not be reopened solely to restate their evidence.

### Blocked by human decision / gate

| Beads item | Human decision/gate | Work affected |
|---|---|---|
| `chess-a0r.3.12.10` | REV-001 `analysis_used` finding disposition is explicitly a human decision. | Do not change the accumulated-value/GameEnd semantics or SDD note until disposition. |
| `chess-a0r.3.81.8.3` | CR-43 recovery/create-fresh decision remains open. | Store `create_fresh` and dependent Core recovery integration, including FIND-APP-A-002 closure. |
| `chess-4wb` | G2 human gate for CR-44 AnalysisWorker lifecycle. | Core startup/readiness/stop/join lifecycle consumes the agreed worker contract; no implementation assumption before gate. |
| `chess-a0r.3.12.6` | Current Core task is blocked on `.3.81.3` (blocked), `.3.81.4` (open), `.3.95.3` (open), and `.3.12.7` (closed prerequisite). | Core startup/recovery/shutdown implementation. Recheck all dependency states after decisions; do not infer readiness from a closed dependency alone. |
| `chess-a0r.3.12.14` and downstream `.3.12.11`, `.3.12.12` | REV-002/003 remediation waits on `chess-4wb`, `.3.81.8.3`, and Core `.3.12.6`. | Strict warnings/build integration criterion and AppError-boundary mapping for `GameIdReused`. Avoid domain-enum changes without G2. |
| `chess-a0r.3.12.2` | Old FIND-APP-A-002 remains blocked on `chess-s9x` and `.3.81.3`; its exact current disposition should be reconciled against the newer CR-43 issue rather than duplicated. | Recovery/create-fresh; possible stale duplicate of current recovery gating. |

Other currently open human gate `chess-n3k` is G-5 Step 3 exit and does not authorize or unblock this App A Part A work. GATE-114 remains pending whole-App-A G1 and is not passed by REV-004’s scoped review.

### Requires CR / G2 / G3

- Changes to the approved error/domain contract, including moving or adding domain error variants for REV-003, require the applicable change path and G2; the scoped proposal is to map at the AppError/ProtocolError boundary once that boundary exists.
- AnalysisWorker startup, readiness, recovery restart and shutdown ownership follow CR-44/G2 (`chess-4wb`). No worker lifecycle behavior should be silently added to the baseline.
- CreateFreshStore recovery requires CR-43 decision/baseline (`.3.81.8.3`) and dependent Store/Core work; it is not a G0 implementation choice.
- The complete Core facade/recovery flow is not a docs-only G0 task. It depends on these decisions and on its explicit prerequisite beads.

## Recommended next bounded sequence

1. **Documentation correction (dispatchable):** assign evidence-report reconciliation to Software Engineer; request independent Systems Engineer review. This corrects the record only and does not alter approved scope or acceptance.
2. **Decision closure (human):** present/resolve `.3.12.10`, `.3.81.8.3`, and `chess-4wb` through the established gate package. Keep dependent implementation blocked until each relevant decision is recorded.
3. **Core implementation (after dependencies):** Software Engineer executes `.3.12.6` only after `bd show` confirms `.3.81.3`, `.3.81.4`, `.3.95.3`, `.3.12.7`, and relevant human gates are satisfied; acceptance should include Core open/recovery/shutdown integration and bounded failure-path verification from B10/approved changes.
4. **Boundary findings (after Core):** Software Engineer resolves `.3.12.14`, with independent review; then resolve dependent `.3.12.11` and `.3.12.12`. Do not change `chess-domain` interfaces unless a G2 change approves it.
5. **Whole-App-A gate:** Systems Engineer/independent reviewer reconcile every parent acceptance row and planned verification ID against evidence; only then prepare a G1 package for GATE-114. This map does not pass that gate.

## Trace quality and limitations

- **Upstream:** B10 SDD design entities/test IDs and parent acceptance; downstream: residual Beads tasks and eventual GATE-114 review package.
- **Orphans/unverified:** Full test-ID-to-current-test mapping is not complete; UT-APP-16, UT-APP-04 matrix, several CT cases, UT-APP-32/34 and full Core integration remain unverified or absent as detailed above. No claim of complete RVTM coverage is made.
- **Confidence:** High for absence of Core facade, presence of the cited focused tests, and contradiction within the evidence report; moderate for broader “not implemented” boundaries because this is scoped to current App A source/tests and the named artifacts rather than an exhaustive code review.
- **Verification performed:** read-only source/test/artifact inspection and current Beads state inspection. No tests were run for this trace.

## Assumptions

- B10 v1.0 is the controlling approved SDD for this task; later Addenda M/N are not approved baseline changes as their own text states.
- The parent acceptance bullets are conjunctive; focused component tests do not by themselves satisfy the complete SDD scope.

## Open items (TBD/TBR/TBC)

- **TBD — Software Engineer:** full UT/CT-to-source/test evidence map for all parent acceptance rows; close before whole-App-A G1 package.
- **TBD — PM:** confirm whether legacy FIND-APP-A-002 bead `.3.12.2` is superseded/duplicate relative to CR-43 tracking; preserve history and dependencies.
- **TBR — Systems Engineer:** quantify remaining coverage gaps by named module and applicable strategy target after broad Core integration exists.

## Questions for you

None required to deliver this trace. Human decisions listed above remain with their designated gate authority.

## Next step

PM verifies this artifact against current Beads dependency state, then dispatches only the documentation correction or other specific service-level gaps proven ready; keep gated implementation blocked pending recorded decisions.
