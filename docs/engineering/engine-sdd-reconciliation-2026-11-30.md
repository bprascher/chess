# Engine SDD and implementation reconciliation

**Date:** 2026-11-30  
**Work item:** `chess-a0r.3.44`  
**Baseline:** B8 (engine SDD retains its 1.0 BASELINED status and B6 dated notes)  
**Mode:** Brownfield architecture reconciliation and G0 test follow-up. The original reconciliation was source inspection only; the NF-07 child added one test and ran the focused test plus an isolated sequential mutant.

## Engagement and gate

Scope is limited to AN-EN-01..04, their verification mapping, NF-07 pool shutdown testing, and NF-03 depth-zero interpretation. Current code/documentation behavior is not changed by this report.

| Factor | Score | Basis |
|---|---:|---|
| Blast radius | 1 | Engine component and its one app consumer |
| Reversibility | 1 | Current actions are documentation/test reconciliation |
| Novelty | 0 | Existing UCI driver/pool implementation |
| Regulatory/safety | 0 | None identified |
| Cost | 0 | Reconciliation/test effort only |
| Data sensitivity | 0 | No stored data effect |
| Cross-component coupling | 1 | `chess-app` consumes `SearchResult` and the engine-contract suite |
| **Total** | **3/21 (R0)** | Applies to this read-only reconciliation only |

Changing the public `EngineConfig` fields or `SearchResult` contract is a separate project G2 change and must stop for human approval. This report is not that approval and does not approve the existing SDD amendment.

### [Architect]

The existing SDD already has AN-EN-08 (3.10.13, dated 2026-11-10), an as-built reconciliation of AN-EN-01..04. Most claims still match the current implementation. It explicitly says it was not independently reviewed, its source read was not rerun, and nothing in it is approved. The table should be retained as the decision history, then independently reviewed and corrected where the current verification mapping is imprecise.

| Item | Current source/test evidence | Reconciliation / required follow-up |
|---|---|---|
| AN-EN-01 poll order | `driver.rs:751-842` shows a biased `select!`: dropped reply, hard deadline, soft deadline, command receive, then one `read_msg`; `Proc::next_msg` returns one line per call (`driver.rs:276-293`). Flood tests exist at `tests/rework.rs:39-109`. | AN-EN-08 R-1/R-2 accurately describe the current order and structural one-line turn. No production code change indicated. Retiring `max_lines_per_poll` remains a proposed SDD disposition, not an accepted decision. |
| AN-EN-02 stop acknowledgement | `EngineConfig` has `soft_stop_grace`, `hard_kill_grace`, `drain_timeout`, but no `stop_ack_bound` (`config.rs:9-34`). Deadlines are movetime plus soft/hard grace (`driver.rs:718-727`); drain uses `drain_timeout` (`driver.rs:850-870`). | AN-EN-08 R-3 matches code. The design promise for an engine that ignores `stop` remains unresolved in OQ-EN-004. Brian must choose whether to implement the bound or accept the documented limitation. Adding a public config field requires G2 approval. |
| AN-EN-03 position cap | `SearchRequest::MAX_MOVES` is a public constant of 10,000; requests over it are rejected (`types.rs:148-174`). `EngineConfig` has no `max_position_moves` field. | AN-EN-08 R-4 matches code. The SDD interface card should list the constant if retained. The 10,000 value's “above any real game” basis remains `[UNV]`; do not restate it as measured. Making it configurable changes a public interface and needs G2 approval. |
| AN-EN-03 write deadline | All regular writes are wrapped with `handshake_timeout`; timeout kills the child and returns `SearchTimeout` (`driver.rs:463-482`). Shutdown's `quit` write and wait use `shutdown_grace` (`driver.rs:436-451`). | AN-EN-08 R-5 matches the implementation, including the possibility that a blocked search write outlasts the hard search deadline by up to the handshake timeout. No code change is indicated unless the owner chooses the earlier design deadline semantics. |
| AN-EN-04 FakeEngine fidelity | AN-EN-04 rules 1–5 are noted as built in AN-EN-08. App SDD D-121 requires one contract suite over the app wrapper's real and fake variants (`SDD-chess-app.md:1192`). | The shared contract suite CT-EN-086 remains a test follow-up; no such suite was found in the engine tests. App Part A owns the wrapper integration. Track it with App A rather than implying it is complete in the engine. |
| CT-EN-080/081/082/085 mapping | Flood tests (`tests/rework.rs:39-109`), interactive-preemption race (`:409` onward), and shutdown during hung start (`:244` onward) match the behaviors named in AN-EN-08 R-6. | Test names are not CT IDs, but the existing mapping is plausible by source inspection. The full test bodies were not executed in this reconciliation. |
| CT-EN-084 mapping | SDD AN-EN-03 3.10.13 describes a non-reading engine with a **200,000-move** request. Current blocked-write test uses `long_request(1000)` with a 1,024-byte scripted pipe (`tests/rework.rs:307-335`). The maximum admitted request is 10,000 (`types.rs:152,166-173`); a 200,000 request would be rejected before writing. A separate test checks over-limit rejection (`tests/rework.rs:359-365`). | **Concrete trace mismatch.** Amend the verification description/mapping to an admitted request that blocks (the existing 1,000-move fixture), while keeping the over-limit rejection as its own check. Do not claim a 200,000-move blocked-write test exists. No production change required. |
| CT-EN-083 | No test was found for an engine that ignores `stop` and is killed at a distinct `stop_ack_bound`. | Still deferred with OQ-EN-004; do not create a test for behavior the implementation/design has not selected. |
| CT-EN-086 | No shared contract suite was found in `chess-engine/tests`; App SDD D-121 describes the planned real/fake wrapper test. | Required test follow-up is under App A; do not close by name mapping alone. |

