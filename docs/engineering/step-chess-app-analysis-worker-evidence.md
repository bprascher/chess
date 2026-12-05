# AnalysisWorker implementation evidence (`chess-a0r.3.95.2`)

**Date:** 2026-12-04. **Stance:** Software Engineer (implementation). **Status:** implemented, **not independently reviewed** (`chess-a0r.3.95.3`). This file gives evidence; it approves nothing and closes no finding.
**Authority:** gate `chess-4wb`, Brian Prascher, 2026-12-03, relayed: "I pass G2 at chess-4wb with conditions C1-C8 using C1 value 1."; forced-mate loss answer on `chess-a0r.3.162`. **Contract:** `docs/design/SDD-chess-app.md` §11.7 and §11.9 (v1.0.4/1.0.5, desk-check rulings 1 and 2), DD-APP-13, ALG-APP-12/15.
**Tree:** `feat/phase3-burndown-2026-12-03`, HEAD `d2a1def` plus uncommitted work (other `chess-store` changes in the tree are not part of this task and were not edited). Toolchain rustc/cargo 1.99.1 `[RAN]`. Nothing committed or pushed.

## 1. What was built `[OBS]`

| File (under `crates/chess-app/src/`) | Content |
|---|---|
| `analysis/mod.rs` (new) | module |
| `analysis/flags.rs` (new) | ALG-APP-12 loss and flag, mate-score rule |
| `analysis/worker.rs` (new) | DD-APP-13 loop behind the crate-private `start` / `WorkerHandle::{wake, stop}`; `WorkerClock` and `WorkerStore` seams |
| `analysis/worker/tests.rs` (new) | worker cases |
| `gateway.rs` | `EngineFactory::version` (pool: handshake report, else warm, no search); `analysis_engine_version`; `ContextError::Transient` |
| `session.rs` | imported games get a finished context (C2); busy/unavailable context reads map to `Transient`; `context_of` split out of `stored_game_context` |
| `lib.rs` | `mod analysis;` |

Scope check `[RAN git status --short]`: no change to any other crate by this task, no manifest or `Cargo.lock` change, no new dependency or tokio feature, no Store, domain or engine public API, schema or protocol change. No warning suppression added.

SHA-256 of the files as tested `[RAN shasum -a 256]`:

| File | SHA-256 |
|---|---|
| `analysis/flags.rs` | `9da15c3038a30b2b30fef47a7a308dda2ca09dd8da0c1a7efa1bfcaef905b8d3` |
| `analysis/mod.rs` | `53a479ef32fa338a5bccec479d18f240867156cd9475a0cdb90881983bdb3e12` |
| `analysis/worker.rs` | `e96dc52b49518493dc0a3bdb0b1814065ea57e84b5cb272e50e95f9f42ce96da` |
| `analysis/worker/tests.rs` | `1c0a3dc4e3312b2583c95f55fe19d3aa02219bd3e01efd8bb3a85558f03cad64` |
| `gateway.rs` | `a28c236903aba45aa4fb1c0f1735ce6563755909aa4128594b1be8f362f3bc20` |
| `session.rs` | `3c44a4cd33dc651fd714f3eea155c0f01c2687e4f020f32d4b9b898a531f4547` |
| `lib.rs` | `f57d52ded15f2db2ab949ca1edd641b678149dfb695f13ad14b3e95f7c8a3f7c` |

## 2. Commands and results `[RAN]`

All with `--offline`, `caffeinate -i`, and a private `CARGO_TARGET_DIR` (session scratchpad, `target-952`).

| Command | Before | After |
|---|---|---|
| `cargo test -p chess-app --lib --features test-support` (**the evidence target**) | 50 passed, 0 failed | **84 passed, 0 failed** |
| `cargo fmt -p chess-app --check` | HEAD sources clean | exit 0 |
| `cargo clippy -p chess-app --lib --features test-support --profile test` | 13 errors | 13 errors, same message and file set; none in `analysis/` |
| `cargo build -p chess-app` (**normal target, fails**) | 35 errors, all `dead_code` | 77 errors, all `dead_code` |
| `cargo clippy -p chess-app --lib --features test-support` | 44 errors (35 `dead_code`) | 86 errors (77 `dead_code`); the 9 others unchanged |
| `cargo test -p chess-app --no-run` (no features) | fails | fails: the library `dead_code` errors; the lib-test unit also reports `FakeEngine` unresolved at `session.rs` and `setup.rs` test code, both present at HEAD |

