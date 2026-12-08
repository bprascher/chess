# Independent review: `chess-app` Core lifecycle, partial work (`chess-a0r.3.12.6`)

Date: 2026-12-05. Reviewer: software-engineer, fresh session; wrote none of the code. Scope: `core.rs`, `core/tests.rs`, the `session.rs` and `analysis/worker.rs` changes, against DD-APP-01, SEQ-APP-07, IFP-APP-05 and SDD-chess-app 11.9. No product or test file in the repository was edited; probes and mutations ran in a scratch copy. This is not an approval. The G1 desk review is not requested or recorded.

## Verdict

- **G1 desk review:** the partial work is fit to be submitted, with the findings below attached. FIND-CLR-01 should be fixed first or listed as an open condition.
- **`chess-a0r.3.12.6`:** not complete (no public `Core`, no `ServerStopping`; see the step evidence, section 3).
- **`chess-a0r.3.152`:** can close. Its three items exist: the C5 desk check (11.9), the worker half (`.3.95.2` and review `.3.95.3` closed; their evidence not re-read), and the Core half of UT-APP-41/42 and CT-APP-35/36 at crate-private level `[RAN]`. `ServerStopping`, the public `Core` and the `dead_code` failure stay with `.3.12.6`, `.3.172` to `.3.175` and `.3.12.11`. The bead was not closed by this review.

## Completed moves and journal state

No loss found `[OBS]`. The actor appends to the journal before it replies and holds no unwritten move. In the changed shutdown arm, returning drops the writer without `close_final`, so the journal stays for the next resume; messages queued behind `Shutdown` get no acknowledgement. Only time not yet checkpointed could be lost. The arm looks unreachable today, because actors that leave an in-progress state also end `[INF]`.

## Findings

| ID | Severity | Finding |
|---|---|---|
| FIND-CLR-01 | Major | After a game finishes normally, `shutdown` reports `suspend_failed = true` and logs an error. The ended actor's handle stays in the registry map, so `SessionRegistry::shutdown` sends to it and gets `Closed`. `[RAN]` probe: start, resign, shutdown. The report is wrong and would hide a real suspension failure. The loop is older than this change; the new report field exposes it |
| FIND-CLR-02 | Medium | `Lifecycle::sessions` returns an `Arc<SessionRegistry>` that can outlive its admission. If it is kept, `shutdown` returns `Closed` with the Store still held `[RAN]`. By reading, it can also still create or resume sessions; one added during shutdown gets no `Suspend`, and a kept handle would make `actors.closed()` wait for ever `[INF]` |
| FIND-CLR-03 | Minor | The worker is told to stop only after all admitted commands have drained, so it may claim new jobs after admission closed, even past the deadline. IFP-APP-05 asks it to stop claiming at shutdown `[OBS]` |
| FIND-CLR-04 | Minor | If a `Shutdown` message cannot be sent (`MailboxFull`, 2 s), that actor is never told to end; `closed()` then waits while any other handle clone lives `[INF]` |
| FIND-CLR-05 | Minor | If the shutdown task panics, the caller gets a default report, which reads as clean, and the phase stays `ShuttingDown` `[INF]` |
| FIND-CLR-06 | Minor | The reopen after a restore (`recovery.rs`, older code) builds new `StoreOptions` with only the process identity, so other `Host::store_options` settings, such as the clock, are dropped `[OBS]` |
| FIND-CLR-07 | Minor | Test gaps shown by mutation, below. Nothing proves that registry shutdown waits for actors, that a shutdown during a recovery command is not overwritten by `Ready`, or that a dropped caller cannot cut a recovery command. No test covers a finished game's `suspend_failed` or a failing suspension |

## Evidence `[RAN]` 2026-12-05, own target directory, `--offline`

- `cargo test -p chess-app --lib --features test-support`: 100 passed, 0 failed (one run).
- Two probe tests (scratch copy): `suspend_failed=true` after a resigned game; `store_held=true`, `phase=Closed` with a kept registry.
- Mutations, run against `core::tests` and `session::` tests:

| Mutation | Result |
|---|---|
| M1 remove the wait for actors | Survived |
| M2 no wake when a game finishes | Killed (CT-APP-36 test) |
| M3 shutdown arm continues instead of ending | Survived |
| M4 no admission drain | Killed (UT-APP-42 test) |
| M5 pool shutdown before worker join | Killed (UT-APP-42, FIND-AW-04 tests) |
| M6 no phase re-check after taking admission | Survived |
| M7 `publish_ready` overrides any phase | Survived |
| M8 recovery command runs on the caller's task | Survived |