### NF-07 — parallel shutdown

`pool.rs:34-41` uses `JoinSet` to spawn all `UciEngine::shutdown` calls before joining them, so implementation is already parallel. The existing `tests/pool.rs::ct_en_034_shutdown_is_bounded_by_the_grace_period_and_kills_a_stubborn_engine` uses two `ignore_quit` engines but permits `2 * grace + 1500ms` (`tests/pool.rs:96-124`); this does not reliably fail a sequential implementation. The other multi-instance test, `tests/rework.rs:266-303`, uses four engines stuck before handshake, not engines that ignore `quit` after becoming ready.

**SWE child result (`chess-a0r.3.44.1`):** Added `nf_07_shutdown_waits_for_quit_ignoring_engines_in_parallel` in `crates/chess-engine/tests/pool.rs`. It warms four engines, confirms every handle is `Health::Ready`, confirms four children are alive, then times pool shutdown. Each fixture ignores `quit`; `shutdown_grace` is 300ms. The upper bound is `2 * shutdown_grace + 200ms = 800ms`, leaving one full grace of scheduling margin over the parallel grace and remaining below the four-grace sequential lower bound (1,200ms). It asserts the alive count is zero and pool computer count is zero before checking elapsed time.

**Evidence [RAN]:**

| Run | Exact command / setup | Result |
|---|---|---|
| Existing baseline | `cargo test -p chess-engine --test pool ct_en_034_shutdown_is_bounded_by_the_grace_period_and_kills_a_stubborn_engine -- --exact --nocapture` | 1 passed, 0 failed. |
| Parallel implementation | `cargo test -p chess-engine --test pool nf_07_shutdown_waits_for_quit_ignoring_engines_in_parallel -- --exact --nocapture` | 1 passed, 0 failed; finished in 0.31s. |
| Sequential mutant | In a temporary isolated workspace copy at `/private/tmp/nf07-mutant-workspace`, replaced `shutdown_all`'s `JoinSet` fan-out/join with `for e in engines { e.shutdown().await; }`; ran `CARGO_TARGET_DIR=/Users/brianprascher/Projects/chess/target cargo test -p chess-engine --test pool nf_07_shutdown_waits_for_quit_ignoring_engines_in_parallel -- --exact --nocapture`. | Expected failure: elapsed `1.212321542s` exceeded the 800ms bound; 0 passed, 1 failed. The mutant is not in the project workspace. |
| Formatting / whitespace | `rustfmt --edition 2024 --check crates/chess-engine/tests/pool.rs`; `git diff --check -- crates/chess-engine/tests/pool.rs` | Both exited 0. |

