# Part C G3 decision brief (GATE-113 planning)

**Date:** 2026-11-29  
**Program baseline:** B7  
**Work item:** `chess-a0r.3.8` — chess-store Part C  
**Status:** Option A was approved by Brian on 2026-11-29. Brian subsequently approved GATE-113 itself by direct instruction on 2026-11-30. This is a G3 gate decision; it does not close implementation work or discharge the separate GATE-109 condition.

## Decision requested

Approve one path for implementing Part C's already baselined store design and handling its G3 review. Recommended: **Option A**.

## Summary

The G-2 SDD baseline (`chess-cdb`, 2026-11-05) approved `SDD-chess-store.md` v1.0. That design includes `BackupManager`, `RestoreService`, and `RowIo`, and the public interfaces IFP-ST-04 and IFP-ST-05. The Part C allocation under CR-A3 (`chess-a0r.20`) assigns backup, restore, archive import/export, and the failure-mode campaign to `chess-a0r.3.8`; D1 (`chess-a0r.3.37`) owns the FaultPlan implementation and harness.

Part C implementation is classified **G3, with G2 public-interface items** where it adds the SDD-defined APIs. Restore replaces the live database from a staged copy after journal replay; import applies replacements and kept-both rows transactionally and persists the results. These effects can become irreversible after release. The design is baselined; no Part C implementation gate approval or independent Part C review is recorded yet. GATE-109's 2026-11-25 approval covers D2, while its condition `chess-a0r.3.60` separately requires backup/restore failpoint callsites before first release.

The engineer has been told to work only within the approved SDD and CR-A3 allocation, to keep G3 changes uncommitted, and to prepare a separate human review package. `CreateFreshStore` is excluded pending Brian's F-A07 decision. The decision record `chess-a0r.3.36` had been closed without human decision evidence; the PM reopened it during the compliance check. No ruling is inferred.

## Options

| Option | Path | Consequence and risk |
|---|---|---|
| **A — Proceed within B7 (recommended)** | Allow the engineer to implement only the exact v1.0 SDD/CR-A3 behavior as an uncommitted prototype. Require a fresh independent review and a separate Brian G3/G2 implementation review package before Part C is accepted or anything is released. Keep `CreateFreshStore` excluded until F-A07 is decided. | Preserves the baselined Part C scope and the critical path to app Part A. Any discovered contract or stored-format deviation stops for change control. |
| **B — Hold G3 portions now** | Pause `RestoreService` and `RowIo`; continue only backup cadence, journal collection, and applicable failpoint work until Brian gives explicit pre-implementation authorization. | Reduces implementation exposure while waiting, but delays the Part C deliverable and app Part A. It does not resolve an SDD ambiguity by itself. |
| **C — Change the design or scope** | Ask for a CR to amend the restore/import contracts or defer some of Part C, then rebaseline before implementation. | Appropriate if the current copy/replace or import semantics are not desired. It changes scope, dependencies, and likely the 300-minute estimate; schedule impact must be re-estimated. |

## Recommendation

Choose **A**. The desired behaviors and interfaces are already in the human-approved G-2 SDD baseline, and CR-A3 assigned them to Part C. Let implementation proceed strictly as specified, but do not treat that design approval as G3 implementation acceptance. The later GATE-113 review must include the implemented public surface, stored-data effects, recovery and rollback evidence, failure tests, independent reviewer findings, open conditions, and full pre-gate process-compliance result. Brian alone decides that gate.

## Current evidence and limits

- `chess-a0r.3.8` is in progress under B7; a live software-engineer agent is assigned.
- SDD interfaces and design entities: `docs/design/SDD-chess-store.md` §§3.7.1, 3.11.8–3.11.10, DD-ST-020–022.
- Scope allocation: `docs/engineering/store-completion-allocation.md` §§5.3–5.4 and 9.4.
- G-2 baseline: gate `chess-cdb`; GATE-109 D2 decision/conditions: `docs/engineering/gates/GATE-109-chess-store-D2.md` and beads `chess-a0r.3.59`, `chess-a0r.3.60`.
- Current B7 tracker checks: no dependency cycles or orphans; the B7 diff contains status changes only; `bd lint` reports six existing template warnings.
- The full G3 gate audit is not complete: readiness ordering, all closed-gate evidence, traceability, all finding dispositions, and artifact currency have not yet been exhaustively verified. This brief therefore makes no process-compliance pass claim.

## Decision record

- **2026-11-29:** Brian approved Option A. This authorized implementation only within the approved B7 SDD and CR-A3 scope.
- **2026-11-30:** Brian explicitly instructed: “GATE 113 option A was explicitly approved by me yesterday. Please proceed with GATE 113 approved”. This is recorded as approval of GATE-113 itself, including the Part C public surface and restore/import stored-data effects covered by this package.
- Tracker records: `chess-a0r.3.68` records the original Option A authorization; `chess-a0r.3.69` records the explicit GATE-113 approval; human gate `chess-e80` is resolved and linked from `chess-a0r.3.8`.

**Gate status: APPROVED by Brian, 2026-11-30.** This approval does not close `chess-a0r.3.8`, approve release, or close GATE-109 condition `chess-a0r.3.60`; those remain subject to their own evidence and acceptance.
