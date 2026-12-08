# B28 baseline record — move Core API verification after integration

## Authority and scope

On 2026-12-07, Brian set the standing rule: PM/SE/SA may decide within their skills; escalate only requirements, architecture or design decisions affecting two or more software components. The PM selected Option 1 of CR `.3.209` under that authority. The change only reallocates when `chess-app` API tests execute; it changes no requirement, architecture, design, public API, task scope, or estimate.

B28 modifies B27. The runtime Core API and test-support builder tests remain required. `.204.3` and `.207.3` author tests and record source/format/compiler evidence; `.204.13` executes these tests and the normal/test-support profiles after integration. `.204.13` now depends on `.207.3`. No lint suppression or public widening is permitted.

## Baseline mechanics

- Local Dolt branch: `baseline-b28`.
- Snapshot: `.pm/baseline-b28.jsonl` (629 issues).
- B27 preserved at `baseline-b27-final` and `.pm/baseline-b27.jsonl`.
- `bd dep cycles`: clean.
- `bd diff baseline-b28 HEAD` at checkpoint: clean; subsequent execution changes (CR closure and `.204.3` claim) are expected.
- No remote Dolt sync or Git commit/push.

## Estimates and sequence impact

No task estimates changed: `.204.3` 180 minutes, `.207.3` 180 minutes, `.204.13` 210 minutes. The new test-verification branch is 570 minutes (`.204.3` → `.207.3` → `.204.13`). The existing longest G2 path remains 1,320 minutes: `.204.3` → `.204.5` → `.204.6` → `.204.10` → `.204.13` → `.204.14` → `.204.15` → `.204.16`. The changed test branch does not extend that path. Estimates are planning estimates.

## Current execution

- CR `.3.209` is closed after B28; decision `.3.209.1` records PM selection under Brian's standing rule.
- `.204.3` is in progress, claimed by SWE at dispatch 5. The source/API implementation exists, but PM review found a conformance item: `new_game_uuid()` currently uses `RandomState`; approved SDD §3.2/§3.4.1 and D-120 specify OS `getrandom` bytes passed to `uuid::Builder::from_random_bytes`. SWE is correcting this within the existing approved interface.
- Package tests remain deferred to `.204.13` by B28. The prior normal/test-support Cargo checks failed before tests on 187 `dead_code` errors (54 above the earlier 133 inventory); the test build additionally had four test-only diagnostics. No tests passed in those attempts. Exact evidence remains `.pm/CR-AppCore-G2-work/core-runtime-api-implementation-evidence.md` and `/private/tmp/chess-app-core-api-*.log`.
- `.207.3` is open and depends on `.204.3`; `.204.13` depends on the integration chain and `.207.3`.
- `.204.4` diagnostics implementation remains blocked pending `.204.13`; `.204.17` remains the human G2 gate.

## Next actions

1. Verify SWE's `getrandom` correction and updated evidence; close `.204.3` only against its B28 acceptance.
2. Dispatch `.207.3` to implement the opaque test-support builder.
3. Continue `.204.5`/`.204.8` integration path and other dependencies; `.204.13` runs all deferred Core API and builder tests and supported build profiles.
4. Continue independent review `.204.14`, contract review `.204.15`, package `.204.16`, then stop for Brian at human gate `.204.17`.
