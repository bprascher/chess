# Phase 3 deliverable review: D4R-03 symlink collector fix

**Date:** 2026-12-01 (updated after C5 disposition)  
**Baseline:** B9  
**Deliverable:** `chess-a0r.3.83`  
**Status:** ACCEPTED by Brian Prascher on 2026-12-01; chess-t38 resolved and .3.83 closed. C5 findings `.3.76`, `.3.93`, and `.3.94` are dispositioned; Phase 3 remains not ready for exit because other work and a Minor hygiene finding remain.

## Current disposition

Brian accepted the recommendation to hold D4R-03 until C5 was dispositioned. He then accepted the recommended evidence-preserving corrective references for `.3.85` and `.3.88`; findings `.3.93` and `.3.94` are closed, and the original closure events remain unchanged. The C5 hold condition is satisfied. This package requests Brian’s separate acceptance of `.3.83` as a Phase 3 deliverable; it does not claim that acceptance has already occurred.

## Request

Brian: accept or reject the D4R-03 fix as a Phase 3 deliverable. Acceptance will close `.3.83` and resolve `chess-t38`; it will not close Phase 3, accept the remaining Minor plan-hygiene issue, or authorize release.

## Scope and evidence

The Store automatic-backup collector now checks `symlink_metadata` and skips non-regular `journal/done/` entries before scanning/removal (`crates/chess-store/src/backup.rs`). The regression starts from a completed game with a matching terminal sequence, exercises `Store::open` and automatic backup, checks backup row/sequence parity, and confirms the live journal bytes and symlink remain (`crates/chess-store/tests/d4_fixes.rs::d4r_03_startup_does_not_delete_a_journal_because_of_a_symlink`).

The independent G1 System Architect review is in [review-chess-store-D4R-03-symlink-collector.md](../docs/engineering/review-chess-store-D4R-03-symlink-collector.md). Its verdict is **Approve with conditions**; the only blocking condition was successful execution of the targeted D4R-03 regression and the existing regular-file collection test. Both now pass. The review also records a non-blocking note about a metadata/read race if an actor can mutate the private data directory concurrently; that actor is outside the documented local-store assumption.

| Acceptance check | Evidence | Result |
|---|---|---|
| Non-regular `done/` entries are not followed or removed | `symlink_metadata` / regular-file guard in `backup.rs` | Pass by inspection |
| D4R-03 startup regression preserves completed backup state, live journal bytes, and symlink | `cargo test -p chess-store --test d4_fixes d4r_03_startup_does_not_delete_a_journal_because_of_a_symlink -- --exact --nocapture` | Pass: 1 passed, 0 failed |
| Regular-file collection remains conditional on matching terminal status/sequence | `cargo test -p chess-store --lib backup::tests::done_journal_is_collected_only_when_backup_has_same_terminal_sequence -- --exact --nocapture` | Pass: 1 passed, 0 failed |
| Independent G1 review | Review report above | Approve with conditions; execution condition satisfied by the two runs above |
| Human Phase 3 deliverable acceptance | Phase plan says human accepts each deliverable | Pending |

`git diff --check -- crates/chess-store/src/backup.rs crates/chess-store/tests/d4_fixes.rs` exited 0. The full Store/workspace suite was not run in this verification pass. The tests above passed in 0.20 seconds and 0.05 seconds respectively after their binaries launched.

## Process compliance before acceptance

**Result: no open Major C5 violation identified in this scoped recheck; one Minor plan-hygiene finding remains. Phase 3 exit remains NOT READY.**

| Check | Result | Evidence / consequence |
|---|---|---|
| C1/C2 gate integrity and evidence | Pass for sampled current Phase 3 gates | GATE-112 (`chess-7cq`) and GATE-113 (`chess-e80`) are resolved with linked packages and recorded Brian decisions. CR-43 gate `chess-s9x` is resolved. |
| C3 baseline integrity | Pass with approved CR | B9 is current. CR-43 is approved and recorded; CR-44 remains deferred under `chess-un4`. No Git commit, Git push, or remote Beads sync was performed. |
| C4 readiness / C15 sequence | Pass for this fix | `.3.82` diagnosis preceded `.3.83` implementation/review; `.3.84` remains blocked on App A ownership of `tests/recovery.rs`. |
| C5 acceptance evidence | Pass for the dispositioned findings | Brian accepted evidence-preserving corrective references tracked by `.3.76`, `.3.93`, and `.3.94`; original closure events remain unchanged. |
| C6 independence | Pass | Implementation, System Architect review, and PM test verification are separate activities. |
| C7 traceability | Not fully verified | This fix traces to the D4R-03 defect and SDD §3.11.8; the Phase 3 RVTM audit remains outstanding. |
| C8/C9 findings and decisions | Pass for the scoped C5/CR-43 decisions | `.3.76`, `.3.93`, `.3.94`, and CR-43 approval are recorded; other phase findings and gates remain open. |
| C10/C11 autonomy and human-only actions | Pass | No human gate or risk disposition has been recorded by an agent. |
| C12 plan hygiene | **Minor open** | `bd lint` reports five legacy epic/decision records with six template warnings; `.3.77` remains open for the wider audit. |
| C13 claim hygiene | Pass after closeout updates | Completed review/failpoint claims are being closed; App A remains active, and this deliverable will be marked as waiting on human acceptance. |
| C14 artifact currency | Not fully verified | The companion/external plan artifact was not compared in this pass. |
| C16 duplicate effort | No confirmed duplicate | `bd find-duplicates --status open --limit 20` returned 15 generic candidate pairs; no new overlapping deliverable was confirmed. |

## Open findings and risks

| Item | Status | Effect |
|---|---|---|
| C5 `.3.76`, `.3.93`, `.3.94` | Closed on Brian-approved evidence-preserving corrective records | Original close events remain unchanged; comments point to durable evidence. |
| C12 `.3.77` | Open Minor | Legacy template warnings remain; global hygiene audit is incomplete. |
| Review note FND-002 | Non-blocking under local-store assumption | Revisit handle-based no-follow opening if concurrent hostile mutation of the private data directory becomes in-scope. |
| Power-loss evidence `.3.71` | Accepted release risk | This D4R-03 review does not add or remove the separate Part C power-loss gap. |

## Recommendation

**PM recommendation: accept** `.3.83` as a Phase 3 deliverable. The targeted regression and regular-file collection tests pass, the independent G1 review’s execution condition is satisfied, and all C5 findings blocking this review have human-approved corrective dispositions. The remaining Minor C12 hygiene issue does not prevent accepting this individual deliverable; Phase 3 exit remains NOT READY. The full Store/workspace suite was not run, as noted above.

**Decision record:** Brian accepted D4R-03 as a Phase 3 deliverable on 2026-12-01. `chess-t38` is resolved and `.3.83` is closed; Phase 3 exit remains NOT READY.
