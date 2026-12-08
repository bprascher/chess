# CR-60 architecture consolidation evidence — dispatches 4, 6, 8, and 10

**Date:** 2026-12-06  
**Stance:** Engineer  
**Scope:** FND-B21-01, FND-B21-03, FND-B21-04, and GLO-R1 rework: current/history boundary, Stockfish pin status, offline-start status, and glossary terminology. No architecture decision, requirement meaning, approval, identifier, interface, or behavior was changed. Diagram labels were expanded for glossary consistency; topology and semantics were not changed. No self-review or closure claim.

## Source-backed changes

| Live location | Change | Controlling source / retained trace |
|---|---|---|
| §4.6 | Current prose states the accepted `PINNED_UCI_ELO_RANGE = 1320..=3190`, D-112 closure of ASM-3 facts (1) and (2), and the closed asset SHA/pin status. Licence, offline-start, Intel-hardware, and OQ-32 checks remain open. Original Addendum J proposal and Addendum K decision paragraphs were moved verbatim to the change log and replaced with dated pointers. | Architecture §11 D-112 (decision-time text preserved); `chess-a0r.3.34`; [Stockfish run evidence §8](../../docs/engineering/stockfish19-fetch-results.md#8-pin-section-applied-2026-11-09); [fetch script](../../third_party/stockfish/fetch.sh) lines 20–28 and 56. Addendum J's `PROPOSED, not approved` label and Addendum K's Brian approval attribution are retained verbatim in [architecture-changelog.md](../../docs/architecture-changelog.md). |
| §14 ASM-3 | Original full row, including its historic open status and dated evidence, was moved verbatim into the change log. Current row names D-112 facts and later asset pin closure; it separates the empty/unused source fallback pin from live open checks. | Architecture §4.6/§8.2, §11 D-112, §14 OQ-30/OQ-32; `stockfish19-fetch-results.md` §8; `fetch.sh` lines 20–28, 56; original row preserved in the change log. |
| §5.5 `ProtocolMismatch` | Superseded mapping clause was moved verbatim into the change log; live error row points there and states D-54 governs the current `MalformedFrame` mapping. | Architecture §5.5 / D-54; App SDD error mapping. |
| §7.2 player reset | Superseded baseline refusal rule was moved verbatim into the change log; live rule retains D-30's current reset/void behavior. | Architecture §7.2 / D-30; requirements PLY-7. |
| §8.2 | Current status says `PIN_ASSET_SHA256` was confirmed by Brian, applied, and is enforced by the fetch script. It says `PIN_SOURCE_SHA256` is empty because the source fallback is unused/untested and `PIN_COMMIT` is documentary only, not script-enforced. | `stockfish19-fetch-results.md` §8 and `third_party/stockfish/fetch.sh` lines 20–28, 56. |
| §3.2 CR-59 | Prior current-status summary remains: approved public `Core` API and factory design are distinguished from implementation and Not Run verification. | App SDD §§11.10–11.10.3; approvals on `.3.172`–`.3.175` and `.3.187`; G1 design/review record `.3.181` / B20. |

The complete inventory contains **308 rows**: dated/amendment/status markers plus explicit current-status rows for §4.6/ASM-3, §8.1 offline startup, and §8.2. Each row has a specific disposition and authority/source pointer. The distribution is 114 current normative/decision rows, 144 operative source/provenance rows, 37 current status/provenance rows, 7 current verification/status rows, 1 current design/status row, 1 extracted historical-only record, 1 current-decision pointer, and 3 mixed rows whose current and historical parts are separated or intentionally retained. Four rows without an inline authority token were mapped directly to their owning requirement, SDD, or preserved change-log section. See `.pm/CR-60-work/history-markers-remaining.tsv`; it quotes each live source line and includes its line number.

## FND-B21-03 status correction (review pending)

The independent report identifies a stale claim that the asset SHA comparison/pin remains open. Current §4.6, §8.2, and ASM-3 now state that Brian confirmed the release-page asset SHA and `PIN_ASSET_SHA256` was applied/enforced on 2026-11-09, citing engineering evidence §8 and `fetch.sh`. The unused `PIN_SOURCE_SHA256` is explicitly empty/unverified; `PIN_COMMIT` is explicitly documentation-only and not script-enforced. The original Addendum J pending sentence and D-112 decision-time statement remain in historical records. Mechanical comparison confirms D-112 and D-115 decision rows are byte-identical to `ac10bb6`, and the Addendum J proposal paragraph matches the archived copy after indentation normalization. These checks preserve source text; independent review is still required to disposition FND-B21-03.

## FND-B21-04 offline-start status correction

Replaced §8.1’s unsupported statement that the pinned Stockfish build was verified to start with networking disabled. The live row now says the network-isolated start test remains to be run and cites `stockfish19-fetch-results.md` §8, which says the run was not network-isolated. The embedded NNUE and non-isolated probe are explicitly not treated as evidence of offline startup. §8.2 and ASM-3 continue to list this verification as open.

## GLO-R1 explanatory terminology

At first use in the architecture, the D01 diagram now expands TUI as “terminal user interface,” the context diagram expands WAL as “write-ahead log,” and the first architecture use expands FIDE as “Fédération Internationale des Échecs,” matching the glossary. These are explanatory labels only; no architecture behavior or requirement changed.

## Residual findings

- The asset SHA-256 comparison is closed: Brian confirmed the hash against the release page and `PIN_ASSET_SHA256` is applied and enforced. `PIN_SOURCE_SHA256` remains empty `[UNV]` because the source fallback is unused and untested. `PIN_COMMIT` is documentation only and is not enforced by the script.
- Remaining open checks are GPL/net-license review (TBC-9/OQ-30), network-isolated first-start evidence (§8.1), Intel hardware verification (x86_64 execution was under Rosetta only), and OQ-32 out-of-range `UCI_Elo` behavior. D-112 still closes only facts (1) and (2); its decision-time “not decided by this ruling” text and Addendum J pending wording remain intact in historical records. Current owners/evidence are in §14 and engineering evidence §8.
- Other notes carrying current verification, approval, or unresolved status remain in the live architecture. The inventory classifies them as operative/current-status records with their source pointers. They were not deleted or treated as resolved. The former §8.2 Addendum J proposal is no longer inline; the complete proposal paragraph is in the changelog, and §8.2 states the D-112/D-115 current rule plus the open checks.
- The §8.2 proposal narrative has been extracted. Current D-112/D-115 status remains inline: asset SHA comparison/pin application are closed; GPL/net-license review, offline first-start, and Intel hardware verification are still open. The x86_64 slice ran under Rosetta only. The unused `PIN_SOURCE_SHA256` and unenforced `PIN_COMMIT` remain distinct from the asset pin.

## Validation

- `git diff --check -- docs/architecture.md docs/architecture-changelog.md .pm/CR-60-work/history-markers-remaining.tsv .pm/CR-60-work/architecture-consolidation-evidence-2026-12-06.md` — passed.
- `node /private/tmp/chess-mermaid.CYzJBY/scripts/validate-mermaid.mjs docs/architecture.md docs/architecture-changelog.md` — `14/14 mermaid blocks parsed OK`.
- `node .pm/CR-60-work/audit-architecture-links.mjs` — scanned 346 Markdown files; checked 441 inbound local references to the two live architecture documents; 0 unresolved targets. Scope excludes external URLs, non-Markdown references, unrelated repository links, and semantic accuracy of every reference.

Diagram validation establishes Mermaid syntax only, not semantic agreement with every narrative passage. No product tests were run. FND-B21-03/-04 rework and GLO-R1 text are awaiting a fresh independent SA review; no closure or acceptance claim is made.
