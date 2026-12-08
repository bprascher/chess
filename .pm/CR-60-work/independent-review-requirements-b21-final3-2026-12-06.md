# CR-60 Requirements Independent Review — Dispatch 11

**Artifact ID:** CR-60-RR-B21-REQ-D11  
**Version:** 1.0 · **Date:** 2026-12-06  
**Owner:** Independent systems-engineering reviewer  
**Baseline:** B21 · **Issue:** `chess-a0r.3.188.4`  
**Stance:** Reviewer  
**Verdict:** Accept with comments; acceptance remains incomplete until one in-repository stale reference is corrected and the full link scan passes.

## Scope and method

Independently reviewed the current requirements and changelog, the 522-row classification TSV, the evidence report, the dispatch-10 changes, prior findings RR-B21-06/-07, and the residual-history searches. Rechecked PLAT-4, PLY-2, PLY-4, TBR-4, TBC-11, all quoted source excerpts, ledger source lines, and links in both directions. Re-ran the repository link auditor and `git diff --check`. Did not edit author artifacts or close the issue. No product tests or requirement-quality assessment were in scope.

## Acceptance criteria

| Criterion | Result | Evidence and assessment |
|---|---|---|
| Current requirements, definitions, verification cases, and decision state appear without an embedded historical change log | **Pass for reviewed extraction scope** | The dated v1.0 snapshot is now a link at `requirements.md:7`; the unqualified current status definitions and change-control policy remain at lines 9–17. TBC-11 at line 1352 retains current Open state, owner, close-by, non-blocking code/release handling, caveats, and a chronology pointer. TBR-4 at line 1338 retains CR-15 closure/acceptance and verification mapping. PLAT-4 and PLY-2/PLY-4 current approved behavior remain. The targeted history search returns current definitions/status, operative product “replace” behavior, and concise trace pointers; the broader matches are dated current decisions or verification and do not form copied change-log blocks. |
| Historical amendments transferred to a separate log with dates, identifiers, approvals, and traceability retained | **Pass for inspected transferred material** | Independently counted 36 Markdown blockquote source strings and found 36/36 exact substrings in `git show ac10bb6:docs/requirements.md`. The dated v1.0 status snapshot and TBC-11 CR-21/CR-25 chronology are present in the changelog, with current-entry pointers. The 522-row ledger has 514 retained current-source rows and 8 extracted-history pointers, each with a non-empty rationale. |
| All in-repository links and references are updated | **Not met** | The repository-wide auditor scanned 352 Markdown files and 163 local references to the two requirements artifacts. It found zero unresolved links from `requirements.md` to the changelog (68 references) and zero unresolved reverse links (44 references), including the 13 repaired Current-entry links. It still finds `.pm/CR-60-work/glossary-draft.md:437` pointing to `requirements.md#L1371`; the current target has 1370 lines. Because the criterion says all in-repository references and the pointer is within this repository, a separate task ownership boundary does not make it compliant. See RR-B21-08. |
| No requirement wording, verification status/case, approval, or decision changes during extraction | **Pass for reviewed extraction changes** | The reviewed changes separate dated history and repair navigation while the cited PLAT-4, PLY-2/PLY-4, TBR-4, TBC-11 current text and status remain. Ledger exact-line comparison is 522/522 against the current document. `git diff --check` passes. This is a scoped comparison, not a claim that pre-existing workspace changes were independently authored or validated here. |
| Independent review confirms completeness, consistency, and retained traceability | **Pass with comment** | Current/history placement, excerpt provenance, ledger line/rationale coverage, the named decision/status cases, and links within both requirements artifacts were rechecked. The stale inbound glossary reference prevents full repository-wide link acceptance until repaired and rescanned. |

## Independent checks

| Check | Result |
|---|---|
| Current requirement line count / ledger rows | 1,370 / 522 |
| Ledger exact current source text comparison | 522/522 exact; 0 mismatches; 0 empty reasons; 0 duplicate line numbers |
| Changelog blockquote excerpt comparison | 36/36 exact source substring matches against `ac10bb6:docs/requirements.md` |
| `requirements.md` → `requirements-changelog.md` | 68 references; 0 unresolved |
| `requirements-changelog.md` → `requirements.md` | 44 references; 0 unresolved |
| Repository-wide Markdown scan | 352 files; 163 relevant local references; 1 unresolved target (glossary pointer below) |
| `git diff --check` | Passed |

The ledger dispositions comprise 514 retained rows and 8 history pointers. The eight pointers distinguish navigation to extracted history from retained current policy, behavior, status, verification, approval, or provenance. The tested residual-history patterns produce current status definitions, operative behavior (including application/import replacement behavior), current dated decisions or verification, and pointers to extracted history. No remaining embedded v1.0 snapshot or repeated TBC-11 CR-21/CR-25 status chronology was found in the active document.

## Findings

| ID | Severity | Rule / characteristic | Evidence | Impact | Recommended action |
|---|---|---|---|---|---|
| RR-B21-08 | **Minor** | Traceability / acceptance criterion coverage | `.pm/CR-60-work/glossary-draft.md:437` contains `[Rreg]: ../../docs/requirements.md#L1371`; `docs/requirements.md` currently ends at line 1370. The whole-repository scanner reports this as its sole unresolved requirements-document anchor. | The glossary reader cannot navigate to the referenced register entry. It also means “All in-repository links and references are updated” is not yet satisfied, even though the author of `.188.4` was instructed not to edit the glossary artifact. | Route the one-line pointer update to the existing glossary owner/task `.188.3` and rerun the whole-repository link scan before accepting this criterion. If `.188.3` is not the appropriate owner, PM should assign the correction explicitly; do not waive the criterion as out of scope. |

### Prior finding disposition

- **RR-B21-06 — Resolved.** The dated v1.0 baseline status snapshot and TBC-11 event chronology now reside in the changelog. Active requirements retain current document-control metadata, change-control policy, status definitions, and TBC-11 current state/owner/close-by/non-blocking treatment.
- **RR-B21-07 — Resolved.** The 13 “Current entry” links called out in the prior report now use current line anchors. The reverse link scan reports 44 references and no unresolved anchors.
- **RR-B21-03 — Resolved for inspected locations.** PLAT-4 current approved behavior and PLY-2/PLY-4 approved behavior remain. TBR-4 keeps CR-15 closure, acceptance, and CT mapping; prior CR-12/13/14 chronology is available through its history link.

## Limits

- The exact history-source comparison treats each of the 36 blockquote lines as a source excerpt string. It does not claim that every prose summary in the changelog is verbatim source text; those summaries retain their dates, IDs, and trace links and were inspected for the cited material.
- The link auditor parses local Markdown links and reference definitions and validates anchors against repository Markdown. It does not inspect generated consumers, external repositories, or non-Markdown references. The separate non-Markdown filename search was reported empty by the author; I did not independently rerun that query in this pass.
- No product verification, licensing analysis, or substantive adequacy review of system requirements was performed.
- Pre-existing workspace edits are outside this extraction review except where named above.

## Assumptions and next step

`ac10bb6` is the intended source snapshot for the quoted historical excerpts. Keep current requirements, decision/status values, verification mappings, and approvals authoritative in the active document.

**Open item:** RR-B21-08, one stale inbound glossary pointer.  
**Questions:** None for the independent review disposition.  
**Next step:** Route the pointer correction to `.188.3`, rerun the repository-wide anchor scan, then reconsider closure of `.188.4`. This report does not change the baseline or approve any requirement decision.
