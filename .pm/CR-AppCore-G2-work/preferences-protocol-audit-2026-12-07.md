# Preferences protocol contract audit

**Date:** 2026-12-07 (America/Chicago)  
**Scope:** Preferences only; approved B32/B33/B34 App Core protocol and `.204.8` readiness  
**Verdict:** Exact `Preferences` protocol type is **not yet implementable** from the accepted contract. Unrelated fixed protocol types may proceed.

## Evidence: what is accepted

- B32 specifies `UpdatePreferences { player_id: PlayerId, preferences: Preferences }` as whole replacement and preserves `GetPreferences { player_id }`; the later accepted B33 set does not define or amend the `Preferences` internals. The SDD records those wrappers and `GetPreferences` reply `{ preferences: Preferences }` (§11.11.1 line 1907, §11.11.2 line 1940, §11.11.4 line 1987).
- D-50 fixes ownership and implementation direction: `Preferences` is a `chess-domain` value type with `ts-rs` derive; architecture rejects duplicating the type in App. App’s already-admitted `serde_json` edge owns JSON parsing; Store remains an opaque JSON-text boundary (SDD-chess-domain §3.4 line 284; `.pm` assessment `docs/engineering/app-a-preferences-contract-assessment-2026-12-01.md` §§Result, Contract evidence).
- Requirements UI-1 (§requirements.md lines 810–833) establish eight concepts: default opponent category, board theme, piece theme, GUI color theme, default side/color, legal-move hints, coordinate orientation/flip, and maximum engine think time. UI-1 excludes default input method, confirm-move, and sound settings. It requires per-Player persistence and defaults for new Players, but does not specify the full value schema.
- The app SDD §5.1 / DD-APP-07 line 1085 describes those concepts as a versioned blob with `deny_unknown_fields`, rejects invalid values, and labels the think-time bounds as unstated there. Existing ASM-APP-16 and UI-1 Q69 clarify max-think semantics: any positive integer milliseconds is accepted; a value above the computer personality limit has no further effect; active watching profile applies in c–c and engine analysis only in h–h (§11.3 / line 1615; requirements line 827). There is no sourced upper bound, default, or absence rule for that field.

## Still unresolved: OQ-DOM-004

SDD-chess-domain §3.4 line 284 states `Preferences` is not defined and its field list is open. OQ-DOM-004 line 1259 assigns the field list/defaults to App owner and SE, then the domain SDD will add the entity. Its note “Not a G2 question” predates the B32 catalog’s explicit cross-front-end command/reply use; it does not provide the missing type.

The Systems Engineering field register (`docs/engineering/app-preferences-field-register-2026-12-01.md`, v0.1 proposal, Baseline B8) is not approved design. It proposes candidate keys/types, but marks defaults TBR for seven fields; only color theme `System` is sourced as default. Candidate theme IDs/types, default category, default side, boolean defaults/polarity, and their JSON/TS encodings are not settled. For max-think it correctly leaves maximum representation/ceiling, default, and absent-value semantics open. It also reserves JSON shape, version location/value, malformed/missing/unknown-field/unsupported-version behavior, and migration policy to G3/GATE-114 acceptance. The closed Beads task `.3.92` delivered this register as SE input only; it did not resolve OQ-DOM-004 or approve persisted shape.

## Implementability and decision boundary

`.204.8` cannot produce an exact serializable Rust/JSON/TypeScript `Preferences` protocol contract from B32/B33/B34: the enum payload can reference the name `Preferences`, but the type itself has no accepted members or representation, and no domain type currently exists in source. A placeholder, generic JSON value, inferred field keys, or a copied App DTO would invent the public schema and/or violate D-50. The surrounding command/query/reply wrappers are exact; only the inner type and its encoding are missing.

No architecture/dependency change is indicated: the approved ownership and data path already admit a domain value type, `ts-rs`, App JSON codec, and Store opaque string. However, choosing exact public fields/defaults and their wire representation changes a protocol type consumed by CLI, server, and desktop. Under Brian’s standing decision rule, that cross-component design choice requires Brian’s decision. The persisted JSON/version/compatibility format is also explicitly reserved for the existing G3/GATE-114 human acceptance. Thus `.204.8` may continue its other accepted shapes, but must hold `Preferences` definition/serialization and any claim of a complete preferences schema until OQ-DOM-004 proposals are completed and the applicable cross-component/G3 decisions are recorded.

No SDD or source edits were made. No tests were run; this was a read-only contract audit.
