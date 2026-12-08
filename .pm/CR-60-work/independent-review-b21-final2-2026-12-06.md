# Independent architecture review — B21 dispatch 9

**Date:** 2026-12-06  
**Mode:** Review / Review Board stance  
**Scope:** Exact dispatch-8 `docs/architecture.md`, `docs/architecture-changelog.md`, consolidation evidence and marker inventory; prior FND-B21-01/-02 and GLO-R1. Independent documentation desk review; no architecture decision or implementation approval.  
**Project gate:** G0 text-only. Risk score: blast 1, reversibility 0, novelty 0, regulatory/safety 0, cost 0, data sensitivity 0, coupling 0 = 1 (R0).  
**Skills:** `architecture-governance`, `architecture-evaluation`.

## Summary and verdict

Dispatch 8 resolves FND-B21-03: current SHA/pin status agrees with engineering evidence, distinguishes the applied asset pin from the empty source-archive pin and documentary-only tag commit, and preserves the historical D-112/Addendum J text. FND-B21-01/-02 and glossary finding GLO-R1 are resolved for their recorded scope.

One Major inconsistency remains: live §8.1 says the pinned Stockfish build “is verified to start with networking disabled,” while `stockfish19-fetch-results.md` explicitly says that test was not run and no network-isolated start was done. Current §8.2/ASM-3 correctly list the offline-start evidence as open. The false verification claim prevents acceptance of a single consistent current description.

**Verdict: Rework.** Resolve FND-B21-04; preserve the D-112 decision-time and Addendum J proposal records.

## Acceptance criteria

| Criterion | Result | Evidence and limits |
|---|---|---|
| One internally consistent current architecture description and definition | **Partial** | Current §4.6, §8.2, and ASM-3 correctly say the release-page SHA comparison and `PIN_ASSET_SHA256` application are closed. The separate `PIN_SOURCE_SHA256` is empty because the source fallback is unused/untested; `PIN_COMMIT` is documentary and not enforced. GPL/net-license review, offline-start evidence, Intel hardware testing, and OQ-32 are separately listed as open. However, §8.1's Stockfish row states that the pinned build “is verified to start with networking disabled,” which conflicts with the source evidence saying this test was not run. |
| Current diagrams agree with narrative | **Partial; no mismatch found in edited diagrams** | Dispatch 6 terminology expansions in D01/WAL and the first FIDE prose use are explanatory and do not change topology or behavior. All 14 Mermaid blocks parse. The desk review did not semantically trace every unchanged diagram to every narrative section. |
| Historical change-log material moved with dates/references retained | **Pass for reviewed changes** | The superseded §8.2 Addendum J paragraph in the changelog matches the `ac10bb6` source after indentation normalization. It remains explicitly proposed/not approved and retains its then-pending pin statement as history. D-112's decision-time status is preserved. Current rules point to the changelog. |
| Existing identifiers and approvals remain intact | **Pass for D-112/D-115** | The live D-112 and D-115 decision rows are byte-identical to `ac10bb6`. Brian's recorded approval attribution remains intact. The later pin closure appears as a separately sourced current status, not a rewrite of D-112. This was not a repository-wide approval audit. |
| In-repository references updated | **Pass for bounded audit** | Ran `node .pm/CR-60-work/audit-architecture-links.mjs`: 345 Markdown files, 441 inbound local references to the two architecture documents, zero unresolved targets. The count is the state at run time; review artifacts added afterward can change the Markdown file count. Scope excludes non-Markdown references, external URLs, unrelated links, and semantic accuracy. |
| Mermaid diagrams validate | **Pass: syntax** | Ran `node /private/tmp/chess-mermaid.CYzJBY/scripts/validate-mermaid.mjs docs/architecture.md docs/architecture-changelog.md`; result `14/14 mermaid blocks parsed OK`. |
| Independent review finds no decision or traceability loss | **Partial** | Addendum J source, D-112/D-115 rows, approval wording, and asset-pin evidence are retained. The offline-test claim/status discrepancy is a current traceability defect. No exhaustive decision or semantic diagram audit was performed. |

## Prior findings and glossary disposition

| Finding | Result | Evidence |
|---|---|---|
| FND-B21-01 — Major, current/history boundary | **Resolved for cited passages** | §4.6 and §14 use concise current statuses with dated history in the change log; the §8.2 Addendum J proposal is no longer inline. |
| FND-B21-02 — Minor, reproducible reference audit | **Resolved within scope** | Independent rerun found zero unresolved targets in the documented 441-reference audit. |
| FND-B21-03 — Major, SHA/pin status inaccurate | **Resolved** | Current §4.6/§8.2/ASM-3 and the dispatch-8 log state Brian confirmed the asset SHA and `PIN_ASSET_SHA256` is applied/enforced. The 2026-11-09 Addendum J pending wording and D-112's “not decided by this ruling” remain historical. `PIN_SOURCE_SHA256` remains empty; `PIN_COMMIT` remains documentary only. |
| GLO-R1 — Minor, first-use expansions | **Resolved** | Architecture first uses expand TUI (“terminal user interface”), WAL (“write-ahead log”), and FIDE (“Fédération Internationale des Échecs”), matching the glossary. |

## New finding

### FND-B21-04 — Major — Offline verification is stated complete while evidence says not run

**Lens:** Traceability / quality attributes. **Targets:** `docs/architecture.md` §8.1 Stockfish row; §8.2 and §14 ASM-3 status; `docs/engineering/stockfish19-fetch-results.md` §§6 and 8.  
**Evidence:** §8.1 says: “The pinned build is verified to start with networking disabled.” Engineering evidence §6 says the observed run was not network-isolated, and §8 explicitly records “Offline start with networking disabled (architecture 8.1) | Not run.” Current §8.2 and ASM-3 correctly list the network-isolated first-start evidence as open.  
**Impact:** The architecture simultaneously claims a verification pass and leaves the same verification open.  
**Required action:** Change the §8.1 claim to describe the intended verification or cite actual network-isolated run evidence if it exists. Keep the full offline test open until evidence is recorded; do not infer it from the embedded NNUE file or a non-isolated run.

## Checks and limits

The marker inventory contains 307 rows. I verified all 307 recorded source excerpts against the current architecture at the listed lines after trimming indentation only; there were zero mismatches. The count and category distribution match the dispatch-8 evidence. This verifies line mapping and counts, not the semantic correctness of every disposition.

The asset SHA closure is supported by `docs/engineering/stockfish19-fetch-results.md` §8 and `third_party/stockfish/fetch.sh:56`. The script sets and checks `PIN_ASSET_SHA256`; it has no enforced `PIN_COMMIT` check and documents that value only. `PIN_SOURCE_SHA256` is empty and the unused source fallback refuses until a human sets that pin. The verified open checks remain GPL/net-license review, offline start, Intel hardware verification, and OQ-32.

Ran Mermaid validation (`14/14`), the reference audit (`345` files, `441` references, `0` unresolved), and `git diff --check` (passed). No product tests or network fetch were run. The diagram review was limited to the edited labels and parser validation; this was not a full architecture ATAM or exhaustive approval audit.
