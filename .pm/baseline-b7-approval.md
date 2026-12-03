# Chess B7 Baseline Record

**Status:** BASELINED B7  
**Approval date:** 2026-11-29  
**Approved by:** Brian Prascher  
**Change request:** `chess-a0r.3.67`  
**Gate decision:** GATE-112, `chess-7cq`

## Approval record

Brian approved B7, accepted the missing B6 Dolt branch pointer as a recorded exception, and authorized local Beads baseline recording. Beads' normal auto-commit behavior recorded the tracker updates. No explicit `bd vc commit` command, Git commit, push, or remote sync was performed.

## Baseline scope

B7 records the approved alignment of the store and app software design descriptions (SDDs) with the GATE-112 contract. It includes the independently reviewed SDD amendments and the completed D4 implementation task. It adds no implementation scope.

The approved amendment covers:

- `docs/design/SDD-chess-store.md`: §§3.5.1, 3.7.1, 3.7.3, 3.9.1, 3.9.2, 3.10.1, 3.11.3, and 3.11.4.
- `docs/design/SDD-chess-app.md`: IFR-APP-03 and DD-APP-09.

The amendments align the built `open_for_resume` signature and errors, startup outcomes, `Start` ownership, apply-before-return behavior, keep-both `DoneNameCollision`, the `journal_seq` floor, and D-72 ordering with GATE-112. Authoring (`chess-a0r.3.67.1`) and independent architecture review (`chess-a0r.3.67.2`, PASS) are complete. `git diff --check` passed.

## Delivery impact

| Work item | State and estimate | B7 consequence |
| --- | --- | --- |
| GATE-112 (`chess-7cq`) | Brian approved; gate closed | Preserved as the authority for the D4 contract and dispositions |
| D4 (`chess-a0r.3.40`) | Closed with package and verification evidence | Unblocks downstream store and app work |
| Store part C (`chess-a0r.3.8`) | 300 minutes; now open and ready | First Phase 3 implementation dispatch |
| Chess-app part A (`chess-a0r.3.12`) | 600 minutes; depends on part C | Follows part C; C-to-A estimate is 900 minutes (15 hours) |
| GATE-109 condition (`chess-a0r.3.60`) | Open; due before first release | Not closed or waived by B7 |
| GATE-111 follow-up (`chess-a0r.3.64`) | Open | Not closed or waived by B7 |

At approval, 85 non-closed task issues totaled 10,545 estimated minutes (175.75 hours): 10,005 open, 480 blocked, and 60 in progress. This is a sum of recorded task estimates, not a delivery-date forecast. Phase autonomy remains as baselined: Phase 1 `supervised`; Phase 2 `run-to-gate`; Phase 3 `run-to-gate`; Phase 4 `review-each`; Phase 5 `run-to-gate`.

The CR parent estimate is 120 minutes while its completed author and review subtasks total 150 minutes (90 + 60). This 30-minute estimate discrepancy is documented; it does not add remaining engineering scope.

## Baseline record

- Program `baseline_current`: B7.
- Tracker records stamped `baseline=B7`: 253 of 253 (248 ordinary issues and 5 gates).
- Beads branch: `baseline-b7` at Dolt commit `9rda16cq7nb3bisb4q4i0e5bsqp9hteu`.
- Snapshot: `.pm/baseline-b7.jsonl` (253 records).
- Immediately after branch creation, `bd diff baseline-b7 HEAD` was clean.
- After closing CR `chess-a0r.3.67` and reopening `chess-a0r.3.8`, the diff contains only those expected status changes: CR in progress→closed and part C blocked→open.

No explicit Beads VC commit command, Git commit, push, or remote sync was run. Normal Beads tracker writes auto-committed locally to Dolt, as configured.

## Recorded B6 pointer exception

The program metadata previously said `baseline_current=B6`, and `.pm/baseline-b6.jsonl` exists. The local Dolt database exposed `baseline-b1` through `baseline-b4`; B5 and B6 branch pointers were absent. Brian accepted this as a recorded exception for B7. The B6 snapshot is retained as the comparison record; no historical pointer was fabricated. Consequently, `bd diff baseline-b6 HEAD` could not be run locally.

Before B7 stamping, baseline metadata was uneven across the 253 tracker records: B1=90, B2=5, B3=11, B4=9, B6=8, unset=130; no issues were tagged B5. B7 stamping normalized the snapshot to B7.

## Process checks

- `bd dep cycles`: no cycles.
- `bd lint`: six warnings across program/phase epics and one decision issue; no task acceptance-criteria warning.
- B7 has an approved CR; its author and independent-review tasks are closed.
- GATE-112 is closed by Brian's approval. The separate Phase 4 G-5 gate (`chess-n3k`) remains open for Brian's later step-3 exit decision.

## Evidence

- Gate package: `docs/engineering/gates/GATE-112-chess-store-D4.md`.
- B6 snapshot: `.pm/baseline-b6.jsonl`.
- B7 snapshot: `.pm/baseline-b7.jsonl`.
- Approved change request: `chess-a0r.3.67`.
- D4 completion: `chess-a0r.3.40`.
- SDD author task: `chess-a0r.3.67.1`.
- Independent review: `chess-a0r.3.67.2`.
- Human gate: `chess-7cq`.
