# Independent architecture review — B21 dispatch 7

**Date:** 2026-12-06  
**Mode:** Review / Review Board stance  
**Scope:** Exact current `docs/architecture.md` and `docs/architecture-changelog.md`, dispatch-6 evidence and marker inventory, prior findings FND-B21-01/-02 and GLO-R1. Documentation-only independent desk review; no architecture decision or implementation approval.  
**Project gate:** G0 text-only. **Risk score:** blast 1, reversibility 0, novelty 0, regulatory/safety 0, cost 0, data sensitivity 0, coupling 0 = 1 (R0).  
**Skills:** `architecture-governance`, `architecture-evaluation`.

## Summary and verdict

Dispatch 6 resolves the prior current/history boundary finding for the inspected passages: the superseded §8.2 Addendum J proposal is now preserved in the change log and the live §8.2 gives the current D-112/D-115 path. It also resolves the scoped link-audit finding and glossary first-use finding. However, the new live §8.2 and §14 text incorrectly says that Brian's SHA-256 comparison and asset pin application remain open. The engineering evidence records that confirmation and the checked-in fetch script enforces the asset pin. The same stale status remains in the current D-112 row and the dispatch-6 change-log summary. This is a Major current-status/traceability defect.

**Verdict: Rework.** Resolve FND-B21-03 below, preserving the Addendum J historical wording and the D-112/D-115 decision records.

## Acceptance criteria

| Criterion | Result | Evidence and limits |
|---|---|---|
| One internally consistent current architecture description and definition | **Partial** | §4.6 now presents the accepted range and current remaining conditions. Live §8.2 replaces the Addendum J proposal with the current official-asset path and D-115 fallback. But §8.2 says Brian's release-page SHA comparison and applying the pin remain open; §14 ASM-3 lists that comparison as open; and the dispatch-6 summary in the changelog says the comparison/pin application remain open. The D-112 decision row also records that the comparison was not decided by that ruling; that contemporaneous decision record should remain intact, with later closure recorded separately. The live current-status claims conflict with `docs/engineering/stockfish19-fetch-results.md` §8, which records Brian's confirmation (relayed) on 2026-11-09, and `third_party/stockfish/fetch.sh:56`, which sets `PIN_ASSET_SHA256`. The fetch script verifies the asset against that pin. |
| Current diagrams agree with narrative | **Partial; no semantic mismatch found in edited diagrams** | The dispatch-6 edits expand TUI/WAL labels in the context diagram; they do not change topology or behavior. I checked those labels against the neighboring architecture text. The full 14-block Mermaid validator passes. This desk review did not semantically trace every unchanged diagram against every narrative section. |
| Historical material moved to a separate change log with dates/references retained | **Pass for the reviewed Addendum J passage; broader archive remains mixed by design** | The §8.2 Addendum J status paragraph in the prior source (`git show ac10bb6:docs/architecture.md`) exactly matches the indented paragraph in `docs/architecture-changelog.md` §8.2 superseded proposal after indentation normalization. The current architecture now has a dated pointer. Historical wording still says the pin is pending, correctly as a historical statement. Other operative and provenance notes remain in the architecture and are classified in the marker inventory. |
| Existing identifiers and approvals remain intact | **Pass for D-112/D-115** | Compared the current D-112 and D-115 decision rows to `ac10bb6`; both are byte-identical. Their identifiers and Brian attribution are intact. The false “still open” status is an evidence/status reconciliation defect, not an approval-text change. This is not a repository-wide decision audit. |
| All in-repository links/references updated | **Pass for the bounded architecture inbound-reference audit** | Ran `node .pm/CR-60-work/audit-architecture-links.mjs`: 343 Markdown files, 441 inbound local references to `docs/architecture.md` and `docs/architecture-changelog.md`, 0 unresolved targets. Scope excludes non-Markdown references, external URLs, unrelated repository links, and semantic correctness. |
| Mermaid diagrams validate | **Pass: syntax** | Ran `node /private/tmp/chess-mermaid.CYzJBY/scripts/validate-mermaid.mjs docs/architecture.md docs/architecture-changelog.md`; result: `14/14 mermaid blocks parsed OK`. |
| Independent review finds no decision or traceability loss | **Partial** | Addendum J source text, D-112/D-115 rows, dated references, and the remaining open verification conditions are preserved. The hash status mismatch prevents an unqualified no-loss/current-traceability pass. I did not enumerate every approval or semantically trace every diagram. |

