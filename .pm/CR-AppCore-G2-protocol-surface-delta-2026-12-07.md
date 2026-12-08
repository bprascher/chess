# CR-AppCore-G2 protocol surface delta — proposed B32 modification to B31

**Status:** APPROVED by Brian 2026-12-07; local B32 baseline in progress. This approval authorizes the schema amendment and implementation only after the SDD amendment is independently reviewed and B32 is recorded.  
**Scope:** Proposed B32 delta to B31: minimum public Part A schema needed to implement `.3.204.8`, including `GameSnapshot` nested player/ply fields, `DeleteVariation` request identity, all Command/Query request shapes, reply payloads not otherwise specified, remaining event payloads, and exact root exports for Rust and generated TypeScript consumers.  
**Consumers:** `chess-cli`, `chess-server`, and `desktop/src-tauri`. Any choice below that changes a wire field, variant, payload meaning, or consumer-visible export is a public contract change across these three components and requires Brian's decision under the standing rule.  
**No runtime behavior is proposed.** The proposals only settle names and shapes for already described data.

## Decision requested

Approve or return the proposed schema choices in Sections 2–6. In particular, the open public-contract choices are:

1. the player and ply projection in `GameSnapshot`;
2. whether `DeleteVariation` identifies the line by SAN moves or exact PGN text;
3. the minimal DTO fields for remaining replies/events;
4. adding the consumer-needed protocol helper types to the exact IFP-APP-06 root export list.

The artifact is not self-approved. If approved, the SDD owner should record the accepted delta in the next local baseline before implementation relies on it.

## Evidence and contract boundary

| Source | Evidence used |
|---|---|
| `docs/architecture.md` §5.1 (protocol table) | Command, Query, Event names; `GameSnapshot` semantic contents; selected event fields; `GetGameAnalysis` summary; typed move shapes. |
| `docs/design/SDD-chess-app.md` DD-APP-03, IFP-APP-02/03/06, DD-APP-12, §11.5 | Adjacent-tag serialization; `EventEnvelope`; wire envelope; fixed `GameSnapshot` fields; exact curated export list; the SAN-list/DeleteVariation conflict; typed-move, export and ECO shapes. |
| `docs/design/SDD-chess-store.md` 3.7.2 and D-134 | Domain/storage query result fields; variation identity `(game, from_ply, pgn)`, exact text equality and `delete_variation(...)->bool`. Store rows are evidence for data available, not automatically the public DTO. |
| `docs/design/SDD-chess-cli.md` and `SDD-chess-server.md` | Concrete consumer needs: stats/history/list tables, game rendering and post-game analysis, global event notifications; server forwards `Reply` and events unchanged. |
| Current Rust source | `chess-domain::PlyRecord`, `GameView`, stats types; `chess-store::PlayerRecord`, `GameAnalysis`, `MoveEvalRow`; `chess-engine::EngineError`; current `protocol/contract.rs` helper types. Source is implementation evidence, not authority to silently expand the approved public contract. |

Serialization remains as specified by DD-APP-03: serde with adjacent tag (`kind`, `body`), deny unknown fields on inbound types, millisecond values and counts constrained to safe TS numbers, UUID identifiers as strings, and no `Option<Option<_>>`.

## 1. Already fixed protocol items

These require no design choice in this change. This is a bounded inventory of relevant Part A contract names, not a restatement of every operation's business rules.

### 1.1 Fully specified envelope and helper shapes

| Item | Fixed shape/semantics |
|---|---|
| Request/event frame | `{id?, kind, body}`. Request `id` on command/query/subscribe/unsubscribe/subscribe_global; echoed by result/error. Hello/event have no id. |
| `EventEnvelope` | `{game_id, seq, event}`; game stream has game id and gap-free per-game sequence; global stream has null game id and strictly increasing per-subscription sequence that may gap. |
| Hello | `{protocol_version}`. |
| `MalformedFrameReason` | `bad_json`, `unknown_kind`, `unknown_field`, `before_hello`; malformed input returns `MalformedFrame{reason}` and transport closes. |
| `ParsedMove` | `{uci, san}`; UCI lower-case long algebraic, SAN canonical for position. |
| Typed move failures | `IllegalMove{reason}` for understood text matching no legal move; `ParseError` tagged by kind. PGN/FEN fields `{game_index,line,col,reason}`; move reason's exact detail cases are in DD-APP-03: empty/too_long/syntax have no extras, lowercase_piece has suggestion, promotion_required has choices, ambiguous has canonical SAN candidates. `StalePosition{live_ply}` is the stale live-ply response. |
| `ExportedFile` | `{name,media_type,content}`; content is `Bytes{base64}` or `Saved{path}`. Tauri rewrites to Saved after writing; a failed write returns `ExportWriteFailed{cause}` with the listed cause codes. |
| ECO import helpers | `EcoResolutions` and `EcoMismatch` use D-59 shapes and `ImportPgn{file,on_duplicate,eco?}`, `ResolveImport{import_id,eco}`, `CancelImport{import_id}`. |
| `ProtocolError` | `{code,message,details}`; codes/catalogue and message privacy rules are specified in §6/DD-APP-04. |
| `GameSnapshot` fixed top-level semantics | Carries setup, players, every ply with SAN/UCI/FEN/timestamp/clock-after-move, current-ply legal moves `{uci,san}`, `ClockSync`, state, `ActionKind[] allowed_actions`, and `seq`. Degraded snapshots hold clock values with null `running_side` and reduce allowed actions per D-89. |
| Reply variant naming | One reply variant per Command and Query, named the same as its request. This only fixes names; it does not fix payloads. |

