# App Preferences Field Register

| Attribute | Value |
|---|---|
| Artifact ID | SE-APP-PREF-001 |
| Version | 0.1 (proposal) |
| Date | 2026-12-01 |
| Owner | Systems Engineering (proposal; not an approval) |
| Baseline | B8; GATE-114 stored-format decision remains reserved for G3 |
| Scope | Field semantics and candidate typed contract to resolve OQ-DOM-004 |

## Purpose and authority

This register supplies the Systems Engineering field semantics requested by `docs/design/SDD-chess-domain.md` OQ-DOM-004. It is an engineering proposal, not a change to a baselined requirement or design. The approved ownership direction remains: `Preferences` is a domain value type (D-50); App owns JSON parsing at the already-admitted `serde_json` edge; Store remains an opaque JSON-text boundary. This register does not approve the persisted JSON shape, version marker, migration rules, or GATE-114.

## Field register

“Sourced” describes semantics explicitly present in the cited baseline. “Proposal” identifies a candidate implementation value that still needs App-owner agreement and, where it affects persistence, G3 acceptance.

| UI-1 concept / candidate semantic key | Meaning and type proposal | Units / allowed range and validation | Default | Provenance and status |
|---|---|---|---|---|
| Default opponent category / `default_opponent_category` | `Category` enum; selects the category preselected in New Game. It is matched to computer Players' current labels, which follow Strict ratings. | Enum membership only; reject any value outside the domain enum. | **TBR**: no default category found in cited sources. | Meaning sourced from UI-1 and PLY-4. Key spelling/type encoding are proposals; domain `Category` is an existing concept. App owner must choose the default. |
| Board theme / `board_theme` | GUI board-theme identifier. Candidate type: closed enum/identifier corresponding to the shipped catalogue. Do not use CLI `BoardStyle` as a substitute. | Must resolve to a bundled board theme; reject unknown IDs. UI-3 requires at least 10 board themes and UI-7 contrast criteria. | **TBR**: no selected default theme found. | Setting and catalogue constraint sourced from UI-1/UI-3. Exact catalogue IDs/type/default are not specified by these sources. |
| Piece theme / `piece_theme` | GUI piece-set identifier, corresponding to the shipped, audited set catalogue. | Must resolve to a bundled piece set; reject unknown IDs. UI-3 requires at least 5 sets; UI-7 contrast applies. | **TBR**: no selected default found. | Setting and catalogue constraints sourced from UI-1/UI-3. Exact IDs/type/default are open. |
| GUI color theme / `color_theme` | GUI application color theme. Candidate enum includes `System`, `Light`, `Dark`, plus any other bundled choices. `System` follows system appearance and switches live on macOS appearance change. | Must be a supported bundled theme identifier; reject unknown IDs. UI-7 contrast applies. | `System` is **sourced** by architecture §6.2 as the default. | UI-1/UI-10 and architecture §6.2. Exact enum wire values remain a G3 stored-shape decision. |
| Default side/color / `default_color` | Domain `Orientation`/side value `White` or `Black`, used only to preselect the human's color in New Game setup; not board coordinate orientation. | Exactly White or Black. | **TBR**: no default side is stated in UI-1/GAME-1. | Meaning sourced by UI-1 and Q75; domain orientation vocabulary exists. Do not conflate with `coordinate_orientation`. App owner must choose default. |
| Show legal-move hints / `show_legal_move_hints` | Boolean controlling display of legal destinations/hints in the client. | Boolean only. | **TBR**: no default found. | Concept sourced from UI-1 and architecture §6.2 `BoardProps`; name/type/default are proposed. |
| Coordinate orientation / `coordinate_orientation` | Boolean flip setting controlling board coordinate orientation. It is separate from the selected game side. Candidate `true` means flipped. | Boolean only. Confirm the polarity (`true`=flipped) with App owner; preserve one consistent mapping to UI behavior. | **TBR**: architecture says coordinate display is on by default (GUI-3), but does not state coordinate-orientation flip default. Do not transfer that default. | Setting sourced from UI-1; coordinate display default from GUI-3 is not a default for this field. Polarity and default need App-owner confirmation. |
| Maximum engine think time / `max_engine_think_time_ms` | Optional positive integer upper limit in milliseconds. It may only shorten the computer's think time; it is a cap, not a target. Applies to the active/watching Player's profile in c–c, and to engine analysis only in h–h. | **Sourced lower bound:** integer `> 0` ms. A personality limit still caps actual time; a larger preference has no effect. **No upper preference bound is derivable** from UI-1, ENG-3, or ASM-APP-16. Representation ceiling and overflow behavior must be chosen explicitly. | **TBR**: no preference default is stated. ENG-3's “default ≤3 s at the top category on baseline Mac” is a computer performance requirement, not a user preference default. | Semantics/UI applicability from UI-1/Q69; positive integer milliseconds and personality-limit behavior from ASM-APP-16. DD-APP-07's note that bounds are unstated conflicts with ASM-APP-16 on the lower bound; upper bound remains absent. Presence/absence semantics are unresolved. |

