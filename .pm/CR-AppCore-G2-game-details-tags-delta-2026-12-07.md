# B34 decision package — `GameDetails.tags` wire schema

**Status:** APPROVED — Option A; local B34 baseline recorded 2026-12-07 (America/Chicago).  
**Date:** 2026-12-07 (America/Chicago)  
**Finding:** FND-2143-01, `.pm/CR-AppCore-G2-work/b33-sdd-independent-review.md`  
**Parent baseline:** B33 / CR-AppCore-G2, approved `.3.214.1`  
**Consumers:** CLI, server, desktop/Tauri.  
**Scope:** Define only the type, field names, serialized form, ordering, nullability, and curated export for the `GameDetails.tags` member. No runtime behavior or Store schema change is proposed.

## Decision requested

**Decision record:** Brian approved Alternative A on 2026-12-07: app-owned `GameTag{name,value}`; required non-null `Vec<GameTag>`; canonical PGN header order; ECO/Opening remain separate; `GameTag` is root-exported. Recorded in `chess-a0r.3.215.2`. The SDD amendment passed independent review in `.pm/CR-AppCore-G2-work/b34-sdd-independent-review.md`, and local B34 is recorded in `.pm/B34-baseline-record-2026-12-07.md`. Protocol implementation is now authorized only through the B34 tasks and dependencies.

The original decision request and alternatives below are retained as the review history.

Choose one of the three wire contracts in §3. Each is implementable without exposing `chess_store::GameTagRow`. The choice changes the shared public protocol consumed by three components, so Brian's approval is required under the standing decision rule. A single decision can close FND-2143-01: approve one Rust/JSON/TypeScript shape, its ordering and nullability, and the corresponding IFP-APP-06 export. The SDD owner can then update §11.11 and its change log; implementation remains gated on independent review and local baseline.

## Finding and evidence

FND-2143-01 reports that accepted B33 `GameDetails{snapshot,tags,eco?,opening_name?,variations}` does not define the `tags` type, members, or serialization shape. The approved package does not select that missing shape; the current SDD also has no exported type consumers can name.

| Evidence | What it establishes |
|---|---|
| `.pm/CR-AppCore-G2-work/b33-sdd-independent-review.md`, FND-2143-01 | The schema gap blocks `.204.8`; decision must not be silently inferred from the approved B32/B33 packages. |
| `.pm/CR-AppCore-G2-protocol-unresolved-B33-2026-12-07.md` §B, row `GetGame reply shape` | Approves the outer `GameDetails{snapshot,tags,eco?,opening_name?,variations}` projection and says optionality follows stored data; leaves inner `tags` unspecified. |
| `docs/design/SDD-chess-app.md` §11.11.3, current lines 1964, 1976; IFP-APP-06 lines 421–423 | The current `tags` member has no type; there is no exported `GameTag` or `PgnTags`. The amendment currently identifies the field only as the existing PGN tag projection. |
| `docs/design/SDD-chess-app.md` DD-APP-14, lines 1203–1209 | `GetGame` is an app read model returning move list, tags, ECO/opening name, and variations. `StatsService` maps store rows to DTOs; it does not expose persistence rows. |
| `crates/chess-store/src/rowio.rs:40–46`; `crates/chess-store/src/repo/rowio.rs:142–158` | `GameTagRow` is `{game:GameId,name:String,value:String}` and documents a `GAME_TAG` persistence row for a PGN tag with no `GAME` column. The query returns only those rows and orders by `name`. The `game` member is a storage key and must not cross the protocol. |
| `docs/design/SDD-chess-store.md`, schema lines 364–365; `docs/design/SDD-chess-store.md` export description around line 1100 | `GAME_TAG` has `(game_id,name,value)` with `(game_id,name)` as key; Store export treats `GameTagRow` as a row type. This is not the `GetGame` wire DTO. |
| `crates/chess-rules/src/pgn/mod.rs:294–310` | `PgnTags` is a rules-owned struct: `event`, `site`, `date:PgnDate`, `round`, `white`, `black`, `time_control:Option<TimeControl>`, `termination:Option<Termination>`, and `extras:BTreeMap<String,String>`. It represents the Seven Tag Roster minus `Result`, typed standard tags and extras; `SetUp`/`FEN` are represented by the start position. `ECO`/`Opening` are not written by this PGN type. |
| `crates/chess-rules/src/pgn/mod.rs:386–445, 532–565` | Canonical PGN output orders the Seven Tag Roster as `Event, Site, Date, Round, White, Black, Result`; remaining written tags are sorted by bytewise tag name. It excludes `ECO` and `Opening` from extras. |
| `crates/chess-rules/src/pgn/mod.rs:157–184, 230–280` | `PgnDate` stores optional numeric parts with private fields; `TimeControl` stores seconds and optional increment; `Termination` has `Normal`, `TimeForfeit`, `Abandoned`. These nested types currently have no serde/`ts-rs` wire schema in their declarations. |
| `docs/design/SDD-ui.md` DD-UI-8, line 466; `docs/design/SDD-chess-cli.md` DD-CLI-4 / History screen (around line 468) | UI and CLI use `GetGame` for selected History detail and export. No exact tag rendering order or client projection is specified. |
| `docs/design/SDD-chess-server.md` command forwarding contract, line 459; B32 package evidence table | The server forwards typed protocol values unchanged; this is a shared protocol decision, not a server-only mapping. |
| `docs/design/SDD-desktop-tauri.md` protocol pass-through contract, around line 384 | Desktop/Tauri passes app protocol values through and keeps no import/game-detail state; its consumer contract follows the same public schema. |

