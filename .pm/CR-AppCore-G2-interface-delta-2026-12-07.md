# CR-AppCore-G2 interface clarification — proposed B24 delta

**Current baseline:** B23 (local)  
**Status:** BASELINED B24 on 2026-12-07; option 1 approved by Brian  
**Affected work:** `chess-a0r.3.204.3` and SDD IFP-APP-06  
**Source:** SA review of the active `.204.3` implementation question

## Approval and changes since draft

Brian replied “Approve option 1” on 2026-12-07. This approves the exact names and variant sets below, adding both names to IFP-APP-06, the SA SDD amendment task, and the corresponding `.204.3` acceptance/dependency change for local B24. The implementation still follows the approved G2 final review path; this does not pass `.204.17`.

The delta adds one SA task estimated at 30 minutes. Estimate impact: approximately 43.8–69.0 agent hours including the existing 20% contingency, compared with B23’s 43–68 hour rounded range. The new SA task precedes `.204.3`; other critical-path order, gates, risks, and autonomy are unchanged.

## Approved interface delta

Add two named public error-cause types to the accepted App Core interface:

- `StoreUnavailableCause`: `DiskFull`, `ReadOnly`, `Permission`, `Io(std::io::ErrorKind)`, `Busy`, `InUse`, `DurabilityUnsupported { errno: i32 }`.
- `BackupFailureCause`: `TargetExists`, `Io(std::io::ErrorKind)`, `CopyFailed`, `VerifyFailed`.

Add both names to the curated root exports in IFP-APP-06. Their variant sets already appear in SDD §11.10.1; only the Rust type names and public export list are unspecified.

## Evidence and issue

- SDD §11.10.1 around lines 1777 and 1805–1814 defines `OpenError::StoreUnavailable { cause }`, `BlockReason::BackupFailed { cause }`, and their app-owned variant sets. Public fields must not expose paths, SQL text, or lower-crate error types.
- IFP-APP-06 §4.7.1 around lines 407–415 says the root `pub use` surface is exact and lists `OpenError`, but does not name either cause type.
- Rust requires named field types. Exporting `StoreUnavailableCause` and `BackupFailureCause` makes two public root items absent from the current exact list; omitting them leaves consumers unable to name or inspect the accepted typed causes.
- Independent SA review `.pm/CR-AppCore-G2-interface-review-2026-12-07.md` recommends a small CR and human approval before adding the exports.
- `.204.3` is paused before source edits. No code has chosen names or altered the interface.

## Decision outcome

Option 1 is approved. Options 2 and 3 were not selected.

## Impact against B23

- Adds a named SA documentation task and changes the B23 Core API acceptance/export set; this requires a new local B24 baseline if option 1 is approved.
- `.204.3` cannot pass its current error mapping/API acceptance until the names and export rule are resolved. No other task is changed now.
- No dependency edge, crate dependency, stored format, protocol route, or runtime behavior changes under option 1.
- B22 and B23 snapshots remain preserved. No remote Dolt sync, Git commit, or push is included.

## Recommendation

Approve option 1 with the exact names and variants above. It carries forward the cause details already approved in SDD §11.10.1 and resolves the exact-export contradiction with the smallest public-surface amendment. Confidence: high on the Rust representation need and SA finding; no consumer compilation audit has yet been run.

## Baseline mechanics and remaining work

Local B24 records the exact approved interface delta, preserves B23 and B22, and includes SA task `.205.2` plus the amended `.204.3` acceptance/dependency. `.204.3` is open but dependency-blocked until the SA task is verified and closed. `.204.4` continues under B24 with unchanged scope. `.204.17` remains the final human G2 pass/return gate.
