# CR-60 requirements extraction evidence

**Date:** 2026-12-06  
**Baseline:** B21  
**Issue:** `chess-a0r.3.188.4`, dispatches 3, 5, 7, 8, 10, 12, and 14  
**Stance:** Engineer  
**Owner:** Systems engineer  
**Review state:** Independent requirements review complete with comments; the author did not perform the independent review. See [CR-60 Combined Independent Review — B22 Glossary and Requirements](independent-review-b22-glossary-and-requirements-final-2026-12-06.md).

## Scope and method

Preserved pre-existing workspace changes. Applied the sharpened PM rework order: examine every retained dated/status-bearing line, give it an individualized current-source reason, separate only clearly superseded/source-only text whose removal leaves current requirement and verification/status material intact, and mark unsafe mixed history unresolved. No `shall` statement, verification criterion/status, approval or decision value was changed by these extraction passes.

Count definition for the source comparison: the current changelog contains 36 Markdown blockquote excerpt strings: 28 in the dispatch-7 superseded-wording section, one earlier CLI-5 excerpt, four lines from the moved v1.0 baseline snapshot, one TBC-11 CR-21/CR-25 chronology excerpt, one GUI-5 prior layout-scope phrase, and one CR-58 priority-process phrase. All 36 were individually compared with `ac10bb6:docs/requirements.md`; all matched exactly. Other history prose/paragraphs in the changelog are outside this blockquote count. Current operative text and status/verification mapping remain linked in `requirements.md`.

The complete classification is in [requirements-note-classification-2026-12-06.tsv](requirements-note-classification-2026-12-06.tsv). It contains 522 source-trace rows: **514 retained rows with individualized source reasons** and 8 extracted-history pointers. Following dispatch 10, line numbers were reindexed after moving the baseline snapshot; exact current-source comparison matches 522/522 rows. The ledger retains TBR-4 CR-15 closure/acceptance/test mapping and TBC-11 Open state/owner/close-by/non-blocking disposition while its dated CR-21/CR-25 status events are in the changelog. Reasons identify the current source line, requirement/register item, specific content excerpt, linked IDs, and why the line remains.

## Acceptance evidence and limits

| Criterion | Evidence | State |
|---|---|---|
| Current requirements document presents current requirements, definitions, verification cases, and decision state without embedded historical log material | Current statements, criteria, decisions, and statuses remain. The dated v1.0 baseline snapshot and point-in-time status qualifiers have moved to the changelog; the active document retains document-control, current baseline change-control policy, and unqualified status definitions. TBC-11 retains current Open state, owner, close-by, non-blocking disposition, and substantive caveats; only CR-21/CR-25 event chronology moved. The ledger gives individualized reasons for 514 retained lines. TBR-4 retains CR-15 closure, acceptance, and test mapping. The combined independent review confirms this boundary. | Pass with comments; see the independent review report. |
| Historical amendments transferred with dates, identifiers, approval references, and traceability retained | The 36 blockquote excerpt strings defined above match the cited baseline source; dates, CR/Q/D/TBD identifiers, approval/verification text, and trace references remain where present. Other extracted source notes are prose blocks and are outside this blockquote-count check. The independent review accepted the requirements work product with comments. | Pass with comments; see the independent review report. |
| In-repository links and references updated | The post-resolution repository scan covered 354 Markdown files and parsed 163 local references to the requirements artifacts. All 68 requirements→changelog and 44 changelog→requirements references resolve, with zero unresolved target anchors; the glossary owner task .188.3 resolved RR-B21-08. `git diff --check` passed. | Pass for the scanned repository scope. |
| No requirement wording, verification status/case, approval, or decision changes during extraction | Diff review shows only history-note replacement/pointers, changelog excerpts, and the pre-existing IF-4 working-tree edits. All 36 quote excerpts were exact-matched against Git source `ac10bb6`. No requirement statement, case, current verification state, approval, or decision value was changed in this pass. The RR-B21-04 history phrases remain pointers; the dated baseline and TBC-11 event chronology were moved while current state/decision content remains. | Pass for this pass; fresh independent comparison required. |
| Independent requirements review confirms completeness, consistency, and retained traceability | Completed by the independent reviewer in the [combined B22 review](independent-review-b22-glossary-and-requirements-final-2026-12-06.md), with comments. The reviewer accepted the requirements work product and confirmed RR-B21-08 resolution. | Complete with comments. |