**Boundary:** `GameDetails` already separates `eco` and `opening_name`; an option must state whether `tags` includes the canonical PGN header only (which may duplicate other displayed fields) or contains just extra PGN tags. No option exposes the Store row's `game` key.

## Alternatives

### A. App-owned ordered name/value projection — recommended

```rust
pub struct GameTag {
    pub name: String,
    pub value: String,
}

pub struct GameDetails {
    // existing fields
    pub tags: Vec<GameTag>,
}
```

- **Meaning:** the canonical PGN header tag pairs for the selected game, excluding `ECO` and `Opening` because those are the separate `eco` and `opening_name` members. `Result` remains represented in the header according to the canonical PGN writer. Each name and value is a string, preserving PGN spellings and values without bringing PGN parser types into the public API.
- **JSON/serde:** `"tags":[{"name":"Event","value":"…"},…]`; `tags` is always present. Array ordering is the canonical writer order: Seven Tag Roster (`Event`, `Site`, `Date`, `Round`, `White`, `Black`, `Result`), followed by the remaining written header names in bytewise ascending UTF-8 order, matching `write_pgn`. Every entry has non-null `name` and `value`; no tag is represented as `null`. A game with no optional headers still has its required roster entries, including the PGN writer's normal unknown-value text where applicable.
- **TypeScript:**

  ```ts
  export interface GameTag { name: string; value: string }
  export interface GameDetails { /* existing fields */ tags: GameTag[] }
  ```

- **Exports:** add only app-owned `GameTag` to the protocol row of IFP-APP-06. No Store or rules value type is re-exported.
- **Trade-off:** smallest stable frontend contract with explicit deterministic ordering. `StatsService` must assemble the projection from the existing game data and tag rows. The ordered list duplicates values already available through `snapshot`, `eco`, or `opening_name` in a few cases, but makes the accepted `tags` member independently usable and consistent with PGN export ordering.

### B. Re-export the rules-owned `PgnTags` type

```rust
pub struct GameDetails {
    // existing fields
    pub tags: PgnTags,
}
```

