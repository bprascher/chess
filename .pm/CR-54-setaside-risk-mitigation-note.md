# Set-aside: mitigation of the power-loss and volume risks

Task `chess-a0r.3.114.9`, risks `chess-a0r.22.11` (power loss) and `.22.12` (volume types), baseline B18. Author: system-architect, 2026-12-03; updated 2026-12-04 after `.3.133` and `.3.134` closed.
Both risks stay **accepted and unverified** (Brian, item 10, relayed on those records). This note closes neither, changes no controlled document and claims no durability.
**Update 2026-12-04:** M2, M7, M8, G1, G2, G3 and S1 changed. `.133` and `.134` closed after an independent software-engineer review (APPROVE; `docs/engineering/step2-store-burndown-2026-12-03-evidence.md` §6, §7, §8.R); the changes are **uncommitted**. I ran nothing; test results below are that reviewer's and the author's. Other work on `chess-store` is still uncommitted in the tree (including `restore.rs` and two new zero-length-database test files) and is not assessed.

Tags: `[OBS]` read, `[RAN]` executed (by whom stated), `[INF]` inferred, `[UNV]` not verified. I ran no tests for this note; source was read in the working tree at `HEAD` d2a1def. Other agents' uncommitted `chess-store` changes (`error.rs` and tests) appeared while this note was written and are not assessed; `store/fresh.rs` showed no change at the final check.

## 1. Mitigations in place

| # | Mitigation | Source evidence | Test evidence |
|---|---|---|---|
| M1 | Set-aside syncs use the full-sync primitive: `sync_dir_named` calls `File::sync_all` on the directory, which is `fcntl(F_FULLFSYNC)` on Apple targets with no fallback | `[OBS]` `fault.rs`, `store/fresh.rs` `sync`; standard library reading and timing in `docs/engineering/spike-oq14-fsync-flock.md` §3.2, directory call returned `Ok` on APFS (`[RAN]` at the spike, one machine, its toolchain) | No test can show persistence |
| M2 | Barriers sit after archive reservation, after `store.id`, before the first provenance rename and after the last rename; both the archive and the data directory are synced after each group | `[OBS]` `fresh.rs` `prepare_fresh` (D-158) | `[RAN]` by the code reviewer (E3): state at each sync matched D-158. Since `.134`: tests pin each of the seven syncs to its directory, order and moved names; mutations of barrier position, sync target and early lock release each fail a test `[RAN by author and reviewer]` |
| M3 | Order keeps an interrupted state refusing to open while data that marks the lost store remains; `store.id` moves first, so no partial state opens with the old identity | `[OBS]` `fresh.rs` `SetAsideOrder` | V54-01 Pass (`create_fresh_interrupt.rs`: injected error and process kill at boundaries). Exception V54-04: `.3.132` |
| M4 | Set-aside deletes nothing: it only renames into a newly created folder; an existing `missing-*` is never reused | `[OBS]` `move_into`, `reserve_destination`; the only removal in the file is its own temporary probe copy | `ct_st_016_collision_and_interrupted_partial_set_aside_are_never_reused`; V54-02 Pass (byte manifest) |
| M5 | A retry from a split state completes, in a further `-n` folder | `[OBS]` as above | V54-02 Pass; the interrupted retry was injected after renames only, on one fixture |
| M6 | Live journals are locked before anything moves | `[OBS]` `lock_journals`, held to the end | `ct_st_016_refuses_a_live_journal_lock_without_changing_the_root` (lock taken before the call); `ct_st_016_d158_journal_locks_are_held_until_the_last_rename_is_synced` (`.134`, `[RAN by author and reviewer]`; lock test runs the absent-database case only). Not a guard against two "start fresh" calls (G4) |
| M7 | Open refuses a directory where the full-sync probe fails (D-71, D-109) | `[OBS]` `open.rs` `probe_durability` | Injected errno only. A FAT32 image accepted the call (spike); a real refusing volume was never seen |
| M8 | **New:** set-aside runs the same probe before journal locks, reservation or any move (store SDD note 14 item 2) | `[OBS]` `store/fresh.rs` `prepare_fresh` calls `probe_durability` | `ct_st_016_d71_a_failed_volume_probe_refuses_before_anything_moves` (3 database states by 9 fixtures; fails with the probe removed or moved after the reservation) `[RAN by author and reviewer]`. Injected errno 45 only. `ensure_root` may leave an empty data directory |
| M9 | A classification error moves nothing | `[OBS]` D-158 step 0 | `ct_st_016_d158_a_classification_error_moves_nothing` `[RAN by author and reviewer]` |

