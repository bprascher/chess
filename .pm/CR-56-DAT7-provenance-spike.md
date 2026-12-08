# DAT-7 Store-ahead provenance spike

| Field | Value |
|---|---|
| Tracker | `chess-w7n.4` (draft B35 CR) |
| Mode | Read-only source/schema/fixture investigation |
| Skills | `swe-governance`; `interface-extraction`; `failure-mode-analysis` |
| System | Rust workspace, `chess-store` recovery and its App/domain consumer |
| Requirement | DAT-7 / CR-54 U1 / V54-05 |
| Gate classification | Analysis only: no design, interface, data, or source change proposed here. Any recovery implementation remains cross-component G2/G3 and human-approved. |
| Status | Complete; no code, tests, SDD, requirements, or baseline were changed. |

## Question and conclusion

Can current Store state, a journal, backup/archive files, migrations, or checked-in fixtures independently prove the ordered acknowledged event history needed to accept a Store-ahead run after App/domain replay rejects a journal record?

**Conclusion: no independent provenance oracle is present in the current schema or the inspected recovery paths.** The database records a per-game high-water `journal_seq` plus a projected `MOVE` row per ply. The move row carries chess data and optional clocks/time, but no source journal sequence, event identity, acknowledgment evidence, or provenance link. Existing recovery can therefore show that some records were applied to the Store; it cannot show that a Store-ahead move was semantically accepted before an invalid journal record was applied. [OBS `crates/chess-store/migrations/0001_init.sql:40-61,78-84`; `crates/chess-store/src/api.rs:100-144`; `crates/chess-store/src/repo/game.rs:148-183`]

This is a negative result about the present implementation and repository evidence, not proof that no external historical artifact could ever exist. A genuine earlier backup or separately retained journal may help a case-specific reconstruction, but neither the current schema nor test fixtures establish that such evidence exists or that it proves every event needed for full replay. [INF]

## Evidence

### 1. The Store projection does not carry per-move provenance

- The sole checked-in migration is `0001_init.sql`. `game` has a `journal_seq` column; `move` is keyed by `(game_id, ply)` and stores `san`, `uci`, `fen_after`, optional `think_ms`, clocks, and `played_at`. It has no journal sequence, event ID, source digest, accepted flag, or link to a source record. [OBS `crates/chess-store/migrations/0001_init.sql:40-61,78-84`; `rg --files crates/chess-store/migrations` returned only `0001_init.sql`]
- `GameRecord` exposes only one `journal_seq` for the game; `MoveRow` has no record sequence or source field. [OBS `crates/chess-store/src/api.rs:100-144`]
- The read query selects the projected move fields ordered by ply and reconstructs `MoveRow`; it cannot return a source sequence or evidence pointer that the schema does not store. [OBS `crates/chess-store/src/repo/game.rs:148-183`]
- `apply_records` applies each journal record and sets `game.journal_seq` to the maximum of the existing value and batch last sequence in the same transaction. `write_move` copies the move payload fields into the projected row, not its record `seq`. This is evidence of Store application order at game granularity, not proof of semantic validation or independent acknowledgment for each move. [OBS `crates/chess-store/src/repo/apply.rs:89-153,321-378`]

### 2. Recovery can synthesize a new journal from the projection

- The reconciler compares folded journal moves with Store rows. Its documented damaged-run rule keeps the longer Store run when the common plies agree; it does not consult a per-row provenance source. [OBS `crates/chess-store/src/journal/reconcile.rs:1-13,158-205`]
- When the plan's source is `Store`, `build_rebased` emits new `Move` records from stored rows, using row `played_at` or a prior timestamp and defaulting missing `think_ms` to zero. These newly synthesized records are a serialization of the projection; they are not independent evidence of the original ordered event stream. [OBS `crates/chess-store/src/journal/rebase.rs:1-18,120-165`]
- The existing `journal_seq` is changed to the new rebased file's last sequence during rebase. It can therefore describe a Store/rebase reconciliation sequence rather than preserving the original per-move source sequence. [OBS `crates/chess-store/src/journal/recover.rs:970-1055`; `crates/chess-store/src/repo/apply.rs:485-521`]

### 3. Backups and restore are not an independent event oracle

- Automatic backup uses `VACUUM INTO` to make a verified copy of the SQLite database. That preserves a database snapshot, including its projection and `journal_seq`; it does not by itself add per-move source lineage. [OBS `crates/chess-store/src/backup.rs:21-58,292-323`]
- `RestoreService` replays retained live/done journals into a copied database and uses `journal_seq` for an already-final equality check. This is another journal-to-projection path, not an independent semantic acknowledgment record. [OBS `crates/chess-store/src/restore.rs:1-16,108-120,470-529`]
- An earlier backup can establish what its own database snapshot contained at that time. Without a separately preserved and trustworthy event source, it cannot establish the complete ordered history of later Store-ahead moves, including intervening takebacks, clock changes, or terminal facts. [INF]

### 4. Current Store-ahead fixtures do not test independent provenance

