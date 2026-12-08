# B29 baseline record — diagnostics verification after Core integration

## Authority and scope

On 2026-12-07, under Brian's standing decision rule, the PM selected Option 1 of CR `.3.210`. This changes only when `chess-app` diagnostic tests and profile checks execute. It changes no requirement, architecture, design, public API, owner, dependency, estimate or stored data.

B29 modifies B28. `.204.4` owns the DD-APP-16 source/test evidence and honest compiler diagnostics; `.204.13` executes the focused diagnostics suite and supported normal/test-support profiles after integration. All verification remains mandatory. `.204.13` is already transitively downstream of `.204.4` through `.204.5`; no new dependency was added.

## Baseline mechanics

- Local Dolt branch: `baseline-b29`.
- Snapshot: `.pm/baseline-b29.jsonl` (631 issues).
- B28 preserved at `baseline-b28` and `.pm/baseline-b28.jsonl`.
- `bd dep cycles`: clean.
- `bd diff baseline-b29 HEAD` after execution updates: only `.204.4` blocked→closed and CR `.210` open→closed.
- No remote Dolt sync or Git commit/push.

## Estimates and critical path

No task estimates changed: `.204.4` remains 180 minutes and `.204.13` 210 minutes. Total effort and critical path are unchanged. The diagnostics test/build execution moves to the existing `.204.13` acceptance after the integration chain; no new work item was added.

## Current execution

- CR `.3.210` and decision `.3.210.1` are closed after PM selected Option 1 under Brian's standing rule.
- `.204.4` is closed under B29 on source/requirement inspection and historical focused-test evidence. The integrated diagnostics suite and supported profiles have **not** passed on the current Core API tree; `.204.13` must rerun them. Close reason on `.204.4` states this explicitly.
- `.204.3` remains in progress with SWE, B28 dispatch 5, to finish Core runtime types and evidence. API tests are authored but not executed; `.204.13` owns execution.
- `.204.5` is now blocked only on `.204.3` (plus closed prerequisites); it can start once `.204.3` closes.
- `.204.13` remains downstream of `.204.5`, `.204.6`, `.204.7`, `.204.9`, `.204.10`, `.204.12`, and `.207.3`.
- `.204.17` remains the human G2 gate for the external Core public interface, which spans the CLI, server and desktop consumers.

## Next actions

1. PM verifies final `.204.3` evidence, then closes it only against B28 acceptance.
2. Dispatch `.207.3` builder and `.204.5` startup work when ready; other independent B29 tasks may proceed only after checking current Beads dependencies.
3. Continue the integration chain and run the Core API, builder, diagnostics tests plus supported profiles in `.204.13`.
4. Independent review `.204.14`, contract review `.204.15`, review package `.204.16`, then human G2 gate `.204.17`.