## Prior finding and glossary dispositions

| Finding | Result | Evidence |
|---|---|---|
| FND-B21-01 — Major, current/history boundary | **Resolved for the cited §4.6, ASM-3, and §8.2 passages** | The superseded §8.2 Addendum J proposal is no longer inline and its source paragraph is verbatim in the change log. The live text states D-112/D-115 current path and residual checks. The separate SHA-status issue is FND-B21-03, not a reason to keep the old finding open. |
| FND-B21-02 — Minor, reference audit reproducibility | **Resolved within stated scope** | Reproducible audit script and saved output exist; independent rerun returned 343 files / 441 references / 0 unresolved. |
| GLO-R1 — Minor, first-use expansions | **Resolved** | First occurrences now expand TUI (“terminal user interface”) in the D01 context diagram, WAL (“write-ahead log”) in the data-store label, and FIDE (“Fédération Internationale des Échecs”) in the release checklist table. These match glossary terms and do not alter system behavior. |

## New finding

### FND-B21-03 — Major — Closed SHA-256 verification is incorrectly listed as open

**Lens:** Traceability / evolution. **Targets:** `docs/architecture.md` §§4.6, 8.2, 11 D-112, and 14 ASM-3; `docs/architecture-changelog.md` dispatch-6 current-status summary.  
**Evidence:** `docs/engineering/stockfish19-fetch-results.md` §8 says the asset SHA-256 was confirmed against the release page by Brian on 2026-11-09 (relayed by the coordinator), the pin was applied, and the script enforces it. `third_party/stockfish/fetch.sh:56` contains `PIN_ASSET_SHA256="a1f0e3bcc5a6927a11fe6fc8e54a779754645f3c2bae2cf13420fd1957adaa77"`; its no-flag run recorded in the evidence file reports `checksum: matches pin`. In contrast, live architecture §8.2 says the comparison and pin application remain pending, §14 says the comparison remains open, and the dispatch-6 changelog summary repeats that stale current-status claim. D-112's `not decided by this ruling` records the status at that decision and should not be rewritten; a later dated status can resolve it.  
**Impact:** Readers are told that a user decision and control already completed are outstanding. The architecture's current verification state and source trace are inconsistent.  
**Required action:** Update current status references to mark the asset SHA comparison and `PIN_ASSET_SHA256` application closed, cite §8 of `stockfish19-fetch-results.md`, and preserve the original Addendum J pending wording and the D-112 decision-time statement as historical. Keep the unused source-archive pin (`PIN_SOURCE_SHA256`) and genuinely open licence/net-license, offline-start, Intel-hardware and OQ-32 checks distinct. Do not alter the D-112/D-115 approval wording or imply the tag commit is enforced by the script.

## Marker inventory and validation

The dispatch-6 evidence says the inventory contains 307 rows. I counted 307 data rows in `.pm/CR-60-work/history-markers-remaining.tsv`; its classification totals match the evidence. All 307 line references match the current architecture source excerpts after trimming indentation only. The prior changelog block that records the earlier 305-marker-plus-ASM-3 snapshot is retained as earlier review history; it is superseded as the current inventory count by the dispatch-6 evidence.

`git diff --check` passed. Mermaid and link-audit results are stated above. No product tests were run; they are outside this documentation review.

## Review limits

This is a source-backed desk review, not a full architecture ATAM or implementation review. The exact historical source comparison used `ac10bb6`; current D-112/D-115 rows were byte-compared to that source. The verification-status assessment relies on the cited local engineering evidence and checked-in script; no network check or fresh Stockfish download was run. Diagram review was limited to semantic impact of the edits and a syntax parse of all Mermaid blocks.