- `tests/resume.rs::a_damaged_middle_with_a_longer_store_is_rebased` writes a journal, applies those same records to Store, then corrupts a journal record. The test checks Store-ahead selection and byte preservation, but the Store was populated from the same journal before corruption. [OBS `crates/chess-store/tests/resume.rs:299-346`]
- `tests/resume.rs::a_store_ahead_of_the_journal_is_damage_and_keeps_every_stored_row` likewise writes/applies one journal, then truncates that same journal at a record boundary. [OBS `crates/chess-store/tests/resume.rs:348-376`]
- The shared D4 fixture helper defines `apply` as `Store::apply_records` on the records passed by the test; its journal helper writes those records through `MoveJournal`. [OBS `crates/chess-store/tests/d4_support/mod.rs:187-215`]
- A targeted search for semantic replay rejection / independent event provenance in `crates/chess-store/tests`, `crates/chess-store/src`, and `crates/chess-app/src` found no Store test exercising a semantically rejected record with an independent Store-ahead evidence source. [RAN `rg -n "semantic.*reject|reject.*semantic|replay.*reject|store ahead.*semantic|provenance.*(move|record)|event.*provenance" ...`; only unrelated `store/fresh.rs` provenance wording matched]

## What existing evidence can and cannot establish

| Evidence | Can establish | Cannot establish |
|---|---|---|
| Current `GAME.journal_seq` | A game-level high-water record sequence the Store claims to have applied | Which source record produced each `MOVE` row; whether App/domain accepted that move before Store apply; event ordering across takebacks/draws/clocks |
| Current `MOVE` rows | The stored projection at each ply: SAN/UCI/FEN and available clock/time values | Original event identity or whether the row was derived from a valid journal prefix versus an invalid suffix already applied by startup recovery |
| Live/damaged/done journal bytes | The original bytes still present at the time of inspection, subject to file availability and integrity | Semantic validity of a rejected record or independent corroboration that a Store-ahead row was acknowledged |
| SQLite backup | A point-in-time copy of DB rows and sequence high-water mark | Missing per-row event lineage or a complete original event stream for later Store-ahead state |
| Existing Store-ahead tests | Recovery behavior for syntactic corruption/truncation when Store was populated from the same journal | The ambiguous semantic-rejection case or provenance from an independent source |

## Consequence for DAT-7 / V54-05

DAT-7 requires the longest intact run held by either the journal or Store. CR-54 U1 includes no fact after the first semantically rejected record and preserves the original journal byte for byte. V54-05 explicitly includes Store already holding all records. The present Store projection is not enough to distinguish an independently acknowledged Store-ahead history from rows applied from the same rejected journal suffix. Choosing the journal prefix and deleting Store-ahead rows can discard a longer required run; trusting the Store projection can include records derived from the rejected suffix. Neither choice is justified by the provenance evidence found here. [OBS requirement `docs/requirements.md:584-591`; implementation evidence above]

An implementation cannot claim V54-05 success for the ambiguous Store-ahead case using `journal_seq`, row count, replayability of synthesized rows, or the current tests alone. A design may preserve inputs and block on unresolved provenance as containment, but that does not by itself meet the DAT-7 resume outcome for that case. [INF]

## Human decision boundary if no additional oracle is found

The decision package must ask Brian to choose one of these requirement-level paths; no agent should infer one:

1. **Keep DAT-7 unchanged.** Require an independent, source-backed candidate oracle before enabling Store-ahead recovery; do not claim completion or dispatch implementation for legacy cases that the oracle cannot prove. This preserves the requirement but may leave those cases unresolved until the oracle is established.
2. **Change the outcome for unprovable legacy Store-ahead cases.** Define a preserved, blocked/manual-support outcome instead of claiming successful resume, with explicit revised success criteria and risk/data consequences. This changes DAT-7/V54-05 and requires Brian's approval before requirements or design baselines change.

Do not silently choose a shorter journal-only run, delete Store-ahead rows, or offer void while Store evidence may contain a readable run. [OBS requirement and code evidence above; human decision required because this changes a cross-component recovery outcome]

## Limits and assumptions

- **Not run:** no build, unit/component/integration test, migration, or recovery operation. This task was a read-only repository investigation; no test-store or user-store data was mutated.
- **Not analyzed:** actual user data directories, external/manual backups not represented in the repository, production history distribution, filesystem crash behavior, or supported-volume durability.
- **Assumption:** the checked-in migration set and code/tests represent the current repository implementation. The targeted search and sole migration file support this, but do not prove the contents of external user stores. [ASM]
- **Confidence:** High that current checked-in schema and recovery code lack per-move provenance; medium that no individual legacy case could be reconstructed from separately retained external evidence.

## Reviewer stance

This is an evidence report, not an approval of the B35 design. The reviewed code paths show that Store application is derived from journals and that recovery can synthesize journal records from projected rows. The available tests do not falsify the negative conclusion because their Store state is built from the same journal under test. No changes were made, and no new behavior is approved.