No production source, public API, dependency graph, or App A file was changed. This fulfills the NF-07 test acceptance; the broader reconciliation and its other findings remain open as described below.

### NF-03 — depth zero and the App contract

`SearchResult` documents `Cp(0)` with `depth == 0` as “no `info` line” (`types.rs:59-68`). `Accum::finish` emits that sentinel when neither a completed nor bound line names `best` (`driver.rs:957-989`), and `ef_08_when_no_line_names_the_best_move_the_result_says_so` asserts it (`tests/rework.rs:384-398`). App IFR-APP-01 exposes `score` and `depth` but does not say that this pair means “evaluation unavailable” (`SDD-chess-app.md:433`); I found no current App consumer handling in source. The app code is in progress, so this is an integration contract gap, not evidence that an implemented consumer is wrong.

**Recommendation:** preserve the existing engine representation and explicitly specify in the App SDD/EngineGateway contract that `depth == 0` is not a neutral `0 cp` evaluation and must not be persisted, displayed, or used for draw decisions as a numeric score. Add a gateway/analysis test when the corresponding App code is implemented. Changing `SearchResult.score` to `Option<Score>` is a public API change and requires a separate G2 decision; it is not recommended absent a consumer need.

### [Review Board]

- **FND-ENG-001 | Minor | Verification trace:** CT-EN-084's 200,000-move wording is incompatible with the 10,000-move request cap and overstates the current test. Correct the SDD acceptance to the admitted blocked-write fixture and keep cap rejection separate.
- **FND-ENG-002 | Minor | Test adequacy:** NF-07 remains open. The code is parallel, but existing tests do not show that several ready, quit-ignoring processes shut down without per-instance delay. Add the test-only SWE child specified above.
- **FND-ENG-003 | Major for App integration | Data/consumer semantics:** depth-zero is documented in the engine type but not in App IFR-APP-01 or App behavior. Resolve the consumer rule before implementing score persistence, draw decisions, or display paths; recommendation is “unavailable, not zero.”
- **FND-ENG-004 | Process | Baseline governance:** AN-EN-08 is explicitly marked not independently reviewed/not approved. This review supplies a separate reconciliation, but does not approve or rebaseline the SDD. The System Architect/PM must route any text correction through the applicable B8 change-control and review process.

## Proposed SWE child and dependency

Parent: `chess-a0r.3.44`. Child owner: `software-engineer`, test-only, estimate to be PM-set after claim. Dependency: child must complete before `.3.44` closes. Acceptance: a ready, `ignore_quit` multi-engine fixture; shutdown completes within a count-independent bound tied to `shutdown_grace`; all processes dead; test kills a sequential-shutdown mutant; exact command/result added to evidence. This reconciliation itself does not claim the test has run or passed.

## Open decisions, limits, and confidence

- OQ-EN-004 still requires Brian's choice: implement `stop_ack_bound`, or accept the current hard-kill/drain behavior and amend the design accordingly. No answer is inferred.
- OQ-EN-005 still needs a desk-review disposition for the `max_lines_per_poll` proposal and the public position-cap representation.
- OQ-EN-006 and the underlying EF-08 result/best mismatch were not re-investigated here; they are out of this issue's assigned NF-03 scope.
- The baseline, focused NF-07 test, mutant test, and formatting checks above were run. Other tests, full workspace builds, coverage, and App integration were not run as part of this child.
- Confidence is high for the cited current-code descriptions and CT-EN-084 mismatch; medium for the recommended App consumer rule because the App implementation is incomplete.