### Maximum think-time decision required

The source gives a positive-integer-milliseconds domain, but gives no maximum accepted value, storage representation ceiling, overflow rule, or preference default. The engine's per-personality limit means an arbitrarily large preference is operationally ineffective, but that does not itself define a safe parse/serialization bound. App owner should select one of these policies for the G3 schema package:

| Option | Policy | Consequence |
|---|---|---|
| A (recommended for predictable representation) | Use `Option<NonZeroU32>` milliseconds; accept `1..=4,294,967,295`; reject zero and out-of-range values. | Bounded integer representation and straightforward TS number representation; very large accepted caps remain effectively unbounded relative to engine limits. This is a proposal, not a sourced bound. |
| B | Use `Option<NonZeroU64>` milliseconds with an explicit maximum `u64` and App/TS-safe conversion rule. | Larger range, but adds a representation/conversion issue; architecture D-50 cautions that no exposed 64-bit field exceed 2^53. |
| C | Choose a product-level finite maximum based on UI/engine behavior, after the App owner supplies the supported UI range. | Most meaningful validation, but requires a product value and evidence; none is derivable from current sources. |

For all options, decide whether absence means “no user override / use the existing engine/personality limit” or is disallowed in a fully materialized Preferences value. Current implementation's `Option<Duration>` and initial `{}` do not settle this contract. Recommend an optional override with a documented effective-default rule, but that recommendation requires App-owner confirmation and G3 acceptance.

## Decisions explicitly reserved for G3 / GATE-114

1. Exact persisted JSON object shape: key spellings, enum wire values, optional/null/omitted behavior, and whether defaults are materialized or supplied on read.
2. Version field name, type, initial version value, and whether the version is inside the JSON object or represented elsewhere.
3. Behavior for malformed JSON, missing fields, unknown fields, and unknown/unsupported versions: reject, migrate, or recover to defaults; error surface and preservation of the original blob.
4. Compatibility and migration policy between versions, including how `deny_unknown_fields` interacts with forward evolution.
5. Exact max-think accepted upper limit/representation and absent-value semantics; do not infer these from current `Option<Duration>` implementation.
6. Exact theme catalogue identifiers and compatibility behavior when a saved identifier is not in the current bundle.

These choices do not reopen B8's domain ownership or App JSON dependency path and do not request a new G2/dependency gate.

## Required App-owner input

Before the domain type and App codec are finalized, the App owner must provide or confirm:

1. Defaults for opponent category, board theme, piece theme, default side, legal-move hints, coordinate flip, and optional max-think override. Confirm `System` color theme as the default already stated in architecture.
2. The shipped board, piece, and color-theme identifiers, including the intended fallback/rejection behavior for a removed theme.
3. Whether coordinate flip `true` means Black-at-bottom (or other exact observable behavior), plus the default.
4. The max-think policy option above, including default/absence semantics and accepted maximum.
5. Whether the implementation consumes this register's candidate semantic types/keys, subject to G3 approval of the persisted shape.

## Testable implementation acceptance criteria

These are proposed acceptance checks for the App implementation and verification plan; they do not report tests executed.

