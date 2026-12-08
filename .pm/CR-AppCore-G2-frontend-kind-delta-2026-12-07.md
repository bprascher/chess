# CR-AppCore-G2 interface delta: export FrontEndKind

**Status:** APPROVED and BASELINED B25 on 2026-12-07  
**Baseline:** B25, modifying local B24  
**Decision:** option 1 approved by Brian  
**Affected work:** `.3.204.3`, SDD IFP-APP-06; no source implementation has started for `.204.3`.

## Decision requested

Should B25 add `FrontEndKind` to the exact curated `chess-app` root export list and update `.204.3` to implement and test that export? Recommendation: **option 1**.

## Evidence

- SDD §11.10.1 / IFP-APP-01 defines `CoreConfig.front_end: FrontEndKind` and `FrontEndKind::{Cli, Server, Desktop}`. The front-end kind is required to select `StoreOptions.process.kind`.
- IFP-APP-06 §4.7.1 states that the root `pub use` list is exact. It lists `CoreConfig` but omits `FrontEndKind`.
- The omission makes the specified configuration unusable as a consumer-facing Rust API, while adding the missing name changes the exact public surface.
- SWE `.3.204.3` detected this before making source edits and is blocked. Independent SA review confirms the conflict and recommends a B25 change request: [review artifact](CR-AppCore-G2-work/front-end-kind-interface-review-2026-12-07.md).
- The prior B24 CR `.3.205` approved only `StoreUnavailableCause` and `BackupFailureCause`; it does not authorize adding `FrontEndKind`.

## Options

1. **Recommended: add `FrontEndKind` to IFP-APP-06 and `.204.3` acceptance.** Add an SA-owned SDD amendment before `.204.3` resumes. Preserve the existing enum name, variants, field shape, and runtime behavior. Estimated delta: 15 SA minutes, based on the narrow SDD edit and evidence task; no additional SWE task because `.204.3` already owns the API implementation. No other task, dependency, gate, autonomy, or runtime behavior changes.
2. **Defer the public Core API work.** Keep `.204.3` blocked and leave the inconsistent contract unresolved until a later interface revision. This avoids an immediate public-surface change but blocks Core error/config implementation and its dependents.
3. **Revise the configuration interface.** Replace `CoreConfig.front_end: FrontEndKind` with another representation or alter the config shape. This is broader than option 1, changes consumer construction, and requires a new SA proposal and review; no alternative shape is recommended by the current evidence.

## Proposed B25 change

- Add `FrontEndKind` to the IFP-APP-06 row for the Core public types.
- Amend `.204.3` acceptance to require the named public `FrontEndKind` matching IFP-APP-01, plus compile/API coverage for all three variants.
- Add one deferred SA task under CR `.3.206` to amend SDD §11.10.1/IFP-APP-06 and record evidence. Make `.204.3` depend on that accepted amendment.
- Keep `.204.4` and all other B24 task scope and estimates unchanged. `.204.17` remains the final human G2 review gate.

## Impact against B24

- B24's local baseline branch and snapshot remain intact; B25 would add the CR, decision, and SA amendment task, and amend `.204.3` acceptance/dependency.
- Adds an estimated 15 minutes before `.204.3`; B24's estimated total of approximately 43.8–69.0 agent hours including 20% contingency becomes approximately 44.1–69.3 hours. The critical path remains the SA amendment → `.204.3` → dependent Core API integration tasks. This is a small extension within the existing contingency.
- No completed code is invalidated. `.204.3` has made no source edits. `.204.4`'s diagnostics work is unaffected.
- No crate dependency, stored format, wire protocol, cause variant, or runtime behavior changes.
- No remote Dolt sync, Git commit, or push is proposed.

## Recommendation

Approve option 1. It makes the already specified `CoreConfig` constructible through the exact curated API with one named export, without changing the field type or its variants. The SA review independently confirms the mismatch. Confidence: high.

## Approval record

Brian replied “Approve option 1 (Recommended)” on 2026-12-07. B25 records the approved public export delta, adds the SA task `.3.206.3`, and makes `.3.204.3` depend on that amendment. Local Dolt branch `baseline-b25` points to commit `g4qh7fmg`; snapshot `.pm/baseline-b25.jsonl` contains 621 issues. B24 remains preserved. No remote Dolt sync, Git commit, or push.