**The normal `chess-app` target fails on `dead_code` (`chess-a0r.3.12.11`) and stays so until Core wiring (`.3.12.6`).** The 42 added errors are the unwired worker: `analysis/worker.rs` 32, `analysis/flags.rs` 7, `session.rs` 3, `gateway.rs` 1. The 13 and 9 clippy errors are earlier debt, not fixed here.

**Test timing defect found and fixed during this task.** A first repeat run of the 84 tests showed intermittent failures in two retry tests: the test moved the injected clock while a Store or context read was still outstanding. The harness now waits for reads too. Worker code was not changed for this. After the fix the test binary was run 60 times in a row: 0 failures. The final `cargo test` run (84 passed) was made after the concurrent `chess-store` edits visible in the tree at that time.

## 3. Verification cases (worker handle only)

| Case | Tests (`analysis::` prefix omitted) | Result and limit |
|---|---|---|
| UT-APP-07 (worker part) | `flags::ut_app_07_*`, `worker::ut_app_07_*` | pass: thresholds 49/50/99/100/299/300, both movers; stored White-point-of-view rows over six plies incl. mate gained and continued |
| UT-APP-51 | `flags::ut_app_51_mate_score_vectors_m1_to_m17` | pass: all 17 vectors, value or empty and flag |
| UT-APP-41 (handle half) | `ut_app_41_*` (2) | pass |
| UT-APP-42 (handle half) | `ut_app_42_*`, `dropping_the_handle_*` | pass; join shown by the Store seam and gateway reference counts returning to 1 |
| UT-APP-43 (handle half) | `ut_app_43_*` (3) | pass; reclaim with the Store's injected wall clock; former owner's heartbeat, complete and fail answer `NotOwner` |
| UT-APP-44 | `ut_app_44_*` | pass: both movers, fresh and resumed with only the final ply missing |
| UT-APP-45 | `ut_app_45_*` | pass: both movers; centipawn and mate score before the stalemating move |
| UT-APP-46 | `ut_app_46_*` | pass; the "missing required field" rows are made in memory from a good record, since Store constraints cannot hold them |
| UT-APP-47 | `ut_app_47_*` (4) | pass with injected worker time; `Busy` is injected at the crate-private Store seam. The wait is a hanging fake engine; a wait in the real arbiter queue longer than 2 s was not run |
| UT-APP-48 | `ut_app_48_*` | pass |
| UT-APP-49 | `ut_app_49_*` (4), `ut_app_47_a_write_in_backoff_*` | pass; delays 1, 2, 4, 8, 16, 30, 30 s. **C6 timing is provisional (`chess-a0r.3.154`)** |
| UT-APP-50 | `ut_app_50_*` (3), `ut_app_47_and_50_*`, `ut_app_43_a_row_already_sent_*` | pass; the terminal-only resume uses the real `EnginePool` with a `sh` UCI script and shows no `position` or `go` sent |
| CT-APP-12 (worker parts) | `ct_app_12_*` (3) | pass: resume after an injected task panic (not a process kill); yield and retry through the real `EnginePool` arbiter with the `sh` engine; no search for a game in progress |
| CT-APP-38 | `ct_app_38_*` | pass, production `Store` adapter and `TokioClock`, fake engine |
| Lease reclaim, injected clock | `ut_app_43_stop_during_a_ply_*`, `ct_app_12_a_killed_worker_*` | pass |
| Other | `a_busy_read_and_*`, `a_refused_row_*`, `a_temporarily_unavailable_context_*`, `an_engine_failure_*`, `only_busy_and_unavailable_*` | pass |

## 4. Findings, per condition (all stay open for `.3.95.3`)

| Finding | Condition | Evidence here | Still needed |
|---|---|---|---|
| `.3.148` terminal positions | C1 | UT-APP-44, 45, 50, 51; `chess-rules` decides, engine not called | review; CT-APP-37 (`.3.13`, Not Run); code comments of `.3.161` |
| `.3.149` imported games | C2 | UT-APP-46, CT-APP-38 | review |
| `.3.150` heartbeat | C3, ruling 1 | UT-APP-47 (2 s cadence, after each ply, retry at next tick, due beat before retry, `NotOwner`) | review; real lane wait not run |
| `.3.151` engine purpose | C4 | UT-APP-48, real-arbiter CT-APP-12 case | review |
| `.3.152` task split | C5 | handle half of UT-APP-41 to 43 | Core half and CT-APP-35/36 (`.3.12.6`), **not verified here** |
| `.3.153` owner checks | C7 | UT-APP-43, 50: no row after `NotOwner`, none after `stop` | review |