## Exact checks performed

- `git diff --check -- docs/requirements.md docs/requirements-changelog.md .pm/CR-60-work/requirements-note-classification-2026-12-06.tsv .pm/CR-60-work/requirements-extraction-evidence-2026-12-06.md` — passed for tracked-file diff whitespace; the two evidence files are untracked in this workspace and were inspected separately.
- Python exact-substring comparison for the 36 blockquote excerpt strings in `docs/requirements-changelog.md` against `git show ac10bb6:docs/requirements.md` — 36 checked, 0 mismatches (28 dispatch-7 excerpts, one earlier CLI-5 excerpt, four baseline snapshot lines, one TBC-11 chronology excerpt, one GUI-5 excerpt, one CR-58 priority-process excerpt).
- Bidirectional local link/anchor scan: 68 requirements→changelog references and 44 changelog→requirements references; 0 unresolved. Thirteen stale Current-entry links identified by RR-B21-07 now use stable current requirement line anchors.
- Post-resolution audit (2026-12-06 16:29 UTC): `python3 .pm/CR-60-work/audit-requirements-links.py` (Python 3.15.2, stdlib only) scanned 354 Markdown files and parsed 163 local links/reference definitions to the requirements documents. It reported 68/68 requirements→changelog references valid, 44/44 changelog→requirements references valid, and zero unresolved target anchors. `git diff --check` passed.
- `rg -l 'requirements(-changelog)?\.md' --glob '!docs/requirements.md' --glob '!docs/requirements-changelog.md' --glob '!*.md' --glob '!target/**' --glob '!node_modules/**' --glob '!vendor/**' --glob '!.git/**' .` — no non-Markdown filename references found.
- `rg -n 'requirements(-changelog)?\.md(#[^[:space:]\\])]+)?' --glob '*.md' . | wc -l` — raw reference count only; not treated as anchor validation.

## Open findings and limits

1. **Independent review complete with comments.** The combined B22 review is linked above. It accepted the requirements work product and verified RR-B21-08 resolution; this author did not perform that review.
2. **RR-B21-08 resolved.** The glossary owner task `.188.3` corrected the inbound reference. The post-resolution audit is recorded above; no glossary edits were made in this author pass.
3. **Current historical-status matches retained.** The expanded history query now finds the current status legend and the operative DAT-5 CR-26/CR-29 disposition note. These are retained current definitions/behavior and trace pointers, not duplicated status chronology. Current DAT-8 verification execution status and CR-15 TBR-4 approval/closure remain because they are the current execution/decision record.
4. **RR-B21-03 addressed for all four cited locations.** PLAT-4 and PLY-2/PLY-4 keep current approved behavior and approval state; TBR-4 retains CR-15 closure, acceptance, and CT mapping while the superseded CR-12/13/14 chronology is linked in the changelog.
5. **History-search disposition.** After dispatch 10, the targeted query for dated status events, “STILL OPEN,” supersession narration, and removed v1.0 qualifiers returns only the current status legend and the current DAT-5 CR-26/CR-29 note. A broader query still finds concise pointers and dated current behavior/verification updates; these remain because they carry current decision, verification, or approval trace. TBC-11’s repeated CR-21/CR-25 event chronology and the prior GUI-5 layout scope phrase are now dated changelog entries.
6. **Link-scan limits.** The scanner resolves Markdown inline links and reference definitions, heading anchors, and `#Lnn` anchors. External repositories/generated consumers were not scanned.
7. **Pre-existing workspace edits remain outside this pass.** The IF-4 current-state presentation and earlier PLAT-1/IF-4 extraction were preserved; they were not re-authored here.

## Changed by dispatches 3, 5, 7, 8, and 10

- `docs/requirements.md`
- `docs/requirements-changelog.md`
- `.pm/CR-60-work/requirements-note-classification-2026-12-06.tsv`
- `.pm/CR-60-work/requirements-extraction-evidence-2026-12-06.md`
- `.pm/CR-60-work/audit-requirements-links.py`
- `.pm/CR-60-work/requirements-link-audit-dispatch10.log`