- **Meaning and fields:** reuse `PgnTags` directly: `event`, `site`, `date`, `round`, `white`, `black`, optional `time_control`, optional `termination`, and `extras`. The existing type excludes `Result`, `SetUp` and `FEN` from its fields; `Result` is on the game, and the start position carries setup/FEN semantics. `eco` and `opening_name` stay separate.
- **JSON/serde and TS:** **not currently defined.** `PgnTags`, `PgnDate`, `TimeControl`, and `Termination` have no serde/`ts-rs` derives in their current declarations. A decision for this option must also select their public JSON/TS encodings and null behavior. One concrete mapping could serialize `date` as its `YYYY.MM.DD` text and `time_control` as its existing `seconds[+increment]` text, with `termination` as the existing PGN text (`normal`, `time forfeit`, `abandoned`); optional values would be JSON `null` and TS `string | null`. `extras` would be an object of string values with bytewise-sorted names. The Seven Tag Roster strings are required. That mapping is an additional wire contract, not already supplied by `PgnTags`.
- **Ordering:** JSON object member order has no semantic meaning; `extras` has deterministic bytewise key ordering in Rust but a JavaScript consumer must sort keys before display. PGN writer order remains separate.
- **Exports:** IFP-APP-06 would need `PgnTags`, `PgnDate`, `TimeControl`, and `Termination` (or app wrappers for all of them), plus serialization/TypeScript support in `chess-rules` or a projection layer.
- **Trade-off:** semantically rich named fields and direct reuse of a PGN model. It creates coupling from the public protocol to `chess-rules`, widens the exact root export set, and requires deciding and implementing serialization for currently non-wire types. It also cannot be copied to the wire unchanged today.

### C. App-owned map of tag name to value

```rust
pub struct GameDetails {
    // existing fields
    pub tags: BTreeMap<String, String>,
}
```

- **Meaning:** same canonical header tag set as Alternative A, excluding the separately named `ECO` and `Opening`; names and values are strings.
- **JSON/serde:** `"tags":{"Event":"…","Site":"…",...}`; required object, never null; missing optional tags are absent keys. Keys are emitted in bytewise ascending order by `BTreeMap`; JSON consumers should treat the object as unordered and sort names explicitly when displaying.
- **TypeScript:** `tags: Record<string, string>` (or `Readonly<Record<string,string>>` for immutable client state).
- **Exports:** no helper DTO is needed beyond the existing `GameDetails` export.
- **Trade-off:** smallest type surface and easy lookup by name. It loses an explicit protocol ordering and makes iteration order a client choice; it cannot represent repeated names if future input accepts them. Current Store key uniqueness is per game/name, but that persistence constraint should not become a permanent wire assumption without an explicit contract decision.

Returning `Vec<GameTagRow>` directly is excluded: it would expose the storage-only `game` field and couple frontend protocol shape to `chess-store` row I/O. Returning `PgnTags` under an app alias without defining its JSON/TS form does not resolve FND-2143-01.

## Recommendation

Recommend **Alternative A**, the app-owned `Vec<GameTag>` name/value projection. Confidence: **Medium**. It aligns with the existing `GameDetails.tags` name and the canonical PGN output already required by `DD-APP-15`, gives clients a predictable order, and avoids making store or rules structs part of the frontend API. The cost is a small app-side projection and duplicated string data already present elsewhere in the read model.

For Alternative A, the proposed exact decision is:

1. `GameTag { name: String, value: String }` is app-owned and root-exported.
2. `GameDetails.tags: Vec<GameTag>` is required and non-null. It contains canonical PGN header pairs excluding `ECO` and `Opening`, which remain in their existing dedicated `eco` and `opening_name` members.
3. Each pair has required, non-null string fields. Standard roster entries follow `Event, Site, Date, Round, White, Black, Result`; all remaining header tag names follow bytewise ascending UTF-8 order. No row includes `game`, storage IDs, or SQL-derived values.
4. TypeScript shape is `GameTag[]`; no nullable tag fields or optional `tags` member.

This is a recommendation for Brian to accept or redirect, not an approved decision. If accepted, append the exact type and export to the SDD amendment and record a B34 local baseline before `.204.8` uses it.

## Decision boundary and next action

This choice changes a single protocol field and its exported helper across CLI, server, and desktop; it does not change requirements, runtime behavior, persistence, or component boundaries. It is one bounded human decision. On approval, the SDD owner updates `GameDetails`, IFP-APP-06, and the CR-214/B33 change trace; an independent reviewer then verifies the correction against FND-2143-01. If Brian selects B or C, the selected package must specify its exact serialization and TS form before baseline.

## Not analyzed

- No source files were edited, and no generated TypeScript, runtime serialization, or implementation tests were run.
- No broader `GetGame` fields or B32/B33 decisions were reopened.
- This package does not amend the accepted baseline or close FND-2143-01.