### 1.2 Protocol names from architecture §5.1

**Commands:** `RegisterPlayer`, `RenamePlayer`, `ArchivePlayer`, `UpdatePreferences`, `GenerateComputerPlayers`, `StartGame`, `ResumeGame`, `DetachGame`, `MakeMove`, `Takeback`, `OfferDraw`, `RespondDraw`, `Resign`, `Pause`, `Resume`, `Step`, `SetMoveDelay`, `Abort`, `CancelEngine`, `RetryEngine`, `VoidUnreadableGame`, `ImportPgn`, `ImportFen`, `PreviewDataImport`, `ApplyDataImport`, `CreateFreshStore`, `RestoreBackup`, `SaveVariation`, `DeleteVariation`, `StopAnalysis`, `SelectProfile`, `ResetPlayerData`; app additions `ResolveImport`, `CancelImport`.

**Queries:** `ListUnfinishedGames`, `ListPlayers`, `GetPreferences`, `GetPlayerStats`, `GetRatingHistory`, `ListGames`, `GetGame`, `GetGameAnalysis`, `ExportPgn`, `ExportData`, `LegalMoves`, `ParseMove`, `Analyze`.

**Events:** `GameSnapshot`, `MoveApplied`, `EngineThinking`, `ClockSync`, `TakebackApplied`, `DrawOffered`, `DrawDeclined`, `PauseChanged`, `GameEnded`, `GameVoided`, `RatingsUpdated`, `GameSuspended`, `StoreBacklog`, `AnalysisProgress`, `EngineUnavailable`, `EngineRecovered`, `LeaseLost`, `ServerStopping`.

DD-APP-03 and architecture §5.1 fix names and selected fields but not complete typed member schemas for the entire list. In particular, a listed bare event name is not evidence that its payload is unit-shaped.

## 2. Command and Query request-shape inventory

**Legend:** “Fixed” lists only fields/types/semantics explicitly fixed by architecture or accepted SDD text. Where the source only gives a name or prose purpose, the recommended row is a proposal. `X` means this decision changes the public wire schema for CLI/server/desktop and needs Brian's decision. All command/query types are wire-visible; even a locally obvious struct layout is a public-contract choice if it changes JSON/TS fields.

### 2.1 Commands

`game_id` is recommended on every game-scoped operation per AMD-6/IFP-APP-06. `ply` is a stale-command guard where specified, not the mutation target. The architecture's duplicate `ArchivePlayer` spelling is retained below as a source ambiguity.

