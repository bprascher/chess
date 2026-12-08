# B32 baseline record — approved App Core protocol schema

## Authority and scope

Brian approved the protocol schema package on 2026-12-07. Decision is recorded in `chess-a0r.3.213.1`; CR `.3.213` modifies B31 and is tracked under Phase 3. The approved recommendations are in `.pm/CR-AppCore-G2-protocol-surface-delta-2026-12-07.md`.

B32 adds two SA tasks before resuming the existing protocol implementation:

- `.3.213.2` records the approved Part A wire fields and exact consumer-used root exports in `docs/design/SDD-chess-app.md`.
- `.3.213.3` independently reviews that amendment against the approved proposal and current CLI/server/desktop consumers.
- `.3.204.8` now depends on `.3.213.3` and implements only the reviewed SDD contract. Its serialization/contract tests remain mandatory in `.3.204.13`.
- `.3.204.13` remains the integration owner for protocol tests and supported profile verification.

The public schema affects `chess-cli`, `chess-server`, and `desktop/src-tauri`; Brian's approval was required and obtained before the SDD or source change. No persistence, runtime behavior, new command/event, error semantics, Part B, or TypeScript generation behavior is added. Existing fixed-shape protocol helper work in `.204.8` remains valid.

## Impact

- Added two SA tasks: 180 minutes for amendment and 120 minutes for independent review. Total planned effort delta: +300 minutes.
- Added the dependency chain `.213.2 -> .213.3 -> .204.8`. Existing downstream dependencies remain in place; the protocol path is delayed until the SDD review passes.
- No completed implementation is invalidated. The accepted protocol helper source stays; `.204.8` resumes for remaining approved DTOs and exports.
- No Git commit/push or remote Dolt sync is authorized.

## Baseline mechanics

- Local Dolt branch: `baseline-b32`.
- Snapshot: `.pm/baseline-b32.jsonl` (639 issues).
- B31 and earlier baselines are preserved.
- `bd dep cycles`: clean before baseline creation.
- `bd diff baseline-b32 HEAD`: clean immediately after creation.

## Current execution and gates

- `.204.7` public shutdown wrapper and external signature contract source are present. Its behavioral public-boundary regression awaits `.207.3` test-support builder and integration verification.
- `.207.3` is in progress. Actual builder/API execution and supported builds remain assigned to `.204.13` under B28.
- `.204.8` is open and blocked by the SA amendment/review sequence; it must not implement unresolved schemas before `.213.3` closes.
- `.204.13` remains blocked until its integration dependencies close.
- Final G2 review and human gate `.204.17` remain unchanged.
