# CR-54 verification trace

**Artifact:** CR54-SE-RVTM-01 · **Version:** 0.4 · **Date:** 2026-12-03 · **Owner / stance:** Systems Engineer. Results recorded in Reviewer stance on code the author of this version did not write; the V54 case text comes from the Systems Engineer role (redline v0.3), so it is not independent of the role.
**Status:** Applied under CR-54, local baseline B16. Results recorded for `chess-a0r.3.114.7`. This version has not been independently reviewed. It passes no gate, closes no finding and accepts no risk.
**Source:** `.pm/CR-54-requirement-redline.md` v0.3 (sections 3, 4.1, 5.2); `.pm/CR-54-design-delta.md` v0.2 (sections 6, 10); code review `chess-a0r.3.114.6` (bead comment, 2026-12-03); document review `.pm/CR-54-document-review.md`.

**Scope:** DAT-8 (as restated), DAT-7 (U1 ruling A), ASM-SCOPE-1, and the c-c draw correction (D-159) that corrects finding `chess-a0r.3.96`.

## Acceptance and later dispositions (added 2026-12-03, version 0.4)

Added by the system architect. Brian Prascher's reply of 2026-12-03, relayed, verbatim in decision `chess-a0r.3.138`. It changes no result below. Statements further down that `chess-a0r.3.96` stays open, or that nothing is accepted, are history as of version 0.3.

- "1. Yes, I accept the corrected work at gate chess-26s", with the offline gate still red. No retroactive approval of the original GATE-115 implementation.
- "2. Carry as open work": V54-03 and V54-05 stay **Not Run**. They are not passed or waived. The V54-06 App message is also still Not Run, and DAT-8 is not verified in full.
- "3. Yes": close `chess-a0r.3.96`. It is closed.
- "4. Yes, amend them": the restore wording (`.3.135`) is narrowed by dated amendment in architecture §11.4.24, store SDD note 36 and app SDD 11.6.

## Configuration verified

Branch `wip/phase3-checkpoint-2026-12-02`, uncommitted changes against `b01458c`; rustc 1.99.1; this Mac only. The SHA-1 values below were recorded with the review runs and matched the working tree on 2026-12-03 `[RAN shasum]`.

| File under `crates/` | SHA-1 (first 12) |
|---|---|
| `chess-domain/src/policy.rs` | `5ea29656a931` |
| `chess-domain/tests/policy.rs` | `311fd4a999a6` |
| `chess-store/src/datadir.rs` | `bfbcc719619c` |
| `chess-store/src/fault.rs` | `bac454706344` |
| `chess-store/src/store/fresh.rs` | `7ea0f7854b1d` |
| `chess-store/tests/campaign.rs` | `e14dbb2ee5a7` |
| `chess-store/tests/create_fresh_interrupt.rs` | `230cec871d2c` |

## Evidence

| Ref | Evidence | Source |
|---|---|---|
| E1 | Full `cargo test -p chess-domain`, warnings denied: 234 passed, 0 failed | Reviewer run; log totals re-counted by the Systems Engineer |
| E2 | Full `cargo test -p chess-store --features test-support --no-fail-fast`: 776 passed, 9 failed, 0 ignored. Includes `create_fresh` 8/8, `create_fresh_interrupt` 7/7, `campaign` 3/3, `first_launch` 6/6, `nf4_refusal` 14/14 | Reviewer run; log totals re-counted |
| E3 | Scratch probes (not in the repository): 22 boundaries of a real lost store, `chess.db` absent and empty: data preserved, retry or open completes, import from the archived backup works; restore refused with no change at the 18 where `store.id` had moved and succeeds at the 4 where nothing had moved. Sync positions match D-158. Schemaless database with live WAL frames: WAL archived intact | Reviewer; probe log read |
| E4 | Scratch copy of the same sources with two added tests: (i) process kill at every boundary, schemaless `chess.db`, every fixture; (ii) real-restore fixture, `chess.db` absent, empty and schemaless: every state with `store.id` moved and a marking item left refuses restore unchanged, refuses open unchanged, and after the retry imports from an archived backup. Result: 3 passed, 0 failed (one is a repository test the filter also matched). 158 schemaless kill states passed. Real-restore fixture: 9 split states for each of the three database states, import worked in all 27 | Systems Engineer run, 2026-12-03 |
| E5 | Inspection of every root name `chess-store` writes (outside test modules) against `candidates`, `is_provenance_name` and `has_traces_of_a_store` | Systems Engineer, 2026-12-03 |
| E6 | `cargo fmt --all -- --check` exit 0. `cargo build -p chess-app --all-targets --locked --offline`, warnings denied: exit 101; the library has 35 dead-code errors | Systems Engineer, 2026-12-03 |

