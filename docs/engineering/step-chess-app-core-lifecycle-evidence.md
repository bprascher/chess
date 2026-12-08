# Step evidence: `chess-app` Core start-up, recovery and shutdown (`chess-a0r.3.12.6`)

Date: 2026-12-04. Author: software-engineer. Baseline B10. Branch `feat/phase3-burndown-2026-12-03`, uncommitted. Design: DD-APP-01, SEQ-APP-07, IFP-APP-05, SDD-chess-app section 11.9 (C5 to C8).

**Status: partial.** The life-cycle behaviour is built and tested behind a crate-private type. The public `Core` of IFP-APP-01 is not built (section 3). The bead stays open for independent review.

## 1. What changed

| File | Change |
|---|---|
| `crates/chess-app/src/core.rs` (new) | `Lifecycle<H: Host>`: open, phases, command admission, `CreateFreshStore`, `RestoreBackup`, first-launch roster, process heartbeat, worker start, shutdown |
| `crates/chess-app/src/core/tests.rs` (new) | 13 tests |
| `crates/chess-app/src/lib.rs` | `mod core;` (private) |
| `crates/chess-app/src/session.rs` | Registry waits until every actor has ended before `shutdown` returns; a finished game wakes the worker (also after a finalising resume); the shutdown arm now ends the actor when `Suspend` cannot be decided (it used to continue) |
| `crates/chess-app/src/analysis/worker.rs` | Added `WorkerHandle::wake_signal` (the signal behind `wake`) |

No new dependency, crate edge, stored format, protocol item, public item or public error variant. New error enums are crate-private (`Refused`, `LifecycleError`). No new lint suppression.

## 2. Behaviour

- **Start (SEQ-APP-07):** `Store::open` (backup, migration, journal replay are inside it), process heartbeat (10 s), first-launch roster, session registry, gateway, worker start, then `Ready`. The engine is not contacted (C6).
- **Roster condition:** "no computer Player stored", not `OpenReport::first_launch`, so a first launch that failed at the roster is completed on the next start.
- **Recovery:** `Missing` and `Corrupt` give `NeedsRecovery`; only the four recovery classes are admitted. A successful command re-runs the start steps and publishes `Ready` only after the worker acknowledgement. Every other open error gives no core.
- **Shutdown order:** phase `ShuttingDown` (admission closed); wait for admitted commands; tell the worker to stop (polled first), suspend sessions, join the worker and wait for the session actors; engine pool shutdown; stop the heartbeat and deregister; release the Store; `Closed`.
- **FIND-AW-04:** can be met as specified. The stop future is never put under a timeout. Shutdown and recovery run on their own tasks, so a caller that drops the future does not detach the join. The cost: `shutdown(deadline)` has no upper bound. Session suspension and engine pool shutdown have no deadline either.
- **Wake:** session finalisation signals the worker. `Lifecycle::job_queued` calls `WorkerHandle::wake` for jobs queued elsewhere; it has no production caller until import exists.

## 3. Not built, and why

| Item | Reason |
|---|---|
| Public `Core`, `open_default`, `open`, `build_info`, `session`, `state`, `resolve_data_dir`, `new_game_uuid` | `OpenError`, `StoreProblem`, `ConfigError` have no specified definition; `CoreConfig` timeouts are not listed; `FrontEndSession`, protocol types and `EventStream` do not exist (`futures` types would be a new dependency of this crate) |
| `ServerStopping` event | No protocol types or global bus. `Lifecycle::watch_phase` showing `ShuttingDown` is the hook for the dispatcher. **That part of the acceptance is not met** |
| `Seams`, production wiring (system clock, OS random source, engine location) | **Conflict:** `Seams.engine: Arc<dyn EngineFactory>` (IFP-APP-01 and the 2026-11-11 note: synchronous methods, no associated types, `AppEngine`) does not match the code, where `EngineFactory` has an associated type and an `async fn version` (C7, ruling 2) |
| Diagnostic log initialisation (DD-APP-16) | `diag.rs` does not exist |
| `PreviewDataImport`, `ApplyDataImport` | Admitted in recovery mode; no handler (`ImportExportService` absent), so the `ApplyDataImport` to `Ready` transition does not exist |
| `open_for_calibration` | DD-APP-20 not built |

