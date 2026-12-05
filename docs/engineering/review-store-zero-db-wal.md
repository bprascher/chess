# Independent review of restore and start fresh with a leftover WAL

### [Review Board]

2026-12-04. Phase 3, `chess-store`. Independent desk review of `chess-a0r.3.143` (G1) and independent conformance review of ruling A on `chess-a0r.3.132` (G2), under the repository's SWE-001 engagement profile. The review covers a zero-length regular `chess.db` beside a non-empty write-ahead log (WAL). Scope includes recovery, interruptions, identity preservation, and the dated design amendments. Engineering recommendation only. The G1 decision is pending.

**Recommendation:** The implementation matches the recovery design for readable regular files on static inspection. Check the permission cases before the restore G1 decision and start-fresh closure. Correct the documentation overstatement and rerun the focused Store tests before closing the work. Keep the live-path symlink case as a separate finding. Confidence is high on source and design conformance for readable regular files and medium on execution until independent test results are attached.

## Findings

| Severity | Evidence and impact | Follow-up |
|---|---|---|
| Major, potential restore error-contract change | [OBS] `restore.rs:244–259,795–809` now branches on file metadata alone, before attempting an open. [INF] Given an empty regular file whose metadata is readable but whose contents cannot be opened for lack of access, the old live-path check could return `Unavailable` from SQLite while the new path proceeds with restore. As a backup source the same file now returns `Corrupt` instead of the old open error. See the `CannotOpen` and permission mappings in `error.rs:236–243`. The G1 premise is unchanged public error behavior, and T-5 to T-7 use readable inputs. | Confirm both outcomes on the product with effective permissions that deny opening the file. If confirmed, reconcile the G1 classification or preserve the existing refusal without using SQLite on the empty file. |
| Major, potential start-fresh refusal after moving files | [OBS] `fresh.rs:126–139` also tests metadata alone. The set-aside runs before the first-launch probe at `fresh.rs:29–37`. [INF] If the directory permits renames but reading the empty `chess.db` is denied, the new path can move the WAL and identity before first launch fails to open the retained file. The old zero-length-plus-WAL check refused before any move. The T-8 fixture called unreadable is malformed SQLite data (`create_fresh.rs:123–136`), so it cannot distinguish this permission case. | Check the file-permission case on the product. If confirmed, preserve the T-8 refusal before set-aside or reconcile the T-8 expectation with an explicit controlled decision. |
| Minor, documentation | [OBS] Store SDD §3.9.1 note 37(b) says "Restore never opens a zero-length database file." Architecture §11.4.24 and the release note use similarly broad phrasing. `restore.rs:244–261` skips the live-process check for a zero-length regular file using `symlink_metadata`; a symlink to such a file still takes the original path. The SDD and architecture disclose the exception later, leaving their summary broader than R1-04. | Make the summary specific to a regular `chess.db` at the live path. Retain the separate statement that backup-source verification follows a symlink and rejects an empty regular target before SQLite opens it. |
| Minor, residual behavior within the R1-04 exception | [INF] Restore can still delete a WAL when live `chess.db` is a symlink to an empty regular file. The unchanged live-process branch uses a SQLite connection and schema query. The local bundled SQLite source has Unix symlink resolution in `appendOnePathElement` and deletes the WAL when `pagerOpenWalIfPresent` sees zero pages. The outcome for the product's linked-target case is unverified. R1-04 explicitly keeps the previous live-process check for non-regular entries. | Track as a separate data-preservation finding and verify the supported filesystem behavior before deciding whether to change it. Keep R1-04 intact for this review. |
| Note, coverage | [OBS] T-2 process-kill coverage includes `Db::ZeroWal` with provenance. The bare fixture in `zero_db_wal_start_fresh.rs:166–224` uses injected errors only. The bare case has a distinct transition because moving its WAL alone removes the reason to report `Missing`. | Record the fixture limit with the results. T-2 includes kill and injected-error checks at each set-aside boundary in the provenance fixtures. |

## Restore acceptance and conditions

