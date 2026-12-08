# CR-AppCore-G2 diagnostics verification sequence — proposed B29 delta

**Status:** APPROVED by PM under Brian's standing authority; BASELINED B29 locally on 2026-12-07  
**Baseline modified:** B28; proposed local B29  
**Affected tasks:** `.3.204.4`, `.3.204.13`  
**Evidence:** `.pm/CR-AppCore-G2-work/diagnostics-evidence.md`, `.pm/CR-AppCore-G2-work/core-runtime-api-implementation-evidence.md`

## Finding

`.204.4`'s current acceptance requires supported profiles to compile, and its stored status is blocked pending `.204.13`. But `.204.5` depends on `.204.4`, while `.204.13` is downstream of `.204.5`, `.204.6`, `.204.7`, `.204.9`, `.204.10`, and `.204.12`. The current implementation logs show the package checks stop on private-module `dead_code` diagnostics until those integration tasks connect the implementations. This creates a dependency loop that would prevent `.204.5` from starting after `.204.3` is accepted.

The diagnostics implementation and focused tests already exist. Prior evidence records 119 passing focused tests before the latest Core API source changes; because the current package does not compile under its denied dead-code profile, the integrated focused suite must be rerun after the build path is restored.

## PM decision — Option 1

Under Brian's standing rule (2026-12-07), the PM may decide within skill authority and escalates only requirements, architecture or design changes affecting two or more software components. This delta affects acceptance/test sequencing within `chess-app` only and changes no requirement, architecture, design, API or stored data.

Keep all diagnostic test and build requirements. Amend `.204.4` to close after source/DD-APP-16 inspection, focused test source and evidence are present, formatting passes, and compiler attempts/diagnostics are captured honestly without suppressions. `.204.13` will execute the diagnostics focused suite and supported normal/test-support profiles after integration, together with the Core API and builder tests already assigned there. `.204.13` is already transitively downstream of `.204.4`; no dependency change is needed.

## Impact against B28

- No task, owner, dependency, estimate, API, runtime behavior, or design changes.
- `.204.4` remains 180 minutes; `.204.13` remains 210 minutes. Total effort and critical path are unchanged; only test/build execution is reassigned to the existing integration verification task.
- No completed implementation is invalidated. The 119/119 historical focused result remains valid for its earlier tree but does not substitute for the integrated rerun.
- This change is limited to `.204.4` and `.204.13`; no other component is affected.
- No Git commit/push or remote Dolt sync is proposed.

## Decision record

PM selected Option 1 under Brian's standing authority on 2026-12-07. Local B29 records the revised acceptance allocation. All diagnostic tests and supported build checks remain mandatory in `.204.13`.
