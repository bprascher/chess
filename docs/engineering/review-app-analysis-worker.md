# Independent AnalysisWorker review

**2026-12-04 · Reviewer · chess-a0r.3.95.3 · Recommendation: request changes.**

One shutdown requirement remains unmet. The worker joins its Tokio task and awaits writes already sent, but a Store read started by the worker can outlive that join. The 84 tests on the supported target passed. This report records an engineering recommendation.

## Scope and authority

Reviewed the worker change on `feat/phase3-burndown-2026-12-03` (base `d2a1def`), including `analysis/`, the gateway and stored-context changes, and the Store and engine calls the worker relies on. The review is a separate invocation from the implementation. The contract is DD-APP-13 and IFP-APP-05 as amended by [SDD §11.9](../design/SDD-chess-app.md#119-dated-note-of-2026-12-03-cr-44-g2-at-chess-4wb-passed-with-conditions-c1-to-c8-version-104), with ALG-APP-12 and ALG-APP-15. The recorded design authority is `chess-4wb` (C1–C8 with C1 value 1), the §11.9 desk rulings, and Brian's recorded answer in `chess-a0r.3.162`. This review changes no gate or implementation.

## Findings

### FIND-AW-01 · Major · Store read can outlive worker shutdown

[OBS] IFP-APP-05 says shutdown succeeds when no worker can still use the Store, and that the Store remains alive until join. C7 narrows the owner checks and lets the worker drop an engine request while awaiting sent writes. The Store lifetime rule still applies. `WorkerHandle::stop` awaits its supervisor at `analysis/worker.rs:192–202`. Its worker drops pending work on stop at lines 550–551, 563 and 576. That work includes direct Store reads through `read` (lines 591–607 and 676–691), as well as context reads inside the cancellable gateway request (worker lines 787–788, `gateway.rs:323–329`, `session.rs:400–404`).

[OBS] `chess-store/src/store.rs:213–222` clones the reader pool into a `spawn_blocking` closure and awaits the join handle. `chess-store/src/readpool.rs:48–64` can wait for a pooled connection and execute the query after one becomes available. Dropping the outer read future drops the join handle while the closure still holds the pool. Consequently a worker-originated query can still run after `stop` returns, including in a pool wait. This affects the shutdown guarantee and can leave SQLite reader resources alive during Store teardown. The path identified here performs reads.

[RAN] A standalone scratch check used the locally built Tokio 1.54.1. It awaited a gated `spawn_blocking` closure through an outer future, waited for the closure to start, dropped that future, and observed that the closure still owned its cloned pool token until the gate was released. Result: `blocking closure retained its pool after dropping the awaiting read future`. This verifies the runtime mechanism. The complete worker-plus-Store shutdown race was traced from source.

Verification to close: start a real Store read or gateway context read with a controllable blocking boundary. Publish stop and assert that stop/join stays pending while the sent read remains outstanding. Release it and assert that the worker joins with no Store operations outstanding. Keep the active-search and sent-write shutdown cases passing.

### FIND-AW-02 · Minor · Production startup requeue lacks a worker-level test

[OBS] `analysis/worker.rs:119–122` forwards `enqueue_failed_once_per_start` to the real Store. UT-APP-41 and UT-APP-49 observe the call via a separate `ProbeStore` implementation (`analysis/worker/tests.rs:288–291,1260–1276,1609–1643`). CT-APP-38 uses the production adapter and a new imported game (lines 1127–1147). The Store's own test starts at `chess-store/tests/job_queue.rs:402` and verifies the real method, but neither test would detect that the worker's production adapter returns a constant without calling it. The handoff's partial mutation result for worker line 121 is consistent with that gap.

Verification to close: seed a failed analysis job, reopen the Store, start the worker through the production adapter, and observe completion after requeue. The existing probe tests can keep checking timing, retries, and order.

### FIND-AW-03 · Minor · Permanent Store read error lacks a worker-level test

[OBS] `analysis/worker.rs:591–609` retries reads on `Busy` and `Unavailable`. The existing test at `analysis/worker/tests.rs:1231–1244` injects a busy read and a busy completion. Its neighboring permanent refusal case (lines 1246–1255) injects an upsert refusal. The context classification cases exercise a different error channel. Without a held-job read case for a permanent error, a change to retry all eligible read errors could keep an unprocessable job running and delay later jobs.

Verification to close: inject a non-transient error into a real worker read path through the probe, assert that the read is attempted once and the job is marked failed, then observe a later job proceed.

## Contract and verification results

App source paths in this table are relative to `crates/chess-app/src`. Test references are to `analysis/worker/tests.rs` unless specified otherwise.

| Criterion | Result and evidence |
|---|---|
| C1, UT-APP-44/45 | **Met for worker.** The rules engine detects no legal moves and check state before any engine search (worker lines 748–765). Writes distinguish checkmate `mate=0` and stalemate `cp=0` and leave best move and depth empty (lines 715–730). UT-APP-44/45 test both movers, including terminal resume and the mate-to-stalemate loss case (tests lines 908–1008). CT-APP-37 is assigned to `.3.13`. |
| ALG-APP-12/15, UT-APP-07/51 | **Met for worker.** Gateway normalization uses the searched position's mover and transforms White-point-of-view scores once (`gateway.rs:620–655`). The worker uses the mover of the transition and the previous stored score, or computes the missing baseline without persisting it (worker lines 694–741). `flags.rs:24–54` implements the empty-loss, mating-zero and forced-mate flag rules. The centipawn boundary cases and all M1–M17 vectors passed (`flags.rs:88–150`); worker rows exercise the stored fields (tests lines 857–905). The v1.0.5 text at SDD lines 916–941 agrees with Brian's answer in `.3.162`. |
| C2, UT-APP-46 and CT-APP-38 | **Met for worker.** `session.rs:407–460` creates a finished imported-game context without reading players, mode or matchup; other rows still require them. UT-APP-46 tests imported context with missing details and fail-closed paths (tests lines 1011–1102). CT-APP-38 exercises a real temp Store with a fake engine and checks each row and the completed job (lines 1127–1147). |
| C3 and ruling 1, UT-APP-47 | **Met in injected-clock cases.** Timer and stop branches remain live while a request is pending (worker lines 543–578), a due beat precedes a write retry (lines 623–635), and a successful upsert is followed by a beat (line 740). Tests cover cadence through a hanging search, next-tick heartbeat retry, backoff, and a write spanning a due tick (lines 1429–1550). A real arbiter wait spanning a tick and real writer-contention timing remain unmeasured. |
| C4, UT-APP-48 and CT-APP-12 | **Met.** Worker calls `BackgroundAnalysis` with the same request after `Preempted` (worker lines 782–804). Gateway maps that purpose to the background lane and finished-game policy (`gateway.rs:690–717`). UT-APP-48 checks same-ply retry and the audit purpose (tests lines 1577–1603). The shell-engine case exercises the real arbiter and completes all rows following interactive preemption (lines 1750–1806). The in-progress fixture observes no search and no row (lines 1151–1163). |
| C5, UT-APP-41/42/43 and crash reclaim | **Split matches the SDD.** UT-APP-41 covers the start barrier and failed startup without a handle (tests lines 1260–1290). UT-APP-42 covers idle stop and join (lines 1294–1316). UT-APP-43 covers interrupted search, lease reclaim under injected time, sent writes and heartbeat on stop (lines 1327–1423). The CT-APP-12 partial-job test injects task termination and resumes only missing plies (lines 1167–1194). FIND-AW-01 qualifies the join guarantee. Core halves of UT-APP-41/42 and CT-APP-35/36 are assigned to `.3.12.6`. |
| C6, UT-APP-49 | **Met for the exercised paths.** Start acknowledges after the two enqueue attempts, before the claim or engine (worker lines 206–259 and 421–436). Supervisor logs task panic (lines 240–246). UT-APP-49 checks startup without engine contact, retry dates, distinct owners, interruptible claim retry, idle stop and error log (tests lines 1609–1701). FIND-AW-02 and FIND-AW-03 describe test gaps. The 1–30 s backoff and 5 s idle tick are provisional estimates pending `.3.154` follow-on retry policy. CR-58 requirement wording is a separate approval. |
| C7 and ruling 2, UT-APP-50 | **Partial.** A lost owner prevents a later row and job completion/failure (worker lines 517–524, 641–668). The version accessor can warm through a handshake without searching (`gateway.rs:262–279,398–403`), and the worker fails a ply without inventing a version (worker lines 715 and 813–818). Tests cover no row after `NotOwner`, a terminal-only resume that sends no `position` or `go`, refusal when the engine is absent, and no new write after stop (tests lines 1369–1400,1518–1575,1809–1872). FIND-AW-01 remains open. Engine-pool shutdown order belongs to `.3.12.6`. |
| C8 | **Trace confirmed.** `bd show chess-a0r.3.12.6 --json` lists blockers `.3.95.3` and `.3.81.3`. `bd comments chess-a0r.3.146` records that individual heartbeats and upserts count toward the shared writer measurement. The latency was not measured in this review. |

## Commands and scope limits

| Command | Observed result |
|---|---|
| `rustc -V && cargo -V` | Both 1.99.1. |
| `cargo test --offline -p chess-app --lib --features test-support` | 84 passed, 0 failed, 0 ignored. |
| `cargo check --offline -p chess-app` | Exit 101, 77 dead-code errors, consistent with `.3.12.11`. |
| `cargo fmt -p chess-app --check` | Exit 0. |
| `cargo clippy --offline -p chess-app --lib --features test-support --profile test` | Exit 101, 13 diagnostics in gateway, session, setup and journal codec. None in `analysis/`. |
| `git diff --check -- crates/chess-app` | Exit 0 for tracked changes. |

[OBS] Checked changed tracked lines and the new analysis module for `allow` and `expect` lint attributes. The existing gateway `allow(dead_code)` at line 20 predates the change and has a source comment. No new lint suppression was found. The Rust review applied the repository warning policy and inspected cancellation, ownership, retry and shutdown. No CERT conformance claim is made.

The earlier interrupted mutation run was not rerun. The reported inclusive-boundary mutations to `favours` affect only zero, which the legal-position search rejects and terminal output handles before the helper sees it (worker lines 755–765,790–794 and `flags.rs:37–48`). The requeue and read guard mutations point to FIND-AW-02 and FIND-AW-03. The stop seam proves that a delayed sent write reports a missed deadline, but does not establish behavior at exact clock equality. Startup panic and unexpected task end are exercised by UT-APP-41 and UT-APP-49. The idle/retry test records retry timestamps and claim wake behavior; no conclusion about the exact prior surviving idle or supervisor expressions was drawn from line numbers alone.

Unverified here: Core lifecycle and engine-pool shutdown order; CT-APP-37; real process kill or Stockfish; real long engine-lane and busy Store tests for the heartbeat; shared writer delays; the normal no-feature test target; full mutation rerun; sanitizer, supply-chain and workspace-wide checks.

## Verdict on the AW-01 corrective patch

**2026-12-04 · Reviewer, separate invocation that wrote neither the patch nor the review above · `chess-a0r.3.95.3.1`, `.3.95.3.2`, `.3.95.3` · Recommendation: FIND-AW-01 is fixed. Accept `.3.95.3`, with FIND-AW-02 and FIND-AW-03 still open under `.3.95.3.2`, subject to the pending G1 desk review of the patch.** This is a recommendation. It records no gate approval. The user must be asked before any approval is recorded. It replaces the "request changes" result above only for FIND-AW-01.

### The patch reviewed

[OBS] The patch is in the uncommitted working tree on `feat/phase3-burndown-2026-12-03`: `Worker::hold_read` (`analysis/worker.rs:583-606`), used by `read` (line 627) and by the context lookup in `evaluate_position` (line 813); `EngineGateway::prepare_background_analysis`, `prepare_request` and `search_authorized` (`gateway.rs`, about lines 318-400); and three `ut_app_43_stop_drains_*` tests (`analysis/worker/tests.rs:1374-1462`). SHA-1 prefixes: `worker.rs` `74c06722`, `gateway.rs` `224d3d32`, `tests.rs` `e13509e4`. They were the same before and after the runs below.

### FIND-AW-01: fixed

- [OBS] A read that has started and is still pending when `hold` returns, for `stop` or lost ownership, is awaited before the worker goes on. A read never polled is not started. The context lookup is now separate from the search, so the lookup is drained and the search is still dropped. The search future of a drained lookup is never polled, so the engine is not contacted.
- [OBS] The other Store calls of the worker (enqueue, claim, heartbeat and the writes) are awaited directly or to completion inside `hold`. `Store::read` awaits its `spawn_blocking` handle (`chess-store/src/store.rs:217-226`), so awaiting the outer future covers the blocking query.
- [INF] The search future makes no Store call for `BackgroundAnalysis`: the purpose maps to `Action::PostGameAnalysis`, and the analysis latch runs only for an unfinished training game under the live and what-if purposes.
- Test limit: the gateway case holds the context provider just before its real Store reads, and the direct case holds the `ProbeStore` seam just before the real read. Neither holds the blocking closure in the real reader pool. That last step rests on the `Store::read` source above.

### New problems looked for

| Concern | Result |
|---|---|
| Deadlock | None found [OBS]. The outer read future holds no pooled connection or lock between polls; `ReadPool::with` takes and returns the connection inside the blocking closure. The heartbeat uses the writer. While a heartbeat is in flight after `stop`, the read is not polled; the heartbeat does not depend on it, and the drain follows. |
| Lost ownership during a pending read | Handled [OBS], [RAN]. The worker stops heartbeating, writes nothing more, awaits the read, then leaves the job. A test covers `stop` arriving during that drain. While the read is pending the worker claims nothing else, which is intended. |
| Shutdown time | **FIND-AW-04 · Information.** [OBS] `stop` now waits for the whole context lookup, so the drain can start further reads after `stop`: for a stored game with players, up to `get_game`, `game_moves` and two `get_player` calls (`session.rs`, `stored_game_context` and `context_of`). The reader pool wait has no timeout (`chess-store/src/readpool.rs`). IFP-APP-05 gives Store lifetime precedence over the 5 s estimate, and `StopReport.deadline_exceeded` reports the overrun. Duration was not measured. For `.3.12.6`: Core must not drop the `stop` future on a timeout and then close the Store, because that detaches the join. |
| Flakiness | The three new cases passed 40 of 40 repeated runs [RAN]. |

**FIND-AW-05 · Information.** [OBS] `step-chess-app-analysis-worker-evidence.md` section 6 still says a Store read dropped at `stop` can outlive it. The patch makes that statement out of date, and the 87-test result and the three new cases are not recorded there. Close with a dated note by the owner of that file.

### Test gaps (`.3.95.3.2`): not addressed

[OBS] No test was added for FIND-AW-02 or FIND-AW-03. [RAN] Mutations M5 and M6 below pass all 35 worker tests, so both gaps remain. `.3.95.3.2` should stay open. Both are Minor: the production code reads correctly.

### Runs

[RAN] rustc 1.99.1, own `CARGO_TARGET_DIR` in the session scratchpad.

| Command | Result |
|---|---|
| `cargo test -p chess-app --lib --features test-support --offline` | 87 passed, 0 failed |
| `... --offline ut_app_43_stop_drains`, 40 times | 0 failing runs |
| `cargo fmt -p chess-app --check`; `git diff --check -- crates/chess-app` | Exit 0; exit 0 (tracked files) |
| `cargo check -p chess-app --offline` | Fails, 77 errors (dead code, expected, `.3.12.11`) |
| `cargo clippy ... --lib --features test-support --profile test` | Fails, 13 errors, none in `analysis/` |

Targeted mutations, applied one at a time to a scratch copy of the tree, filter `analysis::worker`:

| Mutation | Result |
|---|---|
| M1 remove the drain | Killed: all 3 new cases fail |
| M2 drain only on `stop`, not on lost ownership | Killed: the lost-ownership case fails |
| M3 direct reads use `hold` | Killed: direct and lost-ownership cases fail |
| M4 context lookup uses `hold` | Killed: gateway case fails |
| M5 production adapter requeue returns `Ok(0)` | **Survived** (AW-02) |
| M6 `read` retries every error | **Survived** (AW-03) |

### Recommendations by issue

| Issue | Recommendation |
|---|---|
| `.3.95.3.1` (AW-01) | Evidence supports closing, once the G1 desk review of the patch is disposed. |
| `.3.95.3.2` (AW-02, AW-03) | Keep open. |
| `.3.95.3` (review) | Can be recommended for acceptance. The PM decides whether the open Minor child stays under it or moves before it closes. |
| `.3.148` (C1) | Supports closing: worker rule met, UT-APP-44/45 pass. CT-APP-37 (`.3.13`) and `.3.161` wording are tracked separately. |
| `.3.149` (C2) | Supports closing: UT-APP-46 and CT-APP-38 pass and were reviewed. |
| `.3.150` (C3) | Supports closing: UT-APP-47 injected-clock cases and the `NotOwner` reaction pass. A real engine-lane wait and real writer contention stay unmeasured. |
| `.3.151` (C4) | Supports closing: UT-APP-48 and the real-arbiter CT-APP-12 case pass. |
| `.3.152` (C5) | **Keep open.** Its acceptance needs the Core half and CT-APP-35/36 (`.3.12.6`), which have no evidence. |
| `.3.153` (C7) | Supports closing: replacement sentence desk-checked (section 11.9), UT-APP-43/50 show no row after `NotOwner` or `stop`. |

`.3.148`-`.3.151` and `.3.153` wait on `.3.95.3` in the tracker. The C1-C8 results rest on the review above plus the 87-test rerun; they were not reviewed again line by line.

### Gate and scope limits

Recommended class for the patch: G1 (inside `chess-app`; the gateway change is crate-private; no edge or public contract changes). Status: PENDING, fresh system-architect desk review. Not run or not analyzed: Core lifecycle, CT-APP-35/36/37, real Stockfish, process kill, shutdown timing under a busy database, a real reader-pool block from the App side, workspace-wide tests, coverage, a full mutation run, supply-chain checks. `chess-store` was being edited by another engineer during this review; the App tests built against its working-tree state at the time of the run. No CERT conformance claim.