| Criterion | Desk review result |
|---|---|
| Failing tests first | Author evidence records seven failures on the old `restore.rs`, covering T-5 through T-7 and the interruption paths. The later case that passes live `chess.db` as its own backup has no recorded failing-first result. The red run was not repeated independently. |
| Keeps WAL bytes on success and failure | [OBS] `restore.rs:225–269` skips SQLite on the empty regular live file before reading `store.id` or verifying the source. `restore.rs:593–668` retains the established swap and aside-link behavior. T-5 compares the aside WAL byte for byte, and T-6 compares the tree on a bad backup, missing identity, and pre-swap errors. |
| Refuses a zero-length source | [OBS] `restore.rs:795–816` checks file kind and length before a SQLite open. T-7 checks `Corrupt` and preservation for direct, archived and linked empty source paths, plus the case where the source is live `chess.db`. |
| R1-01, restore ahead of ruling A | The author reports a green restore run before editing `fresh.rs`. Both edits are in the working tree. That sequence is author-reported. |
| R1-02, dated note 36 | [OBS] The dated amendment describes the earlier deletion on both failure and success and refers to note 37 for the fix. See the summary wording finding above. |
| R1-03, swap errors, process termination and retry | [OBS] `zero_db_wal_restore.rs:263–341` checks all three named failpoints for each WAL form. The error test compares the original tree and retries. The kill test identifies the actual stop point, checks byte-equal WAL at an old or aside name, verifies open still reports `Missing`, and retries successfully with the preserved WAL. |
| R1-04, regular-file scope | [OBS] `symlink_metadata` with `Metadata::is_file` restricts the new live-path bypass to regular files. Non-regular live entries retain prior handling. Backup-source verification uses `metadata` by design. |

## Start-fresh acceptance and trace

- [OBS] `fresh.rs:126–175` checks file kind, WAL size and current database length before returning early for ruling A. This path opens or copies neither input. `fresh.rs:42–75,107–119,270–289` retains the required durability probe, journal locks, D-158 move order and directory syncs. The existing candidate rule includes `chess.db-wal` and leaves `chess.db` for first launch.
- [OBS] `open.rs:446–459` continues to report `Missing` before SQLite probes the empty file when the WAL remains. The tests check that `Missing` persists when a provenance trace remains, and that once none remains the new store has a new identity. This is consistent with D-119, D-126, D-158, DAT-8 and the recovery intent of NFR-9. Store-level results establish no frontend-message behavior.
- [OBS] `zero_db_wal_start_fresh.rs:125–163` verifies T-1 for three WAL forms, with and without identity and extra data. `create_fresh_interrupt.rs:444–528,620–681,776–802` covers T-2 and T-3, including sync ordering. `create_fresh.rs:163–216` checks T-4 (`Busy` with original files intact). `zero_db_wal_start_fresh.rs:227–254` and `create_fresh.rs:123–150,219–264` cover T-8 refusals.
- [OBS] The dated D-119, D-126 and §11.4.24 notes, Store SDD notes 14, 27(a), 36 and 37, requirements Decision Log, and release notes agree on the regular-file recovery behavior and archive location. The Decision Log quotes Brian's ruling A as recorded in `chess-a0r.3.132`. Requirements statements and verification criteria need no amendment for the ruling. Update the recorded V54-04 exception when independent evidence is dispositioned. The CR-58 requirements changes are outside this review.

## Verification

[RAN] `git diff --check -- crates/chess-store docs/architecture.md docs/design/SDD-chess-store.md docs/requirements.md RELEASE_NOTES.md` returned 0. The engineer's evidence reports 802 passing Store tests before the final `fresh.rs` reorder and 281 passing targeted tests afterward. This review inspected source and assertions while another review held the Cargo slot. The results above do not represent an independent test run.

When the Cargo slot is available, rerun the focused cases on the current tree:

```sh
cargo test --offline --locked -p chess-store --features test-support --test zero_db_wal_restore --test zero_db_wal_start_fresh --test create_fresh --test create_fresh_interrupt --test nf4_refusal
```

For the final Store suite record, run `cargo test --offline --locked -p chess-store --features test-support --no-fail-fast`. Power loss, other volumes, Intel Macs, concurrent recovery commands, and live `chess.db` symlink behavior remain unverified by this review.

### Independent runtime follow-up on 2026-12-04

[RAN] A temporary Rust integration diagnostic linked the Store test build and ran two observations in isolated temporary directories. The fixture verified that mode `000` denies an ordinary file open. A direct SQLite read-only open using the original flags failed with `CannotOpen`. The current public APIs produced these results.