## 5. Choices made in the code (please check at review)

1. On `stop` the engine request is dropped at once and **no new Store write is sent at all** (the C7 recommended simplification). An active ply therefore does not "finish" after `stop`. The deadline only sets `StopReport.deadline_exceeded` and logs a warning.
2. An engine failure marks the job `failed` (DD-APP-13 allows this or retry); the Store requeues it at the next start.
3. A result with depth 0 (no `info` line) or `mate = 0` for a position that has legal moves is treated as an engine failure and not stored. The SDD does not say this.
4. `ContextError::Transient` (crate-private) was added so that a busy Store behind the gateway's context read is retried (C6) and does not fail the job.
5. After `NotOwner`, or if a job cannot be ended, the worker waits for the idle tick or a wake-up before it claims again.
6. C2 was put into `stored_game_context`, so the finished context for imported games also serves other gateway purposes that policy allows for a finished game (post-game analysis, what-if).
7. `WorkerClock` is a crate-private seam because the admitted tokio features do not include `test-util` (finding FIND-E2 of the engine tests).

## 6. Open points

- **Merge order (SA comment on `.3.95.2`, review ES2-04).** The proposed engine change "one start try" (`.3.163`, not approved) must not merge before a worker rule that retries a handshake timeout once before it marks a job failed. That rule is **not approved and not added**. Today the engine still makes two tries.
- **For `.3.12.6`.** Nothing calls `WorkerHandle::wake` yet; without it a new job waits up to the 5 s idle tick. A Store *read* dropped at `stop` (the worker's own, or the context read inside the gateway) runs on the blocking pool and can outlive `stop` by the length of that read; no write can. Whether "no worker can still use the Store" (IFP-APP-05) needs reads awaited is for review.
- The worker's writes still count against `chess-a0r.3.146` (C8); delay not measured.

## 7. Not run, not analyzed

Core half of UT-APP-41/42 and CT-APP-35/36; CT-APP-37; real Stockfish; a real process kill; heartbeat timing under a real busy database or a long real arbiter queue; the NFR-8 and RSK-APP-04 preemption measurements; workspace-wide tests; other crates; `cargo deny` / `npm audit`; coverage and mutation testing. No Mermaid in this file.

## 8. Dated note, 2026-12-05: correction to section 6 (FIND-AW-05, `chess-a0r.3.171`, G0)

**Correction.** Section 6 says a Store read dropped at `stop` can outlive it. That is out of date. The FIND-AW-01 patch (`chess-a0r.3.95.3.1`) drains a started read, including the gateway's context lookup, before the worker goes on, so `stop` does not return while such a read is pending. The other points in section 6 are not changed by this note. The verdict, its test limit (the real reader-pool block was not exercised) and the patch's gate status are in [review-app-analysis-worker.md](review-app-analysis-worker.md).

**Three cases added with the patch** `[OBS]`: the `ut_app_43_stop_drains_*` tests in `analysis/worker/tests.rs` (direct read, gateway context read, lost ownership).

| Run | Command | Result `[RAN]` |
|---|---|---|
| After the patch, as recorded in the review (2026-12-04) | `cargo test -p chess-app --lib --features test-support --offline` | 87 passed, 0 failed |
| Same record | the same command with filter `ut_app_43_stop_drains`, 40 times | 0 failing runs |
| 2026-12-05, current working tree, after adding the two tests below | `cargo test -p chess-app --lib --features test-support --offline` | 105 passed, 0 failed (the tree also holds other later work) |
| 2026-12-05 | `cargo fmt -p chess-app --check` | exit 0 |

**Tests added 2026-12-05 for FIND-AW-02 and FIND-AW-03** (`chess-a0r.3.95.3.2`, tests only): `the_production_adapter_requeues_a_persisted_failed_job_at_startup` and `a_permanent_read_error_is_not_retried_and_a_later_job_proceeds`. In a scratch copy, the first fails when the production adapter's requeue returns `Ok(0)` (review mutation M5), and the second fails when `read` retries every error (M6) `[RAN]`. Independent review of these tests is pending.
