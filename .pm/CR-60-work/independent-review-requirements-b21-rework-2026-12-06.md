# CR-60 Requirements Independent Review — Dispatch 4

**Artifact ID:** CR-60-RR-B21-REQ-D4  
**Version:** 1.0 · **Date:** 2026-12-06  
**Owner:** Independent systems-engineering reviewer  
**Baseline:** B21 · **Issue:** `chess-a0r.3.188.4`  
**Stance:** Reviewer  
**Disposition:** Accept with comments for the bounded extractions; do not accept the broad history-removal criterion yet.

## Scope and method

Reviewed the current `docs/requirements.md`, `docs/requirements-changelog.md`, `.pm/CR-60-work/requirements-note-classification-2026-12-06.tsv`, the dispatch-3 evidence report, and the prior independent review `.pm/CR-60-work/independent-requirements-review-b21-2026-12-06.md`. Compared the live document diff with source revision `ac10bb6` and inspected retained lines that expressly describe superseded wording, old status, or amendment history. No author artifacts were edited. This is an extraction and traceability review; it does not validate the engineering truth of requirement content or execute product verification.

## Acceptance criteria

| Criterion | Result | Evidence and assessment |
|---|---|---|
| Current requirements, definitions, verification cases, and decision state remain available without an embedded historical change log | **Partial** | The current requirement statements, verification cases, open/closed status, and decision records remain present. The ledger now has 522 rows: 514 retained rows each with a source line, exact text, item ID, and an individualized reason; 7 extracted-history pointers; and 1 explicitly unresolved row. This resolves the prior review's concern that the ledger had only a generic aggregate basis. However, separable history remains in current requirements; see RR-B21-03. |
| Historical amendments are transferred with dates, identifiers, approval references, and traceability retained | **Partial** | The added history sections in `requirements-changelog.md` preserve identifiable source excerpts and link back to current requirements. The author reports 15 exact-source matches against `ac10bb6`; I independently confirmed that multiple plainly historical passages remain in the current source unchanged, including the PLY-2 and PLY-4 superseded-wording statements and the PLAT-4 "kept as written as history" and revert-path text. The transfer is therefore incomplete as a document-level extraction. |
| In-repository links and references are updated | **Pass with limits** | The evidence report records a scan of 339 Markdown files, 124 parsed local references to the two requirements documents, zero unresolved targets, plus a non-Markdown filename search with no matches. The new current-document history pointers inspected resolve to named changelog sections. The parser command/source was not included for independent reproduction; generated and external consumers were not scanned. |
| No requirement wording, verification status/case, approval, or decision changed during extraction | **Pass for scoped extraction changes** | `git diff --check` passed. Diff review showed source-note replacement/pointers and added changelog material; the requirement statements and verification content adjacent to inspected changes remain. The quoted historical text in PLY-2, PLY-4, and PLAT-4 is present in both `ac10bb6` and the current file, demonstrating those items were not silently changed, but also that they remain embedded. This conclusion excludes unrelated/pre-existing workspace edits. |
| Independent review confirms completeness, consistency, and retained traceability | **Partial** | The source-to-current pointers and scoped excerpts are traceable, and the ledger is materially more auditable than the previous revision. The remaining separable history and unresolved TBR-4 chronology prevent a complete confirmation of the broad cleanup criterion. |

## Findings

| ID | Severity | Rule / characteristic | Evidence | Impact | Recommended action |
|---|---|---|---|---|---|
| RR-B21-03 | **Major** | Completeness / current-history separation | `docs/requirements.md` §PLAT-4, line 84 explicitly says the prior stopping bullet is “kept as written as history,” then gives historical design context and a “Revert path.” §PLY-2 line 135 says the accepted rule “replaces” the old wording. §PLY-4 line 159 says the accepted behavior “replaces” two old rules. These exact passages occur in source revision `ac10bb6` and remain in the current document. The TBR-4 register row at line 1341 also retains CR-13/CR-14 chronology and a superseded approval question beside the current CR-15 closed/accepted disposition. | These are examples of separable historical amendment material still embedded in the current requirements file. The individualized ledger reasons establish why each line relates to current behavior, but do not establish that its explicitly superseded wording, chronology, or rollback narrative must remain inline. The criterion “without an embedded historical change log” remains unmet. | Preserve the current accepted behavior, status, verification, approval, and trace links in the active document. Move only the superseded wording, historical chronology, and rollback narrative verbatim to the changelog; replace them with concise dated pointers. For TBR-4, keep current CR-15 closure, acceptance, and test mapping in the register while moving the superseded CR-12/13/14 chronology to the log. No decision change is required to make this structural separation. |

The earlier RR-B21-01 concern about generic ledger reasoning is **addressed** by the dispatch-3 individualized reasons. It does not dispose of RR-B21-03 because individual rationale alone does not remove the explicit history quoted above. The earlier RR-B21-02 link-scope concern is substantially addressed by the new quantified scan and explicit limits; the reproducibility limitation is recorded here without a separate blocking finding.

## Evidence and limits

- `git diff --check -- docs/requirements.md docs/requirements-changelog.md .pm/CR-60-work/requirements-note-classification-2026-12-06.tsv .pm/CR-60-work/requirements-extraction-evidence-2026-12-06.md` — passed.
- Inspected `git diff ac10bb6 -- docs/requirements.md docs/requirements-changelog.md`; edits at the examined excerpts add pointers and changelog content without changing the operative requirement statements adjacent to them.
- Confirmed the four history markers quoted in RR-B21-03 are present in both the source revision and current `docs/requirements.md`.
- Recounted the TSV: 522 rows; 514 retained rows, 7 extracted-history pointers, and 1 unresolved TBR-4 row. No rationale field is empty.
- Reviewed the author-reported Markdown link audit: 339 files, 124 target references, 0 unresolved; non-Markdown filename search empty. I did not independently rerun that parser because the Markdown parser dependency path is unavailable in this session.
- Did not independently exact-match every added changelog excerpt, inspect every one of the 514 retained rows semantically, or test the product. The author evidence reports 15/15 excerpt matches and provides the per-row ledger for follow-up.

## Assumptions and open items

- `ac10bb6` is the intended source snapshot for the extracted history, as stated in the change log and author evidence.
- “Without an embedded historical change log” applies to explicitly superseded wording and amendment chronology even where the same row also contains current accepted behavior.
- RR-B21-03 remains open. The document-level extraction should not be represented as complete until the clearly separable examples are moved and reviewed.

## Next step

Return the author work for one focused pass addressing the examples in RR-B21-03, preserving all current decisions, requirement statements, verification cases, and approval traces. Then re-review the exact changed lines and the unresolved TBR-4 row. This review does not approve any requirements or change the B21 baseline.