| Command | Fixed request fields/semantics | Unresolved request fields or semantics | Minimum recommended request shape | Cross-front-end choice? |
|---|---|---|---|---|
| `RegisterPlayer` | Name/category operation; Player validation and five-category constraint in DD-APP-07. | Exact serialized field names and category type are not written on the §5.1 row. | `{name:String, category:Category}` | X |
| `RenamePlayer` | Rename a Player; name validation rules fixed. | Player selector field spelling/type. | `{player_id:PlayerId, name:String}` | X |
| `ArchivePlayer` | Archive action; confirmation required by UI-12; §5.1 also has `ArchivePlayer{confirmed}`. | Whether one command combines id+confirmed or there are two variants (the table repeats the name). | One variant `{player_id, confirmed}`; do not encode two same-name variants. | X |
| `UpdatePreferences` | Preferences is a named domain wire type. | Exact target and whole-replacement/patch behavior. | `{player_id:PlayerId, preferences:Preferences}` (whole replacement). | X |
| `GenerateComputerPlayers` | `{category,count}` fixed in architecture. | Bounds/validation may be service rules; field types inherit Category and a nonnegative count. | `{category:Category,count:u32}` | X |
| `StartGame` | `{game_uuid, GameSetup}` fixed; no start timestamp (D-84). | Whether nested setup is named field `setup` or flattened; §5.1 uses positional notation. | `{game_uuid:Uuid, setup:GameSetup}` | X |
| `ResumeGame` | Session-resume purpose; game-scoped. | Exact selector field spelling. | `{game_id:GameId}` | X |
| `DetachGame` | Session detach; game-scoped. | Exact selector field spelling. | `{game_id:GameId}` | X |
| `MakeMove` | `{game_id,ply,mv}` fixed; `ply` stale guard, `mv` UCI only. | Integer TS override already general. | Preserve exact fields; `ply:u32`, `mv:String` UCI. | X |
| `Takeback` | `{game_id,ply}` fixed; `ply` stale guard and core computes target (not caller-supplied `to_ply`). | None material. | Preserve exact fields. | X |
| `OfferDraw` | Game-scoped draw offer. | No exact fields; side is derivable from game turn. | `{game_id:GameId}` | X |
| `RespondDraw` | `{accept}` named in §5.1; game-scoped. | Whether game_id explicit and whether response side is inferred. | `{game_id:GameId,accept:bool}` | X |
| `Resign` | `{side,confirmed}` fixed; side selected in prompt; confirmation policy. | Game id implicit vs explicit. | `{game_id:GameId,side:Side,confirmed:bool}` | X |
| `Pause` | Game-scoped action. | Target game field not printed in abbreviated §5.1. | `{game_id:GameId}` | X |
| `Resume` | Has both session-resume and game action uses; §5.1 lists it among commands. | Whether this means resume game session or resume paused game; same variant name collision. | **Do not finalize until disambiguated.** Recommend distinguish `ResumeGame{game_id}` (session registry) from `Resume{game_id}` (paused match); this preserves the existing two names in list but their exact relation needs SDD clarification. | X |
| `Step` | Game-scoped, computer step semantics in ENG-5. | Exact game selector. | `{game_id:GameId}` | X |
| `SetMoveDelay` | Move delay control; CLI uses `{0}` for headless engine speed. | Game id and unit/type/allowed range. | `{game_id:GameId,delay_ms:u32}` (milliseconds; verify against current implementation contract before acceptance). | X |
| `Abort` | `{confirmed}` fixed; cvc watcher only. | Game selector not explicit on row. | `{game_id:GameId,confirmed:bool}` | X |
| `CancelEngine` | Meaning “move now” fixed. | Game selector not explicit. | `{game_id:GameId}` | X |
| `RetryEngine` | Retry after failure; game-scoped. | Game selector not explicit. | `{game_id:GameId}` | X |
| `VoidUnreadableGame` | `{game_id}` fixed; offer dialog itself is confirmation, no extra confirmation. | None material. | Preserve exact field. | X |
| `ImportPgn` | `file`, `on_duplicate`; D-59 adds optional `eco`; FileRef encoding fixed. | Exact duplicate policy enum values are described in import design but request field Rust name/type needs matching. | `{file:FileRef,on_duplicate:DuplicatePolicy,eco?:EcoResolutions}` | X |
| `ResolveImport` | `{import_id,eco}` fixed; PGN only. | Exact ID newtype representation follows UUID-string general rule. | Preserve fields. | X |
| `CancelImport` | `{import_id}` fixed; PGN only; repeated cancel no-op. | Exact ID newtype representation follows UUID-string rule. | Preserve field. | X |
| `ImportFen` | FEN validated/normalized; no game is created or stored. | FEN field name and whether command includes any other settings. | `{fen:String}` | X |
| `PreviewDataImport` | `{file}` fixed; archive returns conflicts; file is FileRef. | None material. | Preserve field. | X |
| `ApplyDataImport` | `{plan,confirmed}`; D-59 adds `eco`; archive is stateless and reapplied from file/hash; field semantics documented. | Exact plan representation and names/enum values. | `{plan:ImportPlan,confirmed:bool,eco:EcoResolutions}` with `plan` containing file and conflict decisions, as accepted import design defines. `eco` can be optional only if exact backward compatibility is intentional; current app SDD says it travels in request. | X |
| `CreateFreshStore` | Recovery-only command. | Whether confirmation/report is a request field. | Empty request `{}`; recovery dialog is separate and does not add a field absent requirement. | X |
| `RestoreBackup` | `{confirmed}` fixed; recovery-only. | Backup selection/path—backup semantics say no dialog/plugin, exact source selection not repeated in §5.1. | `{confirmed:bool}` if backup source is fixed by recovery design; otherwise blocker: define the source before implementation. | X |
| `SaveVariation` | Carries `game_id`; variation has anchor and SAN line; service replays and stores canonical PGN; idempotent key. | Exact anchor/line field names not stated in architecture. | `{game_id,from_ply,moves:Vec<String>}` SAN sequence; reply can return saved line metadata only if consumer uses it. | X |
| `DeleteVariation` | Carries `game_id`; store identity `(game,from_ply,pgn)`; §11.5 leaves wire choice open. | SAN sequence vs exact canonical PGN text; see Section 4. | Recommended `{game_id,from_ply,moves:Vec<String>}`; alternative `{game_id,from_ply,pgn:String}`. | X |
| `StopAnalysis` | `{game_id}` fixed by AMD-6. | Whether `purpose`/analysis-kind selector is needed to distinguish live/what-if/postgame. | `{game_id}` minimum; stop the analysis associated with that game, as existing name implies. | X |
| `SelectProfile` | `{player_id}` fixed; profile eligibility rules elsewhere. | None material. | Preserve field. | X |
| `ResetPlayerData` | `{player_id,confirmed,void_game_ids}` fixed; human Players only; unconfirmed lists games, confirmation echoes list. | No unresolved payload. | Preserve fields exactly. | X |