Older test results are those recorded in `docs/engineering/CR-54-DAT-verification-trace.md` (evidence `.pm/evidence-CR-54/`). The 2026-12-03 reviewer run of the four lower crates reports 1415 passed, 0 failed, 4 ignored (§8.R), replacing the earlier run with 9 tracked failures; it did not cover `chess-app`, `ci/check.sh`, the workspace build or cargo-deny. Process kill and injected errors are **not** power-loss evidence.

## 2. Supported volume and what is untested

Assumption: the data directory is on the internal APFS volume of the development Mac. Untested `[UNV]`: persistence order after power loss on any volume; external, network, cloud-synced, FAT/exFAT and HFS+ volumes; Intel Macs; a volume that returns `ENOTSUP` or `ENOTTY`. Passing the probe shows only that the call succeeded.

## 3. How a user recovers

- Nothing the set-aside moves is deleted. It is in `missing-<date>` (or `missing-<date>-n`) folders in the data directory: `store.id`, `journal/`, `backups/`, and other `chess.db*` files. After a retry, look in **all** such folders; the returned result names only the last one `[OBS]`.
- If "start fresh" was interrupted: run it again. Restore is refused once `store.id` has moved (architecture §11.4.24, amended).
- After it completes: import from a backup in `missing-<date>/backups/`. Shown at Store level (`ct_st_016_d158_import_from_the_archived_backup_works_after_the_retry`, E3, E4). **No App or front-end command or message for this is built or verified** (V54-03, V54-06 message: Not Run).
- Moves that exist only in archived journals are kept as bytes; no built command replays them `[INF]`.

## 4. Gaps

| # | Gap | Status |
|---|---|---|
| G1 | `create_fresh` moved files before the volume probe | **Fixed** (`.3.133` closed; M8). SA G1 desk review APPROVE; software-engineer review APPROVE. `.pm/CHG-3.133-G1-proposal.md` and the evidence §1 still read PENDING. Uncommitted. No unsupported volume tested |
| G2 | Tests did not catch a misplaced sync, an unsynced archive folder, early lock release, or a classification error that moves something | **Closed in tests** (`.3.134` closed; M2, M6, M9). Reviewer notes: the barrier test does not assert the error kind; lock test absent-database case only. Uncommitted |
| G3 | Zero-length `chess.db` beside a non-empty `-wal`: "start fresh" cannot complete; and restore appears to delete that `-wal` (Major, `[INF]` from source plus a Python `[RAN]` at the time of the ruling proposal) | `.3.143` (restore fix, G1) and `.3.132` (ruling A, Brian's G2 recorded on the bead) **in progress**. Uncommitted work is in the tree; not reviewed, not assessed here. Treat as not in place |
| G4 | Two overlapping "start fresh" calls can damage the new store's identity | `.22.15`, open, not accepted. Not a power or volume matter |
| G5 | Power loss and untested volumes | `.22.11`, `.22.12`, accepted, unverified |
| G6 | The user has no written instructions or front-end text for the `missing-` folders | Not built |
| G7 | No test detects that `Store::open` no longer collects done journals (found while reviewing the same burndown; not a set-aside defect) | `.3.167`, open, Minor |

## 5. Further low-cost steps (`ESTIMATE`, opinion)

| # | Step | Estimate | Approval |
|---|---|---:|---|
| S1 | Done: `.3.133` and `.3.134`. Remaining: finish `.3.143` then `.3.132` with their tests and reviews; commit the reviewed work when authorised | already tasked | G1 desk review for `.143` |
| S2 | Restore `-wal` deletion (G3): covered by `.3.143` in S1 | tasked | as above |
| S3 | Add to user help and recovery messages: where the folders are, retry, import, and "supported: internal APFS disk; other disks untested" | 30 min text | controlled text only by approved amendment; fits front-end recovery work and V54-03 |

No power-loss rig, new format or new lock is proposed.
