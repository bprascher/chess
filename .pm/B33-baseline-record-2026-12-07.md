# B33 baseline record — approved App Core protocol schemas

**Status:** BASELINED B33. Brian approved all recommended defaults on 2026-12-07 (America/Chicago). Decision: `chess-a0r.3.214.1`; approved change request: `chess-a0r.3.214`.

## Authority and scope

Brian accepted all recommended defaults in the B33 decision package on 2026-12-07 (America/Chicago): “I accept the recommended defaults for B33.” The decision is recorded in `chess-a0r.3.214.1`; the approved change request is `chess-a0r.3.214`, modifying B32. Exact accepted alternatives remain enumerated in `.pm/CR-AppCore-G2-protocol-unresolved-B33-2026-12-07.md`.

B33 adds the following work before protocol implementation resumes:

- `.3.214.2` authors the complete accepted B32+B33 wire schema in `docs/design/SDD-chess-app.md` (SA, 180 minutes, carried from the prior amendment estimate).
- `.3.214.3` independently reviews that SDD amendment (SA, separate invocation, 120 minutes, carried from the prior review estimate).
- `.3.204.8` implements the reviewed B32+B33 Part A schema and its serialization/contract test sources.
- `.3.204.13` remains the integration verification owner for runtime tests and supported profiles.

Superseded tasks `.3.213.2` and `.3.213.3` are replaced by `.3.214.2` and `.3.214.3`. B32 decisions remain in `.3.213.1` and B32 remains preserved as a historical local baseline.

## Accepted schema set

All recommendations in Sections A–D and Section E rows marked “B33 decision” of the B33 package are accepted. This includes optional `ListPlayers.kind`, both rating tracks, the recommended game-history filter and projections, the tagged analysis purpose/progress forms, event payloads and exports, `SetMoveDelay.delay_ms`, self-contained `ImportPlan`, optional `ExportPgn.output`, `CreateFreshStoreResult`, and `DuplicatePolicy` tags. B32-fixed `ExportData`, `RestoreBackup`, and Bytes/Saved behavior remain unchanged. The approval changes public schema only; it authorizes no new runtime behavior, persistence format, or architecture edge.

## Impact

- Adds 300 estimated minutes for SDD amendment and independent review; both estimates are carried from the B32 work orders.
- Orders SDD amendment → independent review → `.204.8` protocol implementation → existing routing/integration verification.
- No completed source implementation is invalidated. The fixed-shape leaf helpers already in `.204.8` remain in scope.
- The SDD author and independent reviewer must be separate invocations. No protocol code may use the accepted B33 shapes before the SDD review closes.
- No Git commit/push or remote Dolt sync is authorized.

## Baseline mechanics

- Local Dolt branch: `baseline-b33`.
- Snapshot: `.pm/baseline-b33.jsonl` (643 issues).
- B32 and earlier baselines are preserved.
- `bd dep cycles`: clean before baseline creation.
- `bd diff baseline-b33 HEAD`: clean immediately after creation.
- `bd lint`: 35 existing warnings across 40 issues; no findings on `.214` or its new tasks.
- Planned delta effort: 300 minutes for SA amendment and independent review, carried from B32 estimates.

## Current execution and gates

- `.3.214.2` is the next SA task after local B33 was recorded.
- `.3.214.3` is blocked on `.3.214.2` and is an independent SA review.
- `.3.204.8` remains blocked until `.3.214.3` and its existing dependencies close.
- `.3.204.13` remains blocked until protocol, routing, lifecycle, and builder implementation dependencies close.
- Final public Core G2 review and human gate `.3.204.17` remain unchanged.
