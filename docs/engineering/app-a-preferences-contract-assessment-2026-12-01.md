# App A Preferences contract and max-think provenance assessment

Date: 2026-12-01  
Baseline: B8  
Work item: `chess-a0r.3.91`  
Mode: architecture decision assessment, read-only  
Stance: System Architect (not a gate approver)  
Skills: `architecture-governance`, `data-architecture`, `interface-contracts`, `decision-records`, `architecture-evaluation`

## Result

The reviewed B8 material already authorizes the architecture needed to implement this behavior: `Preferences` is a domain-owned value type; the application can use `serde_json`; Store persists and returns opaque JSON text; and the max-think limit comes from the owning `FrontEndSession`'s active Player preferences. **No new G2 dependency edge or public API decision is indicated.** The current code does not yet implement that contract.

However, the exact `Preferences` field representation, JSON keys/types/defaults, serialized representation/ceiling, absence semantics, version tag, and behavior for unsupported versions are not concretely specified. ASM-APP-16 does specify that any positive integer milliseconds is accepted and a value above the computer personality limit has no effect; it does not state a finite upper bound or serialized ceiling. The App SDD records the missing field list as OQ-DOM-004 and says it is not a G2 question. These remaining contract gaps must be resolved by the app owner and Systems Engineer as OQ-DOM-004 directs. The exact persisted shape and compatibility behavior must be presented for Brian's applicable G3 acceptance under GATE-114 before treating the stored format as accepted; do not silently invent defaults, absence behavior, serialization limits, or version policy.

## Scope and assumptions

This assesses only the provenance and contract for App A's maximum engine think time. It does not review the rest of `.3.12`, approve GATE-114, or amend any baseline document. Assumptions: App A is a local application; preference data is user configuration, not a safety-critical control; Brian is the decision authority for the project human gates. Validate the latter two against the project's gate plan if the criticality or authority assignment changes.

## Contract evidence

| Concern | Baseline evidence | Finding |
|---|---|---|
| Preference owner | SDD-chess-app DD-APP-07 (§4.3), §5.1, and DD-APP-11; SDD-chess-domain D-50 and OQ-DOM-004 (§ domain OQ section) | `Preferences` is domain-owned. The active profile preference is from the Player selected by the owning `FrontEndSession`; `select_profile(player)` sets that session's active player. It must not be sourced from a process-global or unrelated front end. |
| Setting concept | SDD-chess-app DD-APP-07 | The listed settings include maximum engine think time. The SDD calls for typed `Preferences`, versioned blob, and `deny_unknown_fields`; invalid values are rejected. This identifies intent, not an executable schema. |
| Concrete schema | SDD-chess-domain OQ-DOM-004; SDD-chess-app ASM-APP-16 (`docs/design/SDD-chess-app.md:1615`) | No domain `Preferences` definition/field list exists in the SDD. ASM-APP-16 specifies acceptance of any positive integer milliseconds and no effect above the computer personality limit. It leaves the serialized representation/ceiling, default, and absence semantics open. Exact keys/types and concrete version marker/unsupported-version behavior are also absent. OQ-DOM-004 assigns the field list/defaults to the app owner and Systems Engineer and says this is not a G2 question. |
| Store boundary | SDD-chess-store preferences schema/API; `crates/chess-store/src/store.rs` `get_preferences`; `crates/chess-store/src/repo/player.rs` | Store stores JSON text with a JSON-syntax validity check and returns `Option<String>`. `None` represents an existing Player without a preferences row. Store does not own typed preference semantics. |
| Allowed dependencies | `docs/architecture.md` §§3.2–3.4 and dependency table; SDD-chess-app §4.4 and OQ-APP-008 | `serde_json` is already admitted for `chess-app`, pinned in the architecture, and OQ-APP-008 records the dependency lookup as answered. Its absence from the current `crates/chess-app/Cargo.toml` means the implementation edge has not yet been added, not that the edge needs a new G2 decision. Do not confuse this with the domain's deliberate lack of a `serde_json` dependency. |
| Current implementation | `crates/chess-domain/src/lib.rs`; `crates/chess-app/src/session.rs`, `setup.rs`, `gateway.rs`; manifests | No `Preferences` domain type or `FrontEndSession` implementation is present in the current source. `gateway.rs` has a private `ActiveProfile { max_think: Option<Duration> }`, but this alone does not establish provenance or persistence. Setup/session currently use `{}` as the initial preference blob. App manifest has no `serde_json` entry yet. Thus source does not currently satisfy the full preference path. |

The App SDD's `deny_unknown_fields` choice makes the missing version policy material: strict rejection is reasonable for one concrete version, but without a defined version field and migration/unsupported-version behavior the implementation cannot claim forward compatibility. The report does not infer a JSON format from Rust naming conventions. For max-think, the accepted value domain is already specified as positive integer milliseconds, capped in effect by the computer personality limit; the encoding/representable ceiling, preference default, and behavior when the preference is absent still require resolution.

## Options

