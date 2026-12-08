# B25 `.206.3` — FrontEndKind curated export

**Status:** SDD amendment applied; PM verification pending.  
**Baseline:** B25, local only.  
**Decision:** Brian approved CR `.3.206` option 1; decision `.3.206.2` is closed.  
**Scope:** Add the already specified `FrontEndKind` to the exact IFP-APP-06 root export list.

## [Architect] Amendment record

IFP-APP-01 already specifies `CoreConfig.front_end: FrontEndKind` and variants `Cli`, `Server`, and `Desktop`. B25 approves making that type available through IFP-APP-06. The only interface table change is adding `FrontEndKind` to the Core API export row. The §4.7.1/§11.10.1 field type and enum variants remain unchanged. A dated CR-206/B25 row records the amendment in section 14.

No source, dependency, protocol, or runtime behavior was changed. The final human G2 gate `.204.17` is not passed by this documentation task.

## Changed files

- `docs/design/SDD-chess-app.md`: adds `FrontEndKind` to the IFP-APP-06 root export row; adds the CR-206/B25 change-log entry.
- `.pm/CR-AppCore-G2-work/front-end-kind-sdd-amendment-evidence.md`: this evidence record.

## [RAN] Validation

- Read decision `.3.206.2`: closed with Brian's approval of option 1.
- Read program metadata: `baseline_current=B25`; local branch `baseline-b25` exists.
- Read `.pm/CR-AppCore-G2-frontend-kind-delta-2026-12-07.md`: it authorizes only the FrontEndKind export and the matching `.204.3` acceptance update.
- Assertions confirmed the IFP-APP-06 row contains `FrontEndKind`, IFP-APP-01 still has `pub front_end: FrontEndKind`, and §11.10.1 still defines `{Cli, Server, Desktop}`.
- `git diff --check -- docs/design/SDD-chess-app.md .pm/CR-AppCore-G2-work/front-end-kind-sdd-amendment-evidence.md`: exit 0.

## [Review]

Independent PM verification pending. No source implementation or tests were part of this documentation-only task.

## Not run / not analyzed

- No Rust source, Cargo manifest, runtime behavior, or tests were changed or evaluated.
- SWE implementation task `.204.3` and its API tests remain separately subject to PM verification.
- No commit, push, or remote Dolt sync was performed.