Copies of the logs and scratch tests are in `.pm/evidence-CR-54/` (uncommitted).

## Trace rows

| Requirement | Parent / source | Allocation | Verification | Status |
|---|---|---|---|---|
| DAT-8 (with (a) and (b)) | DAT-5; `chess-a0r.3.81.8`; CR-54 s3.3; FND-CR54-R04 | Architecture 10.1 DAT-8 row; F-6.7, F-6.5; D-158; `chess-store` set-aside and open; App recovery presentation; UC-26 | V54-01 to V54-04, V54-06 | **Not verified in full.** Pass: V54-01, -02, -04 (one recorded exception), -06 (Store clauses). Not Run: V54-03 and the V54-06 message check |
| DAT-7 U1 bullet (A) | DAT-7; RULE-5; NFR-2; NFR-9; CR-54 s3.2; "3. A", relayed (`chess-a0r.3.120`) | F-6.3; App resume, `chess-store` journal | V54-05 | **Not Run.** Not built; no implementation task found |
| ASM-SCOPE-1 (ASM-12) | CR-54 s3.1; "1. Yes; ...", relayed (`chess-a0r.3.119`) | Release gate checklist | Inspection | Confirmation recorded: Pass (relayed words in `docs/requirements.md`; other Macs, copied build trees and custom data directories not checked). Expiry check at each release gate: Not Run. TBC-12 open |
| PLY-5, D-159 (c-c draw reply and replay) | GATE-115 addendum; `chess-a0r.3.12.32`; G2 relayed (`chess-a0r.3.125`) | `chess-domain` `Policy::check`, `Game::replay`; DD-DOM-004 | UT-DOM-131, UT-DOM-132, delta 10 items 1 to 3 | **Pass** at `chess-domain` level (E1). No App-level result: `ut_app_05` cannot run while `chess-app` does not compile |

## Verification cases

V54 IDs are **provisional**: no project-wide test ID catalog has been identified (CR-49 trace). The verification owner (Systems Engineer) registers permanent IDs. The case text below is unchanged from version 0.2; no criterion was altered after the runs.

| ID | Case and success criterion (as in the DAT-7 bullet) |
|---|---|
| V54-05 | I: a journal with a valid prefix, one rejected record and a later valid record, once with the store behind and once with the store already holding all records: the game resumes with exactly the prefix moves and their last recorded clocks; the user is told how many moves were recovered; the original bytes are unchanged and retrievable; no rejected or later record is in the resumed game or in the stored moves of that game; a second resume gives the same result. I: rejection before any readable game, in both journal and store: the void offer appears (existing DAT-7 case). |

### DAT-8 cases

`pre-restore` copies count as a provenance kind (item 6, G2 at `chess-ama`).

