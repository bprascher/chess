# Independent SA review — FrontEndKind curated export conflict

**Date:** 2026-12-07  
**Mode:** Architecture review, independent/read-only  
**Scope:** B24 SDD and `.204.3` interface only. No source or Beads edits.

## Finding

This is a real consumer-visible interface conflict.

- IFP-APP-01 §4.7.1 names `CoreConfig.front_end: FrontEndKind` and defines `FrontEndKind::{Cli, Server, Desktop}`. The section identifies `chess-cli`, `chess-server`, and `desktop/src-tauri` as consumers.
- IFP-APP-06 §4.7.1 says the root `pub use` list is **exactly** what front-ends may use. Its first row lists `CoreConfig` but omits `FrontEndKind` (the row now includes the two B24 cause types).
- The B24 baseline record authorizes naming/exporting `StoreUnavailableCause` and `BackupFailureCause`; it does not include `FrontEndKind` in the exact root export list. Beads task `.3.204.3` is expected to implement that approved interface and is blocked pending the B24 SDD amendment.

A consumer cannot construct the specified public `CoreConfig` with `FrontEndKind::Cli`, `::Server`, or `::Desktop` using only the exact IFP-APP-06 root surface. Exporting `FrontEndKind` without updating IFP-APP-06 would violate its exact-list rule. The two interface views therefore cannot both be satisfied as written.

## Minimum coherent options

| Option | Change | Impact |
|---|---|---|
| **1. Add the missing export (recommended)** | Add `FrontEndKind` to the IFP-APP-06 root-export row and include it in `.204.3` acceptance/API contract checks. | One additional root API item, matching the already approved CoreConfig field and enum. No runtime behavior, dependency, or storage change. Requires a B25 delta against B24 because the curated interface/acceptance baseline changes. |
| 2. Redesign CoreConfig | Replace the `front_end` field/enum contract with another approved construction mechanism. | Larger public API and behavior redesign; requires new SDD design and consumer impact review. Still requires a B25 change request. |
| 3. Keep the omission | Do not export FrontEndKind and leave the tables as-is. | Front-end construction of the approved CoreConfig contract remains unsupported under the exact export rule; `.204.3` cannot meet both tables. Not a coherent completion path. |

## Recommendation and gate

Choose option 1. It preserves the approved IFP-APP-01 contract and repairs IFP-APP-06 with one entry. Since B24 records the exact export list and acceptance scope, prepare a small **B25 change request against B24** before changing the table or `.204.3` acceptance. Human approval is required for that baseline change. Architecture classification is G2 because this changes the crate’s provided public interface for three front-end consumers.

**Confidence:** High. Both conflicting statements and the B24 export scope are explicit in the controlled SDD and baseline record.

## Risks and limits

- Without the amendment, the Core API may be implemented but its specified public configuration cannot be consumed through the curated root surface.
- This review does not assess whether the Rust implementation exists or compiles; `.204.3` is paused before edits.
- `BuildInfo.protocol_version` and protocol-owned exports are separate planned work and are not part of this finding.
