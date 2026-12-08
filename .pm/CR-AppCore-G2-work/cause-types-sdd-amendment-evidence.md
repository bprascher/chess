# B24 `.205.2` — Named Core error cause types

**Status:** SDD amendment applied; PM verification pending.  
**Baseline:** B24, local only.  
**Decision:** Brian approved option 1 in `.3.205.1` on 2026-12-07.  
**Scope:** Name the existing cause sets and add their types to the curated IFP-APP-06 exports.

## [Engineer] Amendment record

### GATE-205.2 — Approved SDD interface clarification

This task records the already approved CR-205 interface delta. The cause variant sets were already specified in SDD §11.10.1. The amendment gives their Rust types the approved names and adds those names to the exact curated root export list. The human decision and local B24 baseline are recorded in Beads; this task does not pass final G2 gate `.204.17`.

The two public types are:

- `StoreUnavailableCause`: `DiskFull`, `ReadOnly`, `Permission`, `Io(std::io::ErrorKind)`, `Busy`, `InUse`, `DurabilityUnsupported { errno: i32 }`.
- `BackupFailureCause`: `TargetExists`, `Io(std::io::ErrorKind)`, `CopyFailed`, `VerifyFailed`.

The OpenError/BlockReason definitions now name these field types. IFP-APP-06 lists both root exports with the Core API types. No cause variant, mapping behavior, consumer behavior, or dependency changed.

## Changed files

- `docs/design/SDD-chess-app.md`: typed fields in the §11.10 startup summary; dated CR-205/B24 note in §11.10.1; both names in IFP-APP-06; additive CR-205 row in §14 change log.
- `.pm/CR-AppCore-G2-work/cause-types-sdd-amendment-evidence.md`: this evidence record.

## [RAN] Validation

- Read the live decision `.3.205.1`: closed with Brian’s option 1 approval and exact names/variants.
- Read program metadata: `baseline_current=B24`.
- Read local Beads branches: `baseline-b24` exists; `.pm/baseline-b24.jsonl` exists.
- Checked the edited SDD text against the approved variant sets in `.pm/CR-AppCore-G2-interface-delta-2026-12-07.md` with direct text assertions; all expected names, variants, and exports were present.
- `git diff --check -- docs/design/SDD-chess-app.md .pm/CR-AppCore-G2-work/cause-types-sdd-amendment-evidence.md`: exit 0.

## [Reviewer]

Independent PM verification is pending. No architecture re-review or human final G2 gate is claimed.

## Not run / not analyzed

- No source edit, Cargo build, or test was part of this documentation-only task.
- The corresponding Rust definitions and `lib.rs` exports are implemented under `.204.3`, which depends on this amendment. PM should verify those separately against this SDD before accepting `.204.3`.
- No commit, push, or remote Dolt sync was performed.