| Case | Observed result |
|---|---|
| Restore over unreadable regular zero-byte `chess.db` with a non-empty WAL and a usable backup | Restore succeeded after skipping the SQLite open. |
| Restore with unreadable regular zero-byte backup source | Restore returned `Corrupt`. |
| Start fresh with unreadable regular zero-byte `chess.db` and non-empty WAL | First launch returned `Unavailable`; the WAL was absent at its original name and preserved byte for byte in the archive. |
| Restore from a missing backup with a relative live `chess.db` symlink to an empty target and garbage WAL at the live alias name | Restore reported the missing backup and left the alias WAL present. Committed WAL frames and a sidecar located beside the resolved target were not exercised. |

The diagnostic source and output were retained under `/tmp/chess-phase3-permission-probe-2026-12-04.rs` and `/tmp/chess-phase3-permission-probe-2026-12-04.log`. Comparing the public API to the pre-change SQLite call confirms the two restore error shifts. Source inspection establishes that the old start-fresh path returned `StoreExists` before moving files. The full Store run was interrupted after 256 tests passed in the first three completed test binaries to release Cargo for the worker shutdown fix.

## Fresh independent review with execution, 2026-12-04

### [Reviewer]

By a software-engineer agent that wrote none of the code, tests or notes. Scope: `chess-a0r.3.143`, `.3.132`, `.3.143.1`, `.3.147`, working tree on `d2a1def`. This is a desk review and a recommendation. It records no G1 or gate approval.

**Verdict: APPROVE the four changes. Raise RV-1 with Brian: a pre-existing path, worse than the accepted `.3.143.2` limitation.**

#### Runs `[RAN]` (rustc/cargo as pinned, `--offline`, own target directories)

| Run | Result |
|---|---|
| `cargo test -p chess-store --features test-support --no-fail-fast`, current tree | exit 0, 53 result lines, 809 passed, 0 failed, 0 ignored. Checksums of `chess-store` and `chess-engine` unchanged across the runs |
| Four-crate clippy gate of `.3.147` with `RUSTFLAGS='-D warnings'`; clippy `chess-store` with `test-support`; fmt check (store, engine); `git diff --check -- crates docs RELEASE_NOTES.md` | all exit 0 |
| `cargo test -p chess-engine --test pool` | 12 passed |
| Scratch copy: `HEAD` `restore.rs` and `fresh.rs` against `zero_db_wal_restore` and `zero_db_wal_refusal` | restore: 8 failed, 1 passed (child entry), so the `chess.db`-as-backup case, not seen failing by the author, fails on old code. Refusal: 2 failed (both because the old code lost the `-wal`), 5 passed, which confirms the earlier refusal values |
| Scratch copy: ruling A branch of `fresh.rs` turned back into the old refusal | 8 failures across `zero_db_wal_start_fresh`, `create_fresh`, `create_fresh_interrupt`, matching the author's failing-first count |
| Scratch copy mutations: drop live readability check; drop backup readability check; `fresh.rs` open without write; live shortcut following symlinks; no live shortcut; no backup shortcut | all six detected (1, 1, 1, 1, 9, 2 failing tests) |
| Scratch probe: unreadable (`000`) non-empty `-wal` beside a readable empty `chess.db`, three WAL forms | start fresh and restore succeed with the `-wal` bytes kept; failed restore keeps it. Write-only (`200`) `chess.db`: restore refused, `-wal` kept |

#### Disposition