## 4. Open questions

1. Who defines `OpenError`, `StoreProblem`, `CoreConfig`, `ConfigError`, and how is the `EngineFactory` conflict resolved? Architect text, then Brian if an interface changes.
2. A recovery command succeeds but the following start fails (roster or worker): the code stays in `NeedsRecovery`, although the store now exists, so a second `CreateFreshStore` gets `StoreExists`. The SDD does not say what state follows.
3. Two same-version processes on a first launch can both see an empty roster. `insert_computers` rejects a repeated `(seed, index)` or name, not a second roster with another seed, so the result may be 50 computers or a failed open. No atomic "insert if none" exists in the Store API. `[INF]`, not tested.
4. SDD says a roster failure is `StoreUnavailable`; the mapping waits for DD-APP-04.
5. `.95.2` note on Store reads dropped at stop: the amended worker drains its reads (FIND-AW-04). No change to IFP-APP-05 made here.

## 5. To reconcile when CR-53 lands (C7)

The CR-53 draft (`.pm/CR-53-timeout-architecture.md`) was only read at its section 8 table. Check against `core::stop` and `SessionRegistry::shutdown`: case A13 (sessions mid-grant must see the shutdown signal; a mailbox message alone may queue behind an attempt), total time against the 5 s server stop (RR-12), and the order and deadline of engine pool shutdown.

## 6. Verification `[RAN]` 2026-12-04, own target directory, `--offline`

| Command | Result |
|---|---|
| `cargo test -p chess-app --lib --features test-support` | 100 passed, 0 failed (repeated 4 times after the last behaviour change) |
| `cargo clippy -p chess-app --lib --profile=test --features test-support` | Fails. No finding in `core.rs`, `core/tests.rs` or `analysis/`. Findings in `gateway.rs` (3), `journal_codec.rs` (2), `setup.rs` (1), `session.rs` (7: collapsible `if`, 8 arguments, items after test module, two `u64::from`, two indexing); judged not from this change `[INF]` |
| `cargo fmt -p chess-app -- --check` | clean |
| `cargo build -p chess-app` | **Fails: 99 errors, dead_code** |
| `cargo test -p chess-app` | **Fails** the same way |

**`.3.12.11` and `.3.12.14`:** not resolved. The normal target still does not build. It failed before this change; `core.rs` adds its own never-used items, because nothing public reaches it. Only the public `Core` (section 3) can make this code reachable. The baseline error count was not recorded in full.

| Case | Test (`core::tests`) | Coverage |
|---|---|---|
| UT-APP-41 / CT-APP-35, Core half | `ct_app_35_ready_only_after...`, `ct_app_35_a_worker_that_cannot_become_ready...`, recovery test | Crate-private level |
| UT-APP-42, Core half | `ut_app_42_shutdown_closes_admission...` | Admission, drain, worker released before pool shutdown, Store released on return. No `ServerStopping` |
| CT-APP-36 | `ct_app_36_a_finished_game_wakes...` | Cancel branch and later reclaim. The "complete ply persisted" branch is covered only at the worker handle |
| C6 | `readiness_needs_no_engine` | |
| Start, roster | `first_launch_is_ready...` | |
| Recovery | `a_missing_store...`, `a_corrupt_store...` | |
| Blocked open | `another_build_version_gives_no_core` | `SchemaTooNew`, `BackupFailed` not run |
| Suspension | `shutdown_suspends_a_live_session_durably` | |
| FIND-AW-04 | two `fnd_aw_04_...` tests | |
| Wake | CT-APP-36 test, `a_queued_job_outside_a_session...` | |

Not run: a failing session suspension, a failing roster insert, the 10 s heartbeat refresh, concurrent first launch, a real engine, coverage, mutation testing, tests of other crates, security scans.

## 7. Gate

Proposed **G1** (inside `chess-app`; no edge, contract or format change): system-architect desk review **PENDING, not requested**. Questions 1 to 3 may need design text; any change to the approved interface is **G2 (Brian Prascher)**. Nothing here is approved.