**Request-shape cautions:** `Resume` name collision and `ArchivePlayer` duplicate listing are design ambiguities rather than permission to invent another variant. `SetMoveDelay` units and `ApplyDataImport.plan` structure should be resolved from the already accepted service/CLI implementation notes before code; this package proposes a shape but does not claim those details were previously approved. All wire choices are cross-front-end because same `Command` is used in process, WebSocket, and Tauri IPC.

### 2.2 Queries

| Query | Fixed request fields/semantics | Unresolved request fields or semantics | Minimum recommended request shape | Cross-front-end choice? |
|---|---|---|---|---|
| `ListUnfinishedGames` | `{player_id}` fixed; resume list. | None material. | Preserve `{player_id:PlayerId}`. | X |
| `ListPlayers` | `{kind,include_archived}` fixed. | Whether kind can be absent/all; §5.1 notation suggests a value. | `{kind:Option<PlayerKind>,include_archived:bool}` only if “all” is supported; otherwise required `kind:PlayerKind`. Recommend explicit `Option` after confirming frontend calls. | X |
| `GetPreferences` | `{player_id}` fixed. | None material. | Preserve `{player_id:PlayerId}`. | X |
| `GetPlayerStats` | Player-scoped; stats domains own W/L/D, mode/color/opponent, avg length/time, Elo tracks; app design operation says `(player)`. | §5.1 omits `player_id`; reset-window track inputs may be implicit. | `{player_id:PlayerId}`; no client predicate/window fields unless app SDD explicitly requires them. | X |
| `GetRatingHistory` | App design says `GetRatingHistory(player)`; domain supports per-track history and reset window. | Architecture row omits all fields. Track parameter and window are not explicit. | `{player_id:PlayerId,track:Track}`; reset window applied by service, not caller. If screens need both tracks at once, use `{player_id}` and return both; the exact choice is an open contract decision. | X |
| `ListGames` | `{filter}` fixed as a concept; history includes voided/aborted/imported/custom-start and markers. | Filter members, optional player, pagination/order are not complete wire schema. | `{filter:GameFilter}` where minimum fields `{player_id?,status?,limit?}` are proposed; default order is store's stable start order. Do not add pagination cursor without a requirement. | X |
| `GetGame` | App design says game id and returns move list, tags, ECO/opening name, variations. | Architecture omits fields; whether request named `game_id` and scope of snapshot vs historical record. | `{game_id:GameId}`; reply projection must include the listed app-design fields, plus GameSnapshot where required. | X |
| `GetGameAnalysis` | `{game_id}` fixed; returns stored eval rows, job state, evaluated/total. | No additional request selector. | Preserve `{game_id:GameId}`. | X |
| `ExportPgn` | Export shape fixed; export query name. | Scope/filter (game id, whole history, output target). | `{game_id:GameId}` for one game's PGN, plus optional `destination:FileRef` only for in-process CLI `--output`; exact export scope needs CLI use-case confirmation. | X |
| `ExportData` | Export shape fixed; archive export. | Whether any scope/options exist; output target. | Empty request `{}` with optional CLI-only `destination:FileRef` if required by existing command behavior. | X |
| `LegalMoves` | `{fen}` fixed. | None material. | Preserve `{fen:String}`. | X |
| `ParseMove` | `{game_id,ply,text}` fixed; stale behavior and response shapes fixed. | None material. | Preserve exact fields. | X |
| `Analyze` | `{purpose,fen,multipv}` in original architecture; amendment resolves `game_id` and `FreeAnalysis`; policy checked, can set `analysis_used`. | Exact complete discriminated purpose shape and multipv bounds. | `{purpose:AnalysisKind,game_id?,fen,multipv:u32}`; require game_id for Live/PostGame; allow no game_id for FreeAnalysis/WhatIf according to DD-APP-11. Preserve exact existing `AnalysisKind` variants; do not invent new ones here. | X |

`ListPlayers.kind` optionality, `GetRatingHistory` track multiplicity, `ListGames.filter`, `ExportPgn` scope, and `Analyze.purpose` exact tagged structure remain unresolved after reading the approved references. The listed minimums are recommendations, not derivations. If the current CLI/desktop caller evidence cannot settle them, Brian's choice is required before fixing those request contracts.

## 3. Proposed `GameSnapshot` nested DTO fields

### 3.1 Minimum recommendation