| ID | Method / level | Setup | Success criterion (all must hold) |
|---|---|---|---|
| V54-01 | T / Store component (DAT-8 main sentence, (a), (b); D-158) | Lost-store fixtures holding every kind of item the set-aside moves, each provenance kind alone and all together, with `chess.db` (a) absent and (b) empty or schemaless and readable. One fixture is produced by a **real restore**, so that `chess.db.pre-restore-*` copies exist; one holds a `chess.db.bak` file without `-v`, `chess.db.restoring` sidecars and an unnamed `chess.db.old`. The `pre-restore` copies count as a provenance kind (2026-12-02: settled, item 6, G2 at `chess-ama`). Interrupt by injected error and by process kill after archive reservation, after each rename and at each sync; then call `Store::open` before any retry | While any marking item remains: no initialized store is returned (the result is the missing-store report; in hot-journal fixtures another refusal is allowed until verified), no store data is created or changed and no new identity is written. Where none remains: open may complete first launch and the new `store.id` differs from the old one. In every case every file holding earlier data is present with identical bytes in the data directory or an archive. Excluded from manifests: scratch files of stopped processes (`.store.id.tmp-*`, delta OP-W2-3) and the empty database being built |
| V54-02 | T / Store component (DAT-8 (a), (b)) | From each V54-01 state that does not yet open, retry the set-aside, including the real-restore fixture; also interrupt one retry and retry again | Retry completes first launch; a path and byte manifest shows nothing holding earlier data deleted, overwritten or changed; items may be split across `missing-<date>` folders; new identity differs |
| V54-03 | T / Store and App integration | Representative partial states for (a) and (b), opened through the App | The App presents no successful first launch while the Store reports a missing store, offers the recovery path, and its text does not point only to the latest archive. **Blocked until App startup and recovery exist** (`chess-a0r.3.12.6`); not in the CR-54 task list |
| V54-04 | I and A / design | Compare the set-aside move list and order with the items the open classifies as marking a lost store, and with **every `chess.db*` name the crate writes** | Every marking item and every file holding earlier data that the product writes is moved; no state reachable between renames holds marking data yet opens as first launch, or opens with the old identity. Any difference is a finding |
| V54-06 | T / Store component (NFR-9; DAT-8 (b)) | On each V54-01 state with `store.id` moved and a marking item remaining: call restore from a valid backup path; attempt to obtain the opened store that import needs; then retry start fresh and import from the archived backup | Restore is refused and a path and byte manifest is unchanged (OP-W2-3 scratch excluded); no store handle is obtained, so import changes nothing; after the retry, import from the archived backup works. The App message is checked with V54-03 |

## Results

| Case | Result | Basis and limits |
|---|---|---|
| V54-01 | **Pass** | E2 (`create_fresh_interrupt.rs`): each provenance kind alone, all together and a real restore; injected error at every boundary with `chess.db` absent, empty and schemaless; process kill at every boundary with absent and empty. E4 (i) adds the schemaless kill, which the repository tests do not run. No hot-journal fixture was built, so that allowance was not used. The manifest compares files, not empty directories |
| V54-02 | **Pass** | E2: every state that did not open was retried to a completed first launch with a new identity and every earlier file archived byte for byte. The interrupted retry was run by injected error after renames only, on the all-kinds fixture, `chess.db` absent and empty (the case asks for one interrupted retry) |
| V54-03 | **Not Run** | Blocked: App startup and recovery do not exist (`chess-a0r.3.12.6`) and `chess-app` does not compile (E6) |
| V54-04 | **Pass, with one recorded exception** | E5: the crate writes `chess.db`, SQLite sidecars, `bak-v<N>`, `tmp-bak-v<N>`, `pre-import-*` (and its temp copy), `restoring`, `pre-restore-*`, `store.id`, `.store.id.tmp-*`, `journal/`, `backups/`. All but `chess.db` (kept, D-127) are in the move list; `.durability-probe-*` holds no earlier data. Order matches D-158 and E3 and E2 show no state between renames that opens wrongly. Exception: a zero-length `chess.db` beside a non-empty `-wal` is refused by `create_fresh` before any move, so that marking `-wal` is never moved (`chess-a0r.3.132`, pre-existing; the set-aside cannot create the state `[INF]`). Read against every possible input state instead of the move list, the first clause would fail |
| V54-05 | **Not Run** | DAT-7 ruling A is not built |
| V54-06 | **Pass** (Store clauses). App message: **Not Run** | E2: restore refused with an unchanged manifest on every interrupted state with `store.id` moved; open reports missing. Import after retry: the repository test covers one interruption point; E3 and E4 (ii) cover every boundary of the real-store fixtures. The synthetic fixtures hold no real backup, so there is nothing to import from them. The App message is **Not Run** |
| UT-DOM-131 | **Pass** | E1: `cc_cannot_respond_to_draw_but_hh_and_hc_responses_remain_available` |
| UT-DOM-132 | **Pass** | E1: `replay_rejects_c_c_draw_offer_fact_without_changing_replay_error_shape` (both offerers, one record applied). The test carries no UT-DOM-132 label |

### Design delta section 10