## 8. Review fixes: FIND-CLR-01, FIND-CLR-03, mutation M1 (2026-12-05)

Changes, all inside `chess-app`; no public contract, error variant or dependency changed.

- **FIND-CLR-01:** `SessionRegistry::shutdown` no longer counts `Closed` from an actor whose game is finished. Any other failure, including `Closed` with an unfinished game, is still reported.
- **FIND-CLR-03:** the shutdown task asks the worker to stop claiming (`WorkerHandle::request_stop`, crate-private) before it drains admission. The join still happens in `stop`.
- **M1:** new test `session::tests::registry_shutdown_waits_for_every_actor_to_end`.

`[RAN]` `cargo test -p chess-app --lib --features test-support --offline`, own target directory:

| State | Result |
|---|---|
| Tests added, before the fixes | 101 passed, 2 failed (`fnd_clr_01_...`, `fnd_clr_03_...`) |
| After the fixes | 103 passed, 0 failed (two runs) |
| M1 applied (actor wait removed) | 102 passed, 1 failed (the M1 test) |
| M1 reverted | 103 passed, 0 failed |

`cargo fmt -p chess-app -- --check`: clean. Not run: clippy, the normal target, other crates, coverage, other mutations, security scans. These fixes have had no independent review. The G1 desk review is still **PENDING, not requested**.

The remaining findings (CLR-02, 04, 05, 06 and the rest of 07) are filed as beads under `chess-a0r.3`.

## 9. Shutdown failure and full-mailbox fixes, 2026-12-06

**Change disposition.** Continue the private Core slice under DD-APP-01, DD-APP-10, IFP-APP-05 and §11.9 C7. G1 desk review and fresh independent software review are pending. This proposal covers `.3.178`, `.3.177` and the corresponding failing-suspension case from `.3.180`. The public protocol, crate graph, stored format and worker deadline policy remain outside this slice.

- **FIND-CLR-05.** The initial phase transition starts one shutdown. Concurrent and later callers wait on the shared phase and read the same retained report. The supervisor publishes failure and closes the phase if the shutdown task fails. Engine pool shutdown is awaited in an isolated task so its failure can be reported while Core still joins its heartbeat, deregisters and releases the Store. Worker and session joins precede engine shutdown.
- **FIND-CLR-04.** The internal shutdown request waits for space in the existing FIFO mailbox. Once capacity returns, the same actor handler durably suspends and releases its journal and Store handles. Ordinary commands keep their send timeout. A stuck actor can still hold up orderly shutdown. IFP-APP-05 gives orderly completion precedence over the time estimate, and CR-53 §8 A13 and `.3.159` address the remaining availability behavior.
- **FIND-CLR-07.** The corresponding test injects a failure while the actor takes its shutdown timestamp. It checks the suspension failure report, release of the actor and Store, and recovery from the prior journal state. The other mutation gaps remain outside this slice.

| Verification | Result |
|---|---|
| CLR-05 before the correction, Core tests | 17 passed, 2 failed. An injected engine shutdown panic returned a clean default report. A second successful shutdown call lost the original worker result. |
| CLR-04 before the correction, mailbox-capacity test | 0 passed, 1 failed. The registry failed to return after mailbox capacity was released while a session handle remained live. |
| `cargo test --offline --locked -p chess-app --lib --features test-support shutdown` | 9 passed, including the mailbox-capacity case, normal teardown order, engine panic with concurrent callers, and failed suspension. |
| `cargo test --offline --locked -p chess-app --lib --features test-support` | 111 passed, including heartbeat join failure and the dropped shutdown caller case. |
| `cargo fmt -p chess-app -- --check` and scoped `git diff --check` | Passed. |

**Remaining work.** The mailbox test covers resumed progress after capacity returns. The 5 s estimate, stalled persistence, CR-53 §8 A13, and the remaining CLR-07 mutations were outside this run. The approved future recovery failure path in `.3.183` needs to account for the lifecycle invariant that a shutdown report is published before `Closed`. The normal App build and workspace CI were outside this recheck.