```rust
pub struct GameSnapshot {
    pub setup: GameSetup,
    pub players: GamePlayersSnapshot,
    pub plies: Vec<PlySnapshot>,
    pub legal_moves: Vec<LegalMove>,
    pub clocks: ClockSync,
    pub state: GameState,
    pub allowed_actions: Vec<ActionKind>,
    pub seq: u64,
}

pub struct GamePlayersSnapshot {
    pub white: PlayerSnapshot,
    pub black: PlayerSnapshot,
}

pub struct PlayerSnapshot {
    pub player_id: PlayerId,
    pub name: String,
    pub kind: PlayerKind,
}

pub struct PlySnapshot {
    pub san: String,
    pub uci: String,
    pub fen: String,
    pub timestamp: WallMs,
    pub clocks: ClockSync,
}

pub struct LegalMove { pub uci: String, pub san: String }
```

The declaration is a proposed wire projection, not an already approved Rust signature. In particular, `GameState` and `ClockSync` should reuse the existing domain types where their serde/TS representation matches the fixed contract.

### 3.2 Field provenance

| Proposed field | Evidence already fixed | New choice in this proposal |
|---|---|---|
| `setup: GameSetup` | Snapshot carries setup; `GameSetup` is a named domain wire value in IFP-APP-06. | None beyond the spelling already used by the SDD. |
| `players` | Snapshot carries players; game has white and black seats and front ends render both. Current domain/store types use `PlayerId`, `PlayerKind`, name and computer category data. | A nested `GamePlayersSnapshot` with fixed `white`/`black` slots; per-seat fields are only id, name, kind. `kind` supports CLI's human/computer distinction. Category is omitted from the minimum because no snapshot-specific requirement demands it. |
| `plies` | Every ply is present with SAN, UCI, FEN after move, timestamp, and clock after move. Domain `PlyRecord` currently has `ply`, `mv`, `san`, `fen_after`, `think_ms`, optional `clocks_after`, and `played_at`. | Expose `san`, `uci`, `fen`, `timestamp`, `clocks` under these wire names. Omit ordinal because list order is chronological and the domain record has an ordinal; add only if a frontend use site needs random indexing by explicit ply. Choose `WallMs` and `ClockSync` representation for wall-clock stamp and after-move clocks. |
| `legal_moves` | Exact current-ply semantics and `{uci,san}` fields fixed in DD-APP-03. | A named Rust `LegalMove` helper struct is a local schema organization choice; making it a public root export is a separate export choice (Section 6). |
| `clocks` | Exact domain `ClockSync` shape `{white_ms,black_ms,running_side,as_of}`; non-optional also for untimed games. | None, provided the domain representation serializes to the fixed shape. |
| `state` | Snapshot carries state; game view has a domain `GameState`. | Reuse that exact domain enum rather than create a second vocabulary. |
| `allowed_actions` | Exact domain `ActionKind[]`; frontend follows it. | No new values or behavior. |
| `seq` | Sequence semantics fixed by event envelope and snapshot rules. | Do not duplicate sequence inside the nested DTO; preserve top-level field as specified. |

### 3.3 Viable alternative

Players could instead be `Vec<PlayerSnapshot>` where each item has `side: Side` and the player fields. This is more extensible if non-chess seats are introduced, but adds a side discriminator and permits malformed missing/duplicate-side snapshots. The fixed white/black object is recommended for chess's two fixed seats and has the smaller validation surface. Both representations change the public JSON and TS contract for CLI/server/desktop; Brian's approval is required.

For plies, an explicit `ply: u32` is a viable addition. The domain record already has it, but the approved snapshot description only requires “every ply” and does not require an explicit ordinal. The ordered vector is the minimum; adding `ply` is an additive public field, still a contract choice, and should be done only if consumers demonstrate a need. `think_ms` is intentionally excluded: the approved snapshot requirement asks for the timestamp and clock after move, not think duration.

## 4. Proposed `DeleteVariation` payload

### 4.1 Minimum recommendation

```rust
DeleteVariation { game_id: GameId, from_ply: u32, moves: Vec<String> }
```

`moves` is the SAN sequence from the anchor position. The service replays the sequence and regenerates the canonical one-line PGN text used as the store key. This follows DD-APP-12 and ASM-APP-11, which describe a SAN list from an anchor and say the service replays it. It avoids making clients author store canonicalization text.

### 4.2 Evidence versus design choice

| Item | Evidence | Proposed choice |
|---|---|---|
| `game_id` | Every game-scoped command carries game id (AMD-6 / IFP-APP-06); store key includes game. | Exact field spelling is already the app's general game-scope convention. |
| anchor | Store key uses `from_ply`; variations are anchored at a main-line ply. | Wire field `from_ply: u32`. |
| line identity | DD-APP-12/ASM-APP-11 say SAN move list; §11.5 says payload shape is app's choice and explicitly leaves SAN-list vs exact returned text unresolved. | Use `moves: Vec<String>` of SAN and reconstruct canonical text in AnalysisService. |
| delete result | Store returns bool, false for absent key while game exists; unknown game is NotFound. | Reply `DeleteVariation { deleted: bool }` is a proposed way to expose the existing bool. Alternative is unit success and hiding false; recommendation is preserve bool because it conveys store result without new behavior. |