| Criterion | Verification evidence expected | Trace |
|---|---|---|
| Every UI-1 preference concept has one typed domain field and an explicit default/effective-default behavior; no removed sound, confirm-move, or default-input setting exists. | Domain type review plus serialization/type fixtures; negative check for removed fields. | UI-1, DD-APP-07, OQ-DOM-004 |
| Each enum/identifier accepts supported values and rejects unsupported values through the specified App validation/error path. | Unit tests for each legal value and representative invalid value; assert `ValidationFailed{field, reason}` per DD-APP-07. | UI-1, DD-APP-07 |
| Boolean fields preserve their meaning and polarity through save/reload and immediately update the relevant UI behavior. | App/client integration tests for legal hints and coordinate flip; observable board/setup assertion. | UI-1, GUI-3 |
| Default opponent category and default side preselect New Game values, without changing the Player's category/identity or conflating side with coordinate orientation. | Setup integration tests for each field and distinct field values. | UI-1, GAME-1, PLY-4 |
| GUI theme fields resolve to bundled themes and meet the UI-7 contrast evidence; CLI settings expose no GUI-only themes. | Theme catalogue validation, contrast tests, and CLI settings test. | UI-1, UI-3, UI-7, UI-10 |
| Max think-time accepts exactly the approved positive integer domain; invalid values are rejected; effective search budget never exceeds either the preference cap or engine/personality/clock constraints. | Boundary tests at 0, 1, selected maximum, maximum+1; engine gateway test asserting resulting cap; no claim that larger values increase allotted think time. | UI-1, ENG-3, Q69, ASM-APP-16 |
| Max-think provenance is the active Player associated with the owning `FrontEndSession`; c–c uses watcher profile and h–h uses it only for analysis. | Session-scoped integration tests with two front ends/Players and both modes. | UI-1 Q69, DD-APP-07, SDD assessment `.3.91` |
| Preferences changed on web are respected by desktop for the same Player; changes take effect immediately and survive restart. | Cross-client persistence scenario for every field, including a restart boundary. | UI-1 |
| Missing row/default blob, malformed JSON, unknown fields, and unsupported version follow the G3-approved policy without silently changing the stored source value. | Codec tests and store/app integration fixtures for every approved case. | DD-APP-07, OQ-DOM-004, GATE-114 |

## Traceability and self-check

- **Upstream:** UI-1; UI-3/UI-7/UI-10; GAME-1; PLY-2/PLY-4; ENG-3; Q69/Q75; D-50; DD-APP-07; ASM-APP-16; OQ-DOM-004.
- **Downstream:** domain `Preferences` field definition and `ts-rs` type; App codec/validation and update path; setup defaults and UI application; Store remains raw JSON text; GATE-114 G3 schema/version/compatibility acceptance; UI-1 verification cases.
- **Unresolved/TBR:** seven user-facing defaults except color theme (System); exact GUI theme identifiers; coordinate-flip polarity; max-think upper bound and absence/default semantics; JSON version and compatibility policy.
- **Potential source conflict:** DD-APP-07 says think-time bounds are not stated upstream, while ASM-APP-16 explicitly gives any positive integer milliseconds and behavior above personality limit. This register treats ASM-APP-16 as the existing lower-bound/domain evidence and leaves the upper bound unresolved for reconciliation in the App SDD.
- **Self-check:** no baselined source text changed; no values presented as approved without a source; all eight UI-1 concepts mapped; removed preferences excluded; G3 decisions isolated; verification criteria are testable but no test execution is claimed.

## Assumptions, open items, questions, next step

**Assumptions**

- B8 ownership and dependency decisions remain authoritative as relayed in the task: domain owns the value type; App owns JSON decode/encode; Store remains opaque.
- Candidate semantic keys and Rust types are design proposals only.

**Open items (TBD/TBR/TBC)**

- TBR: all defaults except GUI color theme (`System`). Owner: App owner, with SE confirmation. Close before App type/codec acceptance.
- TBR: max-think maximum, representation and absent-value semantics. Owner: App owner; human decision at G3 if it changes persisted contract.
- TBR: concrete stored shape, version and compatibility policy. Owner: App owner; G3/GATE-114.
- TBR: theme identifiers and coordinate-flip polarity. Owner: App owner.

**Questions for you**

- No additional question is needed to hand this proposal to the App owner. The explicit inputs listed above remain required before implementation is treated as conforming.

**Next step**

App owner reviews the field/default proposals and selects the max-think policy; SE reconciles DD-APP-07 with ASM-APP-16; then the concrete persisted shape and version behavior go to G3 under GATE-114. This artifact does not itself authorize or approve that shape.
