# CR-60 Requirements Independent Review — Dispatch 6

**Artifact ID:** CR-60-RR-B21-REQ-D6  
**Version:** 1.0 · **Date:** 2026-12-06  
**Owner:** Independent systems-engineering reviewer  
**Baseline:** B21 · **Issue:** `chess-a0r.3.188.4`  
**Stance:** Reviewer  
**Disposition:** Accept the targeted RR-B21-03 corrections with comments; do not accept the document-level cleanup yet.

## Scope and method

Reviewed the current `docs/requirements.md`, `docs/requirements-changelog.md`, the 522-row classification ledger, the extraction evidence report, and the dispatch-5 diff against `ac10bb6`. Specifically rechecked PLAT-4, PLY-2, PLY-4, and TBR-4 for preservation of current behavior, decision/approval status, verification mapping, and trace links. Searched for other retained text that explicitly describes replacement or superseded wording. No author artifacts were edited. This is a requirements-document extraction review; it is not a product verification or a review of the underlying requirements' engineering correctness.

## Acceptance criteria

| Criterion | Result | Evidence and assessment |
|---|---|---|
| Current requirements, definitions, verification cases, and decision state remain available without embedded historical change-log material | **Partial** | The current PLAT-4 SIGHUP rule, PLY-2 profile-selection behavior, PLY-4 rating behavior, and TBR-4 closure and verification mapping remain. The four named prior review locations are materially improved. However, explicit superseded-wording narration remains elsewhere in the active document, including PLY-5 line 198, RULE-2 line 351, and GUI-5 line 1118. See RR-B21-04. |
| Historical amendments are transferred with dates, identifiers, approval references, and traceability retained | **Pass for the 26 added excerpts, with a completeness gap** | Independently compared each of the 26 added excerpt paragraphs under “Additional historical-only source notes extracted by CR-60” with `git show ac10bb6:docs/requirements.md`; all 26 paragraphs matched exactly. Current-document pointers for the newly added material are present. Other expressly superseded history still embedded in the active document has not all been moved. |
| In-repository links and references are updated | **Pass with limits** | Independently checked the 37 Markdown links from `requirements.md` to `requirements-changelog.md`; all 37 target headings resolve. The evidence report records a broader scan across 344 Markdown files and 142 target references with zero unresolved, plus an empty non-Markdown filename search. I did not independently reproduce that broader parser scan; external and generated consumers remain outside the stated scope. |
| No requirement wording, verification status/case, approval, or decision changed during extraction | **Pass for the reviewed dispatch-5 changes** | The current PLAT-4 signal behavior and G3 approval date remain; PLY-2 Q48 current profile behavior remains; PLY-4 Q41/Q70 current rating behavior remains; and TBR-4 remains closed/accepted under CR-15 with CT-ST-085, CT-ST-001, and CT-APP-33 mapping intact. The moved historical text was confirmed against source. `git diff --check` passed. This conclusion covers the dispatch-5 extraction changes, not unrelated/pre-existing edits. |
| Independent review confirms completeness, consistency, and retained traceability | **Partial** | Traceability for the moved excerpts is verified. The broad cleanup remains incomplete due to RR-B21-04, and the ledger has one stale TBR-4 line transcription (RR-B21-05). |

## Findings

| ID | Severity | Rule / characteristic | Evidence | Impact | Recommended action |
|---|---|---|---|---|---|
| RR-B21-04 | **Major** | Completeness / current-history separation | Explicit superseded-history statements remain in `docs/requirements.md`: PLY-5 line 198 says “This replaces the 2026-10-24 rule”; RULE-2 line 351 says “This replaces the 2026-10-24 wording”; GUI-5 line 1118 says the accepted current behavior “replaces the PROPOSED” minimum window size. Additional examples include lines 250, 297, 305, 443, 525, 760, 801–802, 806, 826–827, and 878. The current accepted behavior is already stated in the adjacent requirement text; the superseded phrase is historical context. | The active requirements document still includes amendment-history narration after the dispatch-5 fixes. A set of individually justified rows does not satisfy the document-level “without an embedded historical change log” criterion when such separable superseded wording remains. | Preserve the operative current statement and current approval/decision trace. Move superseded wording and replacement narration to the changelog with source dates/IDs and add concise pointers where needed. Re-run a document-wide search for explicit replacement/supersession phrases before review. |
| RR-B21-05 | **Minor** | Traceability / ledger currency | TSV row 1341, item TBR-4, contains the previous pointer `#tbr-4-superseded-close-by-condition-cr-12-item-5-2026-11-04` in the first history link. The current `docs/requirements.md` line 1341 points there to `#tbr-4-superseded-cr-12cr-14-summary-2026-11-0506`. Exact current-source comparison matches 521 of 522 ledger rows; TBR-4 is the sole mismatch. All 522 rows have a nonempty reason and unique line number. | The classification ledger is not an exact current transcription for the changed TBR-4 line; the TBR-4 reason and evidence should reflect the final pointer text. | Refresh the TBR-4 `Exact current text` and its source-specific reason in the ledger, then rerun an exact row-to-source comparison and update the evidence report if its claims change. |

### Reassessment of RR-B21-03

RR-B21-03 is **substantially addressed at the four cited locations**:

- **PLAT-4:** the old stopping wording and revert path have been replaced with changelog pointers. The current SIGHUP rule, its G3 approval trace, and current rationale remain. The sentence explaining that CR-19 had carried the design as “not decided” was removed from the active line and moved to the changelog.
- **PLY-2:** current Q48 profile-selection behavior and its approval reference remain; the old 2026-10-24 wording and replacement explanation moved to the changelog pointer.
- **PLY-4:** current Q41/Q70 rating behavior remains; the two old computer-rating rules and replacement explanation moved to the changelog pointer.
- **TBR-4:** current CR-15 closure/acceptance and the CT case mapping remain; the CR-12/13/14 chronology and supersession trace have dated changelog entries and current-document pointers. The surviving “Update 2026-11-04 (closing pass)” label introduces chronology around a still-current case mapping; consider changing only that label to a current “Verification mapping” label while keeping the IDs and SDD references.

## Verification and limits

- Python paragraph comparison of all 26 added history excerpts to `ac10bb6:docs/requirements.md`: **26/26 exact matches**.
- Classification ledger: **522 rows**, comprising **515 retained** and **7 extracted-history pointers**; no empty reason fields and no duplicate line numbers.
- Exact comparison of each ledger `Exact current text` to its current document line: **521/522 match**; one stale row is TBR-4 line 1341.
- Scoped Markdown reference check from `docs/requirements.md` to `docs/requirements-changelog.md`: **37 links, 0 missing heading targets**.
- Author-reported broader link scan: 344 Markdown files, 142 parsed local references to the two requirements documents, zero unresolved; non-Markdown filename search empty. Not independently reproduced because its parser dependency was unavailable in this review environment.
- `git diff --check` over the two requirements documents, ledger, and evidence report: passed.
- No product verification was run. The underlying implementation and correctness of requirements were not assessed.

## Assumptions and open items

- `ac10bb6` is the intended source snapshot for history excerpts.
- “Without embedded historical change-log material” includes explicit “This replaces …” narration where the old wording is no longer needed to interpret the current requirement.
- RR-B21-04 remains a Major acceptance gap; RR-B21-05 is a Minor evidence-currency correction.

## Next step

Return the requirements artifact for one focused pass removing the remaining separable superseded wording and refreshing the one stale TSV row. Then review the exact diff and re-run the ledger/source and link checks. This review does not change the B21 baseline or approve a requirements decision.