| Item | Check | Result |
|---|---|---|
| 1, 3 | Full domain tests; new and existing draw cases | Pass (E1). `ut_dom_020` and `df_08` pass |
| 2 | Independent table byte-identical to `b01458c` | Pass (SHA-1 `76dfd528`, both) `[RAN]` |
| 4 | Format and Clippy, both crates | Format Pass. Clippy: domain Pass; store **Fail** on all targets at `tests/journal_faults.rs:61` only (`chess-a0r.3.131`, pre-existing) |
| 5 to 8, 7a to 7c | Set-aside interruption, order, missed names, restore, import, kill of a first launch, sync errors | Pass (E2, E3), with the schemaless-kill and import coverage stated under V54-01 and V54-06 |
| 9 | Full store tests; offline gate | Store **Fail**: 9 failures, all tracked (`.3.84` 4, `.3.129` 4, `.3.130` 1). Offline gate: **not run end to end**; it cannot pass (below) |
| 10 | Re-review of `.3.81.6`, `.3.81.7` | Reviewer: acceptance appears met; neither is closed |
| 11 | CR-48 fixture | Not Run; outside this correction (`i82.4`) |
| 12 | Independent code and oracle review | Done: APPROVE, four Minor findings. That the oracle editor (`.114.8`) differs from the fix author is `[UNV]` from the tracker; the reviewer checked the oracle |

### Offline gate (`ci/check.sh`)

Red. It stops at its build step because `chess-app` does not compile with warnings denied (E6, `chess-a0r.3.12.11`; Brian: no suppression, `chess-a0r.3.121`). Behind that: the 9 store test failures and the Clippy error above. Not checked on this tree: the other crates' tests and Clippy, the crate-edge, ECO, `cargo deny` and `npm audit` steps.

## Open findings and gaps

| Item | Effect on this trace |
|---|---|
| `chess-a0r.22.15` (open risk, not accepted) | Reviewer reproduced two overlapping "start fresh" calls: the first moves the second's new `store.id` and `backups/` into its archive and the new database is left without `store.id`. Pre-existing order shows the same. No case here covers concurrency |
| `.3.132` | Zero-length `chess.db` with non-empty `-wal`: "start fresh" can never complete (NFR-9). Needs outside damage |
| `.3.133` | `create_fresh` moves files before the D-71 volume probe, against store SDD note 14 item (2). Nothing lost in the reproduction |
| `.3.134` | Tests do not detect a misplaced middle sync, an unsynced archive folder or early release of journal locks; a classification error moving nothing is untested. The reviewed code was correct on sync positions (E3) |
| `.3.135` | D-158, architecture 11.4.24, store note 36 and the App SDD 11.6 banner say restore is refused after an interruption. It succeeds when interrupted before `store.id` moves. V54-06 is already limited to states with `store.id` moved. The text needs a dated amendment; it was approved at G2 (item 7) in the broad form. *2026-12-03: amendment applied (`chess-a0r.3.138` item 4); the text is not independently reviewed* |
| DAT-7 ruling A | Required by DAT-7, not built, no task found; `UT-APP-30` / D-79 not reconciled. A store correction may be needed where the store already applied the journal `[UNV]` |
| `.3.81.8` | Not closed here. V54-01 and V54-02 are its stated evidence |
| NFR-2 | Power loss and other volumes: not verified, evidence missing, not waived. `.22.11`, `.22.12` open accepted risks, mitigation `.3.114.9` not done. `.22.13`, `.22.14` closed as not applicable, nothing verified |

Coverage, local only: DAT-8 has five cases (3 Pass, 1 Pass with exception, 1 Not Run, with the V54-06 message part also Not Run); DAT-7 ruling A has one (Not Run). No project-wide RVTM, orphan or ID uniqueness audit was done. A dated status note under the DAT-8 verification line in `docs/requirements.md` (2026-12-03) summarises these results; this trace holds the detail.

## Change log

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-12-02 | DAT-7 U1 ruling A and ASM-SCOPE-1 rows. |
| 0.2 | 2026-12-02 | DAT-8 row and cases V54-01 to V54-04 and V54-06 (provisional IDs); risk record status. |
| 0.3 | 2026-12-03 | Results, evidence, configuration, D-159 row, design delta checks, offline gate state and open findings (`chess-a0r.3.114.7`). Case text and criteria unchanged. |
| 0.4 | 2026-12-03 | Acceptance at `chess-26s`, closure of `chess-a0r.3.96`, V54-03 and V54-05 carried open, `.3.135` amendment (`chess-a0r.3.138`). No result, case or criterion changed. |