The SDD is inconsistent: DD-APP-12/ASM-APP-11 give a preferred SAN-list description, but §11.5 explicitly retains the protocol choice as open. Store D-134 fixes exact-text identity `(game, from_ply, pgn)` but does not require `pgn` to cross the frontend boundary.

### 4.3 Material alternative

```rust
DeleteVariation { game_id: GameId, from_ply: u32, pgn: String }
```

This sends the exact canonical PGN string that GetGame returned, aligning directly with store identity and avoiding replay during deletion. It requires clients to preserve/send canonical text and couples the request to text formatting. No `variation_id` is evidenced or approved; adding one would require a distinct design and likely persistence changes.

Choosing either wire shape changes the public contract across all three front ends. Brian's approval is required.

## 5. Reply and event payloads not fully specified

### 5.1 Reply baseline rule

The approved SDD fixes one same-named Reply variant per Command and Query. For operations with no described result data, the minimum proposal is a same-named unit/empty-body acknowledgement (`{}` under the existing tagged representation). Do not invent a resource return merely to mirror an internal Store method. Queries that existing front ends render need typed fields.

The following DTO recommendations reuse existing domain/store types' meanings but define *new wire projections* with explicit names. They do not make persistence rows themselves public.

| Reply variant | Minimum proposed payload | Evidence already fixed | New design choices / alternatives |
|---|---|---|---|
| `ListUnfinishedGames` | `{games: Vec<GameListItem>}`; item `{game_id, opponent_id, opponent_name, mode, started_at, ply}` | Resume-list purpose in architecture §4.4/§5.1; CLI displays resume list. Store can list unfinished games. | Exact fields and DTO name are proposed. Alternative return full Game summaries, but larger and duplicates GetGame. |
| `ListPlayers` | `{players: Vec<PlayerListItem>}`; item `{player_id,name,kind,category?,archived}` | Query filters `kind/include_archived`; CLI resolves player name and tests `kind == human`; domain/store PlayerRecord has id/name/kind/category/archive. | Projection names and inclusion of optional category/archive are proposed. Recommend include both because filtering and player tables need them. Avoid ELO/roster fields until a UI requirement calls for them. |
| `GetPreferences` | `{preferences: Preferences}` | Named `Preferences` wire type and query purpose. | Wrapper named `preferences` proposed; direct Preferences body is alternative. |
| `GetPlayerStats` | `{stats: PlayerStats}` | Domain owns aggregate; CLI shows tables, empty state and averages. Domain `PlayerStats` fields are fully defined in source/SDD-domain. | Public app reply wrapper proposed; export/reuse domain DTO where TS tags are fixed. No additional calculated fields. |
| `GetRatingHistory` | `{points: Vec<RatingPoint>}` | Domain `RatingPoint` fields and order `(at,id)`; chart baseline and series are needed. | Wrapper is proposed; include requested player/track only if query is parameterized in app SDD. Do not include duplicated latest-rating summary. |
| `ListGames` | `{games: Vec<GameListItem>}` | `ListGames{filter}`; CLI table and game selection require game id; store rows include game summary and CLI assumes id from result. | Exact filter and list DTO fields remain open. Minimum recommendation `{game_id,started_at,status,mode,white_id,black_id,white_name,black_name,result,plies,custom_start}`; evidence supports those facts from store/domain, but exact public selection is new design. Alternative is a key-only page with GetGame per selection; chatty and insufficient for current CLI table. |
| `GetGame` | `{game: GameSnapshot}` | Snapshot carries enough to render/rewind; query name exists; current clients need game state/history. | Reusing GameSnapshot as GetGame payload is proposed; alternative separate GameDetails duplicates schema and risks drift. If GetGame includes variations or persistent metadata, those are not currently fixed and must not be inferred. |
| `GetGameAnalysis` | `{analysis: GameAnalysis}`; analysis `{evals:[MoveEval],job?,evaluated,total}`; `MoveEval` fields `{ply,cp?,mate?,best_uci?,cp_loss?,flag?,depth?,engine_version}` | Architecture explicitly specifies eval rows, job state, evaluated and total counts; Store SDD gives row fields and `JobState`. CLI needs “n of N plies evaluated.” | Wrapper/member names and exposure of all stored eval columns are proposed; recommend exactly store result fields with `game_id` omitted from each eval because the query scopes it. Alternative summary-only omits eval data, contradicting “stored evals.” |
| `ExportPgn`, `ExportData` | `{file: ExportedFile}` | Exact ExportedFile shape fixed. | Wrapper vs direct ExportedFile is a Rust organization choice only if JSON body stays same; use direct `ExportedFile` body to minimize nesting. |
| `LegalMoves` | `{moves: Vec<LegalMove>}` | Legal move meaning/fields fixed for current snapshot; query `{fen}`. | Shared helper reuse proposed; request may return existing domain order. |
| `ParseMove` | Exact success and error alternatives in Section 1.1. | Fixed. | None. |
| `Analyze` | `{accepted: bool}` or empty acknowledgement | Query purpose/FEN/multipv and may set analysis_used; no report fields promised. | Recommend unit acknowledgement; async results/progress arrive via event and GetGameAnalysis. A job id would be new behavior and is not proposed. |
| Commands with confirmation/selection lists | Empty success unless SDD explicitly specifies data; `ResetPlayerData` confirmation data remains the named `void_game_ids` behavior. | ConfirmationRequired and reset list semantics fixed. | Do not return Store internals or duplicate state unless existing UI uses it. |