- **Permission findings above (both Major): fixed.** `require_readable` and the read-write open in `check_database` restore the earlier values, with nothing moved or deleted.
- **Readable regular-file case:** by source reading, no SQLite open reaches an empty regular live `chess.db` beside a non-empty `-wal` in restore or start fresh before the `-wal` is linked aside or moved; a backup argument that resolves to the same empty file is refused first. Tests agree.
- **R1-01 to R1-04:** met. R1-01 (build order) rests on the author's report.
- **Read-only (`400`) refusal in start fresh, against ruling A:** acceptable; recommend keeping it. Section 4 item 1 of the ruling accepts any regular zero-length `chess.db` beside a non-empty `-wal` and says "without copying or opening anything". As built there is a plain open (no SQLite, nothing read or written), and a read-only file is refused. No 3.4 condition speaks to permissions. Without the check the files move and first launch then fails (author's run; mutation above confirms the test depends on the write check). It narrows the literal G2 outcome, so Brian should be told. The user gets `StoreExists` and must fix the file mode.
- **`.3.143.1` gate class:** G1 is reasonable (inside `chess-store`, earlier error values). The read-only refusal limits a G2-ruled outcome; mention it when the user is asked.

#### Findings

| ID | Severity | Finding | Close by |
|---|---|---|---|
| RV-1 | Major, CONFIRMED `[RAN]`; pre-existing (`open.rs` differs from `HEAD` only in one visibility keyword `[OBS]`; `HEAD` not run) | **`Store::open` deletes the `-wal` beside the target** when live `chess.db` is a symlink to an empty file and no `chess.db-wal` sits beside the link. With no other trace, or `store.id` only: open **succeeds**, the target becomes a new 110592-byte store and the committed frames are gone. With a full directory (provenance traces): open answers `Missing` **after** deleting the target `-wal`, so a refusal destroys data. With any alias `-wal` (garbage, header, frames): `Missing`, target `-wal` kept. Worse than the accepted limitation: it needs only an app start, not a restore. Brian's "B" and the dated limitation notes cover restore only. This turns the author's `[INF]` into a result | Separate bead; Brian's ruling. A test that keeps the target `-wal` through `Store::open` |
| RV-2 | Minor, documentation | The limitation and ruling notes are accurate for what they state, but statements such as "`Store::open` still refuses with `Missing` and writes nothing" (D-126 note, §11.4.24, store SDD note 37(a)) and "Opening the app still reports the store as missing" (release note) do not hold for the symlink case of RV-1. D-119 note "does not open or copy it" is qualified only in §11.4.24 and note 37 (SQLite does not open it) | Dated note with the RV-1 disposition |
| RV-3 | Minor, `[RAN]` current tree; pre-existing `[INF]`, outside these beads | Read-only zero-length `chess.db` **without** a `-wal`: start fresh moves the traces into the archive, then returns `Unavailable{ReadOnly}`. Nothing is lost | Track or accept |

Other dated notes checked against code and runs: the permission outcomes (SDD dated note to 37, §11.4.24, release addition) and the accepted-limitation wording for restore are accurate. Evidence section 9 results (809/0) reproduce.

#### Closure recommendation

| Bead | Evidence supports closing? |
|---|---|
| `.3.143` | Yes on engineering evidence; the G1 desk review is still pending |
| `.3.143.1` | Yes, same condition; review it with `.3.143` |
| `.3.132` | Yes (G2 already passed); tell Brian about the read-only refusal; close after `.3.143` |
| `.3.147` | Yes (G0) |

Not verified: running as root, ACLs, macOS privacy denials, concurrent recovery commands, a SQLite lock held by another process on an empty `chess.db`, power loss, other volumes, Intel Macs, `chess-app`, `ci/check.sh`, tests without `test-support`, coverage, sanitizers, Mermaid. Probe source (scratch, temporary): the session scratchpad `keep/zz_review.rs`.

## Independent review of `chess-a0r.3.143.3` (symlinked empty database), 2026-12-04

### [Reviewer]

By a software-engineer agent that wrote none of the code, tests or notes. Scope: the fix of evidence section 10, working tree on `d2a1def`. No gate approval is given here; G2 was passed by Brian Prascher (bead).

**Verdict: PASS. Acceptance is met.** No code finding.

**Runs** `[RAN]` (`--offline`, own target directory, `--features test-support`): `chess-store` lib and `zero_db_wal_refusal`, `zero_db_wal_restore`, `zero_db_wal_start_fresh`, `open`, `first_launch`, `nf4_refusal`, `nf2_narrowed`, `restore`, `restore_faults`, `restore_kill`, `create_fresh`, `create_fresh_interrupt`, `lifecycle`: 14 targets, 380 passed, 0 failed. The author's full-suite 812/0 was not rerun. Mutations in a scratch copy, each caught by exactly one test of `zero_db_wal_refusal`: no refusal in `open.rs`; restore not following the link; no readability check on the linked target.

**Bare directory refused.** Within the approved wording. "The app never opens a link to an empty file with the database engine" has no exception for a directory without other data, and creating a new store through such a link would need that open. The choice was not put to Brian, so its effect should be told to him: a link to an empty file prepared before first launch is now refused as `Missing`, and without `store.id` neither restore nor start fresh helps; the link must be removed by hand. `Missing` as the error value is also the engineer's choice.

**Other link forms** `[RAN]`, scratch probe over bare, `store.id`-only and full directories, with and without a `-wal` beside the link, committed frames in `t.db-wal` beside the target:

| Link | Open | Restore | Start fresh |
|---|---|---|---|
| Chain of two links to an empty file | `Missing`, nothing changed | target directory unchanged; succeeds with `store.id`, `Corrupt` without | `StoreExists` |
| Dangling | `Missing`, nothing changed | target directory unchanged; succeeds with `store.id`, `Corrupt` without | `StoreExists` |
| Non-empty schemaless file | bare or `store.id` only: opens, target grows to a full store and its `-wal` is gone after close (ordinary SQLite recovery `[INF]`). Full: `Missing`, target `-wal` kept (a `-shm` appears) | target database and `-wal` same size (a `-shm` appears) | `StoreExists` |

The fix does not reach the dangling or non-empty cases (`is_link_to_empty_file` is false for both) `[OBS]`; `HEAD` was not run for comparison. The probe compared sizes and names beside the target, not bytes.

**Regular files:** no regression seen. In `open.rs` the new branch needs a symlink; in `restore.rs` following the link gives the same answer for a regular file.

**Notes:** dated corrections are present in D-119, D-126, architecture 11.4.24, store SDD (after notes 36 and 37), RELEASE_NOTES and the requirements Decision Log. Their "not independently reviewed" is now answered by this section.

**Not verified:** retargeting a link between the check and a later open; empty files or links under `backups/` that backup listing opens with SQLite (outside this bead, not examined); root, ACLs, macOS privacy denials; power loss; other volumes; Intel Macs; concurrency; other crates; clippy and fmt (author-reported exit 0); coverage.

**Closure:** `.3.143.3` yes. With it, `.3.143` (G1 approved by the system architect, bead comment) and then `.3.132` have nothing further outstanding on their acceptance. The read-only (`400`) refusal still has to be reported to Brian.

## Review of `chess-a0r.3.166` and `.3.167`, 2026-12-05 (fresh independent reviewer)

**Verdict: ACCEPT.** No Blocker or Major finding. This is not a gate approval; the G1 architect desk sign-off on `.3.166` is still pending.

- **Fix** `[OBS]`: `collect_done_journals` collects a `done/` file only if the same name in `journal/` is absent or has the same device and inode. A different file, a symlink or any other lookup error keeps it. This matches SDD 3.10.1 and leaves the 3.11.8 verified-backup rule unchanged.
- **Tests** `[RAN]`: `cargo test -p chess-store --features test-support --offline --lib backup::`: 20 passed, 0 failed. This includes the collision, same-file and `.3.167` tests.
- **`.3.167`**: acceptance met. The test calls `maybe_auto_backup` and asserts the `done/` file is gone. The failure with the collection call removed is the author's run (section 11 of `step2-store-rev01-evidence.md`), not repeated here; it agrees with the code `[INF]`. The test does not cover the `Store::open` to `maybe_auto_backup` call; the acceptance wording allows either level.
- **Minor, residual** `[INF]`: a file that appears in `journal/` between the check and the removal is not seen (section 11 states this). The "other lookup error" branch has no test.
- **Not run:** the other targets and results listed in section 11, clippy, fmt, mutation, concurrency, power loss, Intel Macs.

## G1 architect desk decision, `chess-a0r.3.166`, 2026-12-05

### [Review Board]

By the system architect, on Brian Prascher's reply "A" (bead comment). Scope: the `.3.166` fix in `crates/chess-store/src/backup.rs` only. Source reading only; no tests run here.

**Decision: APPROVE. G1 confirmed:** the change is inside `chess-store`; no public signature, error, stored format, schema, dependency edge or section 5.7 contract changes.

- `[OBS]` `collect_done_journals` now removes a `done/` file only if the same name in `journal/` is absent or has the same device and inode; anything else keeps it. This follows SDD 3.10.1 and only narrows deletion under 3.11.8.
- The reproduction, the failing-first run (section 11 of `step2-store-rev01-evidence.md`) and the independent review (ACCEPT) are relied on as recorded.
- The reviewer's two Minor residuals (check-then-remove window; untested lookup-error branch) are not conditions: the removal targets only the `done/` name, already matched to the verified backup, and the error branch keeps the file.

Not a G2 or G3 approval; no other bead or change is covered.