Not run: clippy, fmt, the normal target (author's results not re-checked), other crates, coverage, security scans. CT-APP-36 exercises the cancel branch only; the case allows either branch.

## G1 desk review decision (2026-12-05, system-architect)

Authority: Brian Prascher, reply "A", 2026-12-05 (comment on `chess-a0r.3.12.6`). The reviewer wrote none of the code. Method: source reading only; no build or test was run. The author's result (lib tests 103 passed, 0 failed; evidence section 8) was not re-run.

**Decision: APPROVED WITH CONDITIONS**, for the partial Core lifecycle work only: `core.rs`, `core/tests.rs`, the `session.rs` and `analysis/worker.rs` changes and `mod core;`.

**Classification: G1 confirmed** `[OBS]`. The work is inside `chess-app`; the new types are crate-private; `git diff` shows no manifest change; no dependency edge, section 5.7 contract, stored format or public signature changes. `SessionRegistry::shutdown` keeps its signature and now also waits for the actors to end. The `gateway.rs` changes are not part of this decision.

**Fixes checked** `[OBS]`:

- FIND-CLR-01: sound. `Closed` is ignored only when the actor's last snapshot is finished. The snapshot is published only after `persist_step` succeeds, so an unfinished game or a failed write is still reported.
- FIND-CLR-03: sound. The worker is asked to stop before the admission drain, the `parts` lock is released before the drain, and the join stays in `stop`. If a recovery command holds `parts`, the request waits for it, then reaches the new worker; that worker may claim in between `[INF]`.
- M1 test: it stands in for an actor with a receiver and fails if the wait is removed (author's mutation run, not repeated).

**Open conditions.** None blocks this partial work, because no production code reaches it.

| # | Condition | Due |
|---|---|---|
| C1 | FIND-CLR-02 (`chess-a0r.3.176`, Medium): the session registry must not outlive its admission | Before any public or dispatcher caller of `sessions` |
| C2 | FIND-CLR-04 (`.3.177`): registry shutdown must not wait for ever after an unsent `Shutdown`; reconcile with CR-53 (C7) | Before `.3.12.6` is accepted |
| C3 | FIND-CLR-05 (`.3.178`): a panicked shutdown task must not read as clean. Same rule for a second `shutdown` call, which returns a default report even if the first reported a failure `[OBS]` | Before `.3.12.6` is accepted |
| C4 | FIND-CLR-06 (`.3.179`): reopen after restore keeps the host's store options | Before production wiring |
| C5 | FIND-CLR-07 remainder (`.3.180`): tests for M3, M6, M7, M8 and a failing suspension | Before `.3.12.6` is accepted |
| C6 | Evidence section 4, questions 1 to 4 (types and `EngineFactory` conflict, state after a failed start following recovery, roster race, roster error mapping) get design text; an interface change is G2 (Brian Prascher) | Before the public `Core` is built |

**Not accepted.** `chess-a0r.3.12.6` is not complete: no public `Core`, no `ServerStopping`, and the normal `chess-app` build fails on `dead_code` (`.3.12.11`, `.3.12.14`). This decision waives no quality gate and approves nothing else.

**`chess-a0r.3.152`:** its acceptance evidence exists at crate-private level and needs no further work of its own. It depends on `.3.12.6`, so it closes when that dependency allows. It was not closed or forced.

## Independent recheck of the private App slice, 2026-12-06

**Scope.** `0ce8950` in `crates/chess-app`, retained byte for byte at `ac10bb6`. The reviewer wrote none of this slice. The changes fit the existing G1 scope because they are crate-private and the diff touches no public exports, manifests, dependency edges, wire types or stored format. This review supplies evidence for the architect's desk disposition.

| Area | Evidence and disposition |
|---|---|
| FIND-CLR-02 / `.3.176` | [OBS] `SessionAdmission` owns the registry Arc before the admission guard in field order and lends only a reference tied to the guard. The registry provides no clone of itself. Shutdown holds the admission write lock through teardown after signalling the worker to stop. Ordinary admission checks phase both before and after taking the read lock. The focused test holds registry admission until shutdown reaches `ShuttingDown`, checks refusal and Store retention, then drops it and checks `Closed` and Store release. [Admission](../../crates/chess-app/src/core.rs#L125), [phase checks](../../crates/chess-app/src/core.rs#L247), [teardown](../../crates/chess-app/src/core.rs#L324), [test](../../crates/chess-app/src/core/tests.rs#L578) |
| FIND-CLR-06 / `.3.179` | [OBS] The lifecycle forwards the complete Host options. Recovery restores in its captured directory, sets only `options.data_dir` to that directory, and passes the options to Store open before startup. The Core test proves that the reopened Store retains the Host clock. Path pinning here means preserving the selected `DataDir` value. [Initial open](../../crates/chess-app/src/core.rs#L212), [restore caller](../../crates/chess-app/src/core.rs#L297), [options handoff](../../crates/chess-app/src/recovery.rs#L67), [clock test](../../crates/chess-app/src/core/tests.rs#L570) |
| Private `LegalMoves` | [OBS] The spawned query admits as ordinary and holds the guard through dispatch. Validated FEN produces one UCI and canonical SAN pair per generated move. An unexpected SAN lookup failure returns an internal correlation key for the whole reply, with no partial list. Invalid FEN and recovery/shutdown refusals stay distinct. The regression covers the standard position, invalid FEN, absence of engine calls, missing Store, and distinct refusal during and after shutdown. [Dispatcher](../../crates/chess-app/src/protocol.rs#L39), [move mapping](../../crates/chess-app/src/protocol.rs#L79), [test](../../crates/chess-app/src/core/tests.rs#L417) |

The narrow CLR-02 and CLR-06 code corrections meet their stated intent. The registry test proves Store release through the admission boundary. A cloned `SessionHandle` can retain a mailbox sender and a snapshot receiver, so future dispatcher routes still need to keep actor commands behind admission and await completion. The private query exposes no such handle. The existing unsent-shutdown path remains tracked under `.3.177`. [Session handle](../../crates/chess-app/src/session.rs#L95), [registry shutdown](../../crates/chess-app/src/session.rs#L273)

**App acceptance remains open.** `.3.182` still needs the remaining Part A routes, catalogue mapping, `execute`, subscriptions and event stream. The transient shutdown refusal remains private while its public projection is unresolved. `.3.12.6` still needs the public and production Core, diagnostic startup wiring, `ServerStopping` publication and the remaining lifecycle conditions `.3.177`, `.3.178` and `.3.180`. `.3.183` remains downstream. Both recovery handlers still return early if startup fails after recovery instead of implementing the approved close-and-reopen path. Current private engine shutdown is separate from the factory-owned handle specified in §11.10.3. [Recovery and shutdown](../../crates/chess-app/src/core.rs#L277), [App design](../design/SDD-chess-app.md#11103-factory-supplied-shutdown-handle-for-coreopen-cr-59-2026-12-05)

### Build and test evidence

- [RAN] `cargo test --offline --locked -p chess-app --lib --features test-support core::tests` passed 18 tests. The full supported library profile, with the same command and no filter, passed 108 tests.
- [RAN] `cargo test --offline --locked -p chess-app --lib --features test-support review_probe` passed two expanded tests in an archived copy of `ac10bb6`. The restore probe supplied a different directory and custom clock, checked that only the captured restore directory was used, and observed the custom clock on reopen. The query probe checked `e1g1` / `O-O`, `a7a8q` / `a8=Q+`, and an empty move list for checkmate, along with the existing admission tests.
- [RAN] `cargo build --offline --locked -p chess-app --message-format=json` exited 101 on 109 `dead_code` diagnostics under the workspace lint policy. The earlier `2f7d360` JSON log contains 99, with 2 fewer in Core and zero in the new private protocol module. No new warning suppression was used.
- [RAN] `git diff --check 0ce8950^ 0ce8950 -- crates/chess-app` passed. `git diff 0ce8950 HEAD -- crates/chess-app` was empty.

| App module | Current errors | Baseline errors |
|---|---:|---:|
| `analysis/flags.rs` | 7 | 7 |
| `analysis/worker.rs` | 32 | 32 |
| `convert.rs` | 2 | 2 |
| `core.rs` | 25 | 23 |
| `gateway.rs` | 27 | 27 |
| `protocol.rs` | 8 | 0 |
| `recovery.rs` | 1 | 1 |
| `session.rs` | 7 | 7 |

**Limits.** This recheck covers the private slice and its relevant tests. Clippy, full workspace CI, transport tests, public protocol mapping and the §11.10.3 factory-handle implementation are outside this evidence. CERT-informed review covered lifetime, error propagation and external contract scope.