**Open field notes:** `ListUnfinishedGames`, `ListGames` and `GetGame` have insufficiently precise current consumer requirements to derive the exact columns above. The recommended field lists are the minimum practical projection based on CLI rendering needs and existing domain/store data; they are public design proposals and require Brian's approval. Detailed SDD may narrow them before approval if implementation consumer evidence says fewer fields suffice.

### 5.2 Event payloads

| Event | Fixed today | Minimum recommendation / unresolved |
|---|---|---|
| `MoveApplied` | `{ply,san,uci,fen,clocks,allowed_actions}`. | Already sufficiently specified; use same types/semantics as snapshot. |
| `EngineThinking` | `side`. | Fully specified. |
| `ClockSync` | Domain `ClockSync` fields and semantics. | Fully specified. |
| `TakebackApplied` | `{to_ply}`. | Fully specified. |
| `PauseChanged` | `{paused}`. | Fully specified. |
| `GameEnded` | `{result,reason,elo_changes}`; app flow also has `offer_analysis:true`; delayed Elo update is represented by pending changes then `RatingsUpdated`. | Recommend `{result,reason,elo_changes: Option<EloChanges>,offer_analysis: bool}`. `result`, `reason`, pending update, and offer-analysis semantics are evidenced in app DD-APP-11. Exact `EloChanges` fields need to be based on domain finalize output; minimum `{white: EloDelta, black: EloDelta}` with each `{before,after,delta}` is a proposal. Alternatives: carry just before/after pairs, or omit Elo values and rely on RatingsUpdated/query; latter loses the immediate end screen detail if required by CLI/UI. Public choice. |
| `GameVoided` | `{game_id,reason,reset_player_id?}`; unreadable reason specified. | Sufficient for leaving game screen and showing why. Preserve optional reset player. |
| `StoreBacklog` | `{records}`; emitted after backlog status threshold (architecture). | `records` is not fully typed/defined in inspected protocol text. Recommend `{records: u32}` pending queued/apply batches, not age: the name is count and architecture has distinct backlog age threshold. Confirm whether it means records or batches; safer alternative rename to `pending_batches` is a public field change. Existing token `records` should be retained if no requirement change is approved. |
| `AnalysisProgress` | Event exists, includes game id inside payload for global stream; UI/CLI show evaluated / total. | Recommend `{game_id,evaluated,total}` with safe integer counts. Current engine progress includes current-line info, but no front-end requirement requires it. Whether it is live-only vs stored-job progress is described, exact fields are not. |
| `EngineUnavailable` | `cause` enum fixed: `spawn_failed`, `crashed`, `handshake_timeout`, `search_deadline`, `illegal_move`; clock/retry behavior fixed. | Recommend `{cause}` only; do not include raw engine output, paths or `EngineError`. |
| `EngineRecovered` | Recovery after retry is described; event name exists. | Recommend `{}` (unit event), as no consumer needs details. Adding cause/engine instance is unnecessary design. |
| `DrawOffered`, `DrawDeclined`, `RatingsUpdated`, `GameSuspended`, `LeaseLost`, `ServerStopping` | Names and some semantics only; `ServerStopping` is a notification; `RatingsUpdated` follows deferred Elo finalization. | Recommend unit payload for DrawOffered/DrawDeclined/GameSuspended/ServerStopping only if consumers already know game from stream; but event names have no explicit side/result data. `RatingsUpdated` needs `{game_id}` or player IDs? D-53 says global event names affected game inside event; minimum `{game_id}`. `LeaseLost` needs `{game_id}` for registry/session discrimination. These payload decisions remain proposals because no complete fields are approved. Do not add reason/detail absent use. |

The events in the last two rows are not conclusively unit events simply because the architecture writes bare names. The proposed minimum uses existing stream addressing and consumer actions; all added fields are public contract choices.

## 6. Exact root exports for protocol and generated TypeScript

IFP-APP-06 says the root `pub use` set is exact and no glob re-exports. It already lists `Command`, `Query`, `Reply`, `Event`, `EventEnvelope`, `GameSnapshot`, `ProtocolError`, `ErrorCode`, envelope encode/decode, and `check_version` for all front ends. It does not list every helper nested in those public types.

### 6.1 Recommended additional named items

Add the following names to the exact `chess_app` root export table if the Rust front ends pattern-match or construct these values:

- Snapshot DTOs: `GamePlayersSnapshot`, `PlayerSnapshot`, `PlySnapshot`, `LegalMove`.
- Reply DTOs proposed above: `PlayerListItem`, `GameListItem`, `MoveEval`, `GameAnalysis`, `EloChanges`, `EloDelta` (and only other DTO types selected in Section 4).
- Existing public protocol helpers used in command/reply signatures or consumer matching: `ParsedMove`, `FileRef`, `ExportedFile`, `ExportedFileContent`, `EcoResolutions`, `EcoMismatch`.
- Error/detail helpers only if consumers match their variants: `MalformedFrameReason` is transport/server implementation and can remain private; `Hello` likewise can stay private if frames are only handled by envelope helpers. `LegalMove` must be exported if CLI or desktop patterns on its fields; otherwise it can remain nested in a public protocol object and be represented in generated TS.
- Public domain types referenced directly in fields (`GameState`, `ActionKind`, `ClockSync`, `Side`, `PlayerKind`, `PlayerId`, `GameId`, `WallMs`, `GameSetup`, `Preferences`, `PlayerStats`, `RatingPoint`, `Category`, etc.) only as needed to make field types nameable. Prefer app-owned protocol DTOs over exporting lower-level types that are not already in IFP-APP-06.

`chess-server` primarily forwards serde values and should not need to inspect nested fields. The CLI and desktop UI do inspect fields and generated TypeScript must contain the selected public wire schema. The root export table's purpose is consumer access; TypeScript generation itself follows DD-APP-03's export path, but exact helper definitions must be reachable to that exporter. Existing protocol helper source in `crates/chess-app/src/protocol/contract.rs` currently defines `ParsedMove`, `FileRef`, `ExportedFileContent`, `ExportedFile`, `Hello`, and `MalformedFrameReason`; that source does not itself settle public root exports.

### 6.2 Alternatives and consequence

| Option | Effect |
|---|---|
| A. Export every named helper in a public Command/Query/Reply/Event schema (recommended for consumer-used DTOs) | Clear public API and generated TS reachability; enlarges curated API and causes a cross-component contract delta. |
| B. Keep helpers private under the protocol module, with only opaque `Command`/`Reply`/`Event` plus serialization functions at crate root | Smaller Rust API, but Rust consumers cannot pattern-match or construct payload fields; only viable if they treat protocol values opaquely and UI uses generated TS independently. Existing CLI/UI consumer behavior must be checked against this constraint. |
| C. Export a single opaque `ProtocolMessage`/JSON value and remove typed consumer access | Materially different contract/API redesign and runtime validation implications; not minimum, not recommended. |

Recommend A for only the DTOs that CLI/desktop actually consume, not indiscriminately for implementation helpers. The precise additions depend on the accepted field schema and should be made as one exact table delta. Any root export change affects all three front ends and requires Brian's decision.

## 7. Explicitly not proposed

- No new protocol version, behavior, command, query, event, or error code.
- No change to state transition, sequence, idempotency, confirmation, file transfer, or error-mapping semantics.
- No persistence schema or Store API leakage; store/domain types are evidence for projection fields only.
- No `VariationRef`/opaque variation id.
- No raw engine diagnostics in the public contract.
- No root export of test seams, Store handles, or lower-level implementation types.
- No changes to requirements or architecture in this proposal itself.

## 8. Decision record for Brian

**Decision:** Brian approved the proposed schema package on 2026-12-07. Recorded at Beads issue `chess-a0r.3.213.1`; CR `chess-a0r.3.213`. The accepted recommendations below are the authorized public contract delta. No implementation may rely on these fields until the SDD amendment and independent review are complete and local B32 is baselined.

For each item, mark **Approve**, **Return with direction**, or **Defer**:

| Choice | Proposed default | Status |
|---|---|---|
| Snapshot player shape and minimum fields | `{white,black}` with `{player_id,name,kind}` each | Approved by Brian 2026-12-07 |
| Snapshot ply shape | ordered list `{san,uci,fen,timestamp,clocks}`; no redundant ordinal | Approved by Brian 2026-12-07 |
| Delete variation identity | `{game_id,from_ply,moves:Vec<SAN>}`; derive canonical PGN internally | Approved by Brian 2026-12-07 |
| Delete reply | `{deleted: bool}` to preserve store's `Ok(false)` result | Approved by Brian 2026-12-07 |
| Query reply projections | use Section 5.1 DTO field proposals and avoid persistence-row leakage | Approved by Brian 2026-12-07 |
| Underspecified event payloads | use Section 5.2 minimums; no diagnostics | Approved by Brian 2026-12-07 |
| Root exports | exact consumer-used DTO/helper list from Section 6.1 | Approved by Brian 2026-12-07 |

**Review gate:** public interface decision with three consumers; architecture governance tier is at least R2 by cross-component coupling. This proposal is not the independent review or approval. The named human decision-maker is Brian Prascher.  
**Next action after decision:** PM records the approved delta in the local baseline, then SWE implements the accepted schema and tests the Rust/TS contract against it. Any rejected or deferred choice remains blocked for the affected public payload only; independent unambiguous protocol work can continue.
