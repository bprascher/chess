# Independent review of atomic first-launch roster insertion

**2026-12-05 · Reviewer · `chess-a0r.3.184` · B20**

Reviewed `e8db13d` as merged at `2f7d360`. The scope is the Store transaction and its Core startup caller. Brian Prascher's confirmation in `chess-a0r.3.175` records the existing G2 decision for the atomic insertion. This report gives an engineering recommendation and records no gate decision.

**Recommendation.** The first-launch work meets the three issue acceptance criteria. Track the empty-input return value separately as a minor Store API finding.

## Acceptance evidence

| Criterion | Independent evidence |
|---|---|
| One `BEGIN IMMEDIATE` transaction inserts only when no computer Player exists | [OBS] The writer begins an immediate transaction before querying `player.kind = 'computer'`. With an existing computer Player it returns `false` without issuing insert statements. Otherwise it uses the existing batch SQL and commits only after all Player, profile and rating-point inserts succeed. Each Store open creates a writer on its own connection. The Store calls this implementation through one writer operation. The Core's earlier profile read only skips work when it already sees a roster. A caller that reaches the insertion step still goes through the atomic check and continues on `false`. [Store repository](../../crates/chess-store/src/repo/player.rs#L193-L271), [Store dispatch](../../crates/chess-store/src/store.rs#L148-L173), [Store API](../../crates/chess-store/src/store.rs#L260-L267), [Core startup](../../crates/chess-app/src/core.rs#L375-L412) |
| Two-handle race exercises the insertion | [OBS] CT-ST-094 opens two independent handles against the same database. It starts calls with different batches at a two-party barrier, checks one `true`, and checks only that caller's batch remains. It repeats the attempt 100 times. CT-APP-39 uses different seeds and a rendezvous after both Cores see an empty roster and before either submits its roster. Both Cores must reach `Ready`, and indices 0 through 24 must be present exactly once. [Store test](../../crates/chess-store/tests/players.rs#L560-L591), [Core rendezvous](../../crates/chess-app/src/core/tests.rs#L209-L218), [Core test](../../crates/chess-app/src/core/tests.rs#L250-L276) |
| No stored format change | [OBS] The commit changes ordinary SQL operations and a test failpoint. It touches no schema, migration, archive or journal format, or dependency files. The shared insert helper writes the same columns and rating rows as the previous `insert_computers`. [Store repository](../../crates/chess-store/src/repo/player.rs#L176-L271) |

The checkout's pinned `rusqlite` 0.41.1 source maps `TransactionBehavior::Immediate` to `BEGIN IMMEDIATE` and sets rollback on drop. Early errors and the no-op branch therefore leave no pending successful writes. On a write-lock timeout the error propagates through the normal startup error path. The transaction provides no separate retry policy. The Store tests check an existing human Player, a duplicate name mid-batch, a fault just before commit, and a successful retry with the same inputs after rollback. [Lock setup](../../crates/chess-store/src/open.rs#L32-L55), [Core error path](../../crates/chess-app/src/core.rs#L354-L371), [Store tests](../../crates/chess-store/tests/players.rs#L525-L558)

## Finding

**FIND-184-01 · Minor · An empty batch reports that it inserted a roster.** [OBS] On a Store with no computer Player, an empty `Vec` reaches a batch loop that performs no inserts, commits, and returns `true`. The SDD defines `true` as an insertion. The reviewed Core caller generates the 25-entry default roster, so it cannot take this path with a successful generator call. Resolve as a Store API boundary follow-up by defining the empty-input behavior and checking the documented result and unchanged database. [Store repository](../../crates/chess-store/src/repo/player.rs#L193-L223), [Store SDD](../design/SDD-chess-store.md#L1351), [Roster generator](../../crates/chess-domain/src/roster.rs#L526-L530)

## Independent checks

| Command | Result |
|---|---|
| `cargo test --offline --locked -p chess-store --features test-support --test players --test fault_injection` | [RAN] `fault_injection` 23 passed, `players` 29 passed, 0 failures. Both UT-ST-094 variants passed. CT-ST-094 passed its 100-iteration loop. |
| `cargo test --offline --locked -p chess-app --lib --features test-support core::tests` | [RAN] 16 passed, 0 failed, 90 filtered. CT-APP-39 passed once. Git showed the App and Store source clean at `2f7d360` after compilation. |
| `git diff --check e8db13d^ e8db13d` | [RAN] Exit 0. |

**Limits.** The exercise used the local macOS checkout with Rust and Cargo 1.99.1. The test feature enables the rollback fault path. UT-APP-52 and UT-APP-53, the rest of the App and Store suites, the full fault campaign, Clippy, and a normal build without `test-support` were outside this rerun. The handoff records the known normal-build limitation under `chess-a0r.3.12.11`. The concurrency tests use two handles or Cores in one process, with SQLite writer connections sharing one file. They do not establish behavior for every process schedule or prolonged external write stall. The empty-batch finding comes from source inspection.

Reviewed against CERT-informed best practice (SWE-001 §6), with manual checks of transaction lifetime, error propagation, and parameterized SQL. No standards conformance claim.

## Independent corrective recheck, 2026-12-06

**Scope.** `ac10bb6`, including the regression from `0ce8950` and the correction from `e0aa58a`. Brian Prascher's G2 decision for the atomic roster is recorded in `chess-a0r.3.175`.

**FIND-184-01.** [OBS] The public Store method returns `Ok(false)` for an empty batch before it reads the clock or sends work to the writer. The regression covers an empty store and an existing roster, checks row counts for Players, profiles and rating history, and exercises the call while another connection holds the SQLite write lock. [Store API](../../crates/chess-store/src/store.rs#L260), [regression](../../crates/chess-store/tests/players.rs#L526)

[OBS] The sole production caller supplies 25 computer Players on successful generation. For nonempty input, the repository begins the immediate transaction before checking for computer Players and commits after the whole batch succeeds. The migration and dependency files are identical across the reviewed changes. [Core startup](../../crates/chess-app/src/core.rs#L423), [roster generator](../../crates/chess-domain/src/roster.rs#L526), [Store repository](../../crates/chess-store/src/repo/player.rs#L193)

| Check | Result |
|---|---|
| `cargo test --offline --locked -p chess-store --features test-support --test players --test fault_injection` | [RAN] Players 30 passed and fault injection 23 passed. FIND-184-01, both UT-ST-094 cases, and the 100-iteration CT-ST-094 passed. |
| `cargo test --offline --locked -p chess-app --lib --features test-support core::tests` | [RAN] 18 passed, 90 filtered. CT-APP-39 passed and both Cores reached Ready with a single 25-Player roster. |
| `rustfmt --check --edition 2024 crates/chess-store/src/store.rs crates/chess-store/tests/players.rs` | [RAN] Passed. |
| `git diff --check e0aa58a^ e0aa58a -- crates/chess-store/src/store.rs` | [RAN] Passed. |

**Recommendation.** Record FIND-184-01 as fixed and close `chess-a0r.3.184.1` and `chess-a0r.3.184` on their acceptance evidence. The recheck found no remaining roster defect or new design decision.

**Limits.** The tests used separate SQLite connections in one process. The normal App build, full CI, Clippy, and separate-process schedules were outside this recheck. The prior review's CERT-informed scope applies here.
