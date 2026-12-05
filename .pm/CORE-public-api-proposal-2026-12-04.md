# Proposal: public `Core` API gaps (chess-a0r.3.12.6)

2026-12-04, system-architect, Architect stance. Proposal only: nothing approved, no code, no baselined document changed. Sources: step-chess-app-core-lifecycle-evidence.md, SDD-chess-app (IFP-APP-01/06, DD-APP-01/17, 4.12), `core.rs`, `gateway.rs`, store `insert_computers`. No build run for this proposal (permission denied); build facts are the evidence file's (99 dead_code errors).

## 1. Missing definitions and the smallest slice

### 1a. Definitions (G2: public interface IFP-APP-01)

| Type | Proposed definition |
|---|---|
| `CoreConfig` | `{data_dir: DataDirChoice, build_version: String, front_end: FrontEndKind}`. `FrontEndKind {Cli, Server, Desktop}` is **new and missing from the SDD**: `StoreOptions.process.kind` needs it. No timeout fields: 4.12 values stay constants |
| `OpenError` | `Blocked(BlockReason)`, `StoreUnavailable{cause}`, `Internal{id}`. `BlockReason {SchemaTooNew{db_version, app_version}, OtherVersionRunning{version, kind}, BackupFailed{cause}}`. No path, SQL or lower-crate type in any field |
| `StoreProblem` | `{Missing, Corrupt}`, mapped from the existing `RecoveryProblem` |
| `ConfigError` | `NoDataDir` (no flag, `CHESS_DATA_DIR` or `HOME`) |
| `CoreState` | `Ready`, `NeedsRecovery(StoreProblem)`, `Closed` (new, see 2) |
| `BuildInfo` | As IFP-APP-01. `protocol_version` constant arrives with the protocol module |
| `Trust`, `FrontEndSession`, `EventStream`, `ProtocolError` | Protocol work. `EventStream: futures::Stream` adds a dependency to this crate (G2) |

### 1b. `EngineFactory` conflict (G1: make code match the approved design)

The 2026-11-11 note (decided by Brian) already settles it: `dyn` factory, synchronous methods, `AppEngine` enum. Recommend: move the later `async fn version` off the factory to a crate-private async method on `AppEngine` (C7 ruling 2 asks only for a gateway accessor). Fake test factories adapt. Rejected: boxed future on the trait (breaks "synchronous methods"); associated type in public `Seams` (reverses a decision, G2). Not needed for `open_default`; needed before `Seams`/`Core::open` become public.

### 1c. Sequencing

A public `Core` with only `open_default`, `state`, `shutdown`, `build_info` makes the life cycle reachable, but session commands, setup and most gateway paths are reached only through `execute`/`query`. So **that slice alone is not expected to give a clean build** `[INF]`, not measured. The tracker also has `.3.14` (protocol) depending on `.3.13` (part B).

| Option | Content | Result | Estimate (low confidence) |
|---|---|---|---|
| A | Core types and life-cycle methods only | Partial; build stays red `[INF]` | 3-4 h |
| **B (recommended)** | A, plus split `.3.14`: **`.3.14a`** before part B = `protocol` Command/Reply/Query/Event/ProtocolError for part A items only, `FrontEndSession::execute/query/subscribe*`, dispatcher, `EventStream`; **`.3.14b`** after part B = ts-rs, FF-1, part B items | Best chance of a green normal build without suppressions or extra exports. Items used only by part B (e.g. `Calibration`, on-demand analysis purposes) may still be dead | 14-22 h for A + 14a; first 1 h: list the 99 errors by which slice reaches them |
| C | Accept a red normal build until `.3.13` and `.3.14` finish; verify with the test profile | No rework; G-4 and `.3.12.11` stay open | 0 h now |

Waits for `.3.14b`: ts-rs, FF-1, wire frames not needed in process. Waits for `.3.13`: import/export (including `ApplyDataImport` to Ready), `open_for_calibration`, computer player services. Can wait separately: `Seams`, `Core::open`, `test_support`. DD-APP-16 log is first in the start order but `diag.rs` is absent: a public `open_default` without it is a recorded deviation, not complete.

If `.3.14a` leaves errors that only part B can clear, report them and take C for the remainder. Do not add `allow` or widen `pub`. The existing `#[allow(dead_code)]` on `EnginePurpose` (gateway.rs) should be removed or given a written reason.

## 2. Recovery succeeds, following start fails (G2: adds a public state; behaviour text alone would be G1)

Today: stays `NeedsRecovery` although the store exists; a second `CreateFreshStore` returns `StoreExists`.

| Option | Assessment |
|---|---|
| **A (recommended)** Close the core: command returns `StoreUnavailable{cause}` ("close and reopen"), state `Closed`, later commands refused. Next `open_default` runs the normal start; the roster step completes itself | Smallest; same as a first-launch roster failure. Cost: the GUI/server must reopen or restart |
| B New state `StartFailed` with a `RetryStart` command | Retry in place; new protocol command and state |
| C Stay in `NeedsRecovery`; a repeated recovery command only retries the start | State and problem become false; a repeated `RestoreBackup` could be silently ignored |

A holds for both recovery commands. The set-aside report is lost on this path unless logged: log it. Add one test (failing roster insert after recovery). 2-3 h.

## 3. Two processes create the roster at first launch (G2: Store API, two crates)

Check (`roster_indexes`) and insert are separate; the insert transaction rejects only a repeated `(seed, index)` or name. Two seeds can give 50 computers, or one open fails. `[INF]` from code reading, not run.

| Option | Assessment |
|---|---|
| **A (recommended)** Store method `insert_roster_if_none(batch)`: in one `BEGIN IMMEDIATE` transaction, insert only when no computer Player exists; returns whether it inserted. Core uses it | Race-free, no format change; loser's open succeeds. 3-4 h with a two-handle test |
| B Catch `NameTaken`/`RosterIndexTaken` and re-read | App only (G1), but misses the 50-player case: insufficient |
| C Startup lock file in the data directory | New shared-directory protocol (G2/G3); more to get wrong |
| D Accept and document | Permanent bad data in a user store |

Existing doubled rosters: none expected (not released) `[UNV]`.

## 4. Questions for Brian (nothing proceeds as approved without an answer)

1. Build order: may we do the basic app command layer now, before import/export and the other part B work, so the app crate can build normally? (Proposed: yes. If no: the normal build stays broken until both are done.)
2. If you repair or restore your game data and the app then fails to finish starting, is "show the error and ask you to reopen the app" acceptable? (Proposed: yes.)
3. If two copies of the app start for the very first time together, may we change the storage layer so only one set of 25 computer players is ever created? (Proposed: yes.)
4. May we write down the missing start-up settings and error types above as an amendment, including telling the core which front end (terminal, web, desktop) opened it, and add one standard async library if the event stream needs it? (Proposed: yes; the library is vetted first.)