| Option | Dependency/API/stored-format effect | Assessment |
|---|---|---|
| A. Complete the existing B8 contract (recommended) | Add the already-admitted `serde_json` use to `chess-app`; define the domain-owned type and its `ts-rs` representation per D-50; decode Store's raw JSON in App. No Store API, Store dependency, or DDL change. Record the exact blob/version behavior for G3 acceptance. | Aligns with current ownership and the explicit OQ-DOM-004 resolution path. Keeps preference provenance session-local. Preserve ASM-APP-16's positive-millisecond acceptance and personality-limit effect; resolve the still-open serialization ceiling, default, absence and version behavior. Confidence: High on architecture/dependency authorization; Medium on the final persisted contract pending its G3 review. |
| B. Defer max-think preference provenance | No dependency/API/stored-format changes; App cannot claim to implement the SDD behavior and the affected acceptance remains incomplete. | Valid fallback if owners cannot define the schema now. A hard-coded or absent profile value is not an equivalent implementation of the specified preference path. |
| C. Move typed preference ownership into Store | Would require changing the raw-string Store contract, likely adding a cross-crate type dependency or another shared interface, plus Store API/schema/versioning impact. | Outside B8's existing boundary. Requires a change request and applicable G2/G3 review. The evidence does not justify this extra coupling. |

## Architect recommendation and authorization boundary

Proceed with Option A within the boundaries below. Resolve OQ-DOM-004 with the app owner and Systems Engineer: field list, types, defaults, validation, serialized representation/ceiling, absence semantics, and a concrete version/unsupported-version policy. Preserve ASM-APP-16: any positive integer milliseconds is accepted, and values above the computer personality limit have no effect. Keep the domain type in `chess-domain`, keep JSON parsing in `chess-app`, keep Store's `Option<String>` contract opaque, and derive the private max-think value from the active Player owned by the relevant `FrontEndSession`.

**Within B8:** implement this already-approved ownership and dependency structure; add the admitted App `serde_json` dependency at the architecture-pinned version; add the domain Preferences type/derive after the assigned field list is settled; decode/validate the persisted value in App; preserve Store's current raw-string API and schema. These actions do not themselves approve a particular stored JSON shape.

**Requires Brian's applicable human decision:** acceptance of the concrete persisted JSON shape and its version/compatibility behavior at G3 as required by GATE-114. Any expansion or semantic change beyond the SDD's listed preference concepts, new Store schema/API or cross-crate contract, or a new dependency edge not already admitted must go through change control and its required gate. ASM-APP-16's accepted value domain and personality-limit effect are stated above; this assessment does not set an encoding ceiling, default, absence behavior, or migration rules.

## Risk-proportionate review

Architecture-governance screening estimate: R2, score 9 (blast radius 2, reversibility 2, novelty 1, regulation/safety 0, cost 1, data sensitivity 1, cross-component coupling 2). This is an architect estimate, not a measured score or project gate assignment. Persisted compatibility and the App/Domain/Store seam warrant a separate falsification pass; project-specific GATE-114 controls remain authoritative.

### [Review Board] Findings only

- **Major — schema cannot yet be implemented without invention.** The SDD describes fields and a versioned blob but provides no concrete field list/defaults, serialized representation/ceiling, absence semantics, or version behavior. ASM-APP-16 does specify acceptance of any positive integer milliseconds and that values above the computer personality limit have no effect. Require the owning App/Systems Engineering resolution and G3 review of the resulting stored shape.
- **Major — provenance is not implemented in current code.** A private `ActiveProfile` field exists, but the current source has no Preferences type or session ownership/wiring. Require evidence that the active player in the owning `FrontEndSession` supplies the max-think value.
- **Moderate — evolution behavior is underspecified.** `deny_unknown_fields` plus an unspecified version marker leaves malformed, unknown-version, and future-field behavior unclear. Require explicit rejection/default/migration behavior and round-trip fixtures before accepting persistence.
- **Minor — dependency status can be misclassified.** App's manifest lacks the admitted `serde_json` edge today, but architecture and SDD already record it. Reviewers should distinguish incomplete implementation from a new architecture dependency decision.

Lightweight ATAM: the sensitivity point is stored-format strictness/version behavior; the trade-off is early detection of invalid data versus forward compatibility. The risk is reduced by an explicit version policy and tests for missing row/defaults, valid round-trip, malformed JSON, unknown fields, and unsupported versions. No test results are asserted here. A fitness function for the top scenario is: for each supported Preferences version, save then reload a value and obtain the same validated domain value; reject malformed/unsupported values through the specified App error path without calling the engine with an invented limit.

No ADR is recorded: this assessment finds the high-level ownership/dependency direction already in B8, while the concrete schema decision is not yet specified and must be brought through the designated human gate. This report does not claim human sign-off.

## Limits and references

Exact source references: `docs/design/SDD-chess-app.md` DD-APP-07, §§4.3/5.1, DD-APP-11, §4.4, OQ-APP-008, ASM-APP-16 (`:1615`); `docs/design/SDD-chess-domain.md` D-50 and OQ-DOM-004; `docs/design/SDD-chess-store.md` preferences table/API; `docs/architecture.md` §§3.2–3.4 and dependency table; `docs/engineering/gates/GATE-114-chess-app-A.md`; current `crates/chess-app/Cargo.toml`, `crates/chess-app/src/{gateway,session,setup}.rs`, `crates/chess-domain/src/lib.rs`, and `crates/chess-store/src/{store.rs,repo/player.rs}`. Related prior preliminary report: `docs/engineering/app-a-gateway-interface-trace-2026-12-01.md`; its assertion that the detail is purely private is incomplete because domain OQ-DOM-004 leaves the type field list/defaults open, though it correctly identifies the session owner and does not require a public API change.

Not analyzed: runtime behavior, complete App A conformance, source tests, JSON migration implementation, or acceptance of GATE-114. No source or design-baseline files were modified. No Mermaid diagram was needed.
