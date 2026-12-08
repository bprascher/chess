# CR-60 Requirements Independent Review — Dispatch 9

**Artifact ID:** CR-60-RR-B21-REQ-D9  
**Version:** 1.0 · **Date:** 2026-12-06  
**Owner:** Independent systems-engineering reviewer  
**Baseline:** B21 · **Issue:** `chess-a0r.3.188.4`  
**Stance:** Reviewer  
**Disposition:** Rework required. The dispatch-7 phrase extraction is substantially complete, but the document-level current/history boundary and changelog trace links still have material gaps.

## Scope and method

Reviewed the current `docs/requirements.md`, `docs/requirements-changelog.md`, the 522-row classification TSV, the current evidence report, the dispatch-7/8 changes, and the prior RR-B21-04/-05 findings. Rechecked PLAT-4, PLY-2, PLY-4, and TBR-4; the 29 exact excerpt strings; the 41-line residual-history search; other dated status sequences; and current-entry links from the changelog to the requirements document. No author artifacts were edited. No product tests or requirement-quality analysis were performed.

## Acceptance criteria

| Criterion | Result | Evidence and assessment |
|---|---|---|
| Current requirements, definitions, verification cases, and decision state appear without an embedded historical change log | **Partial** | RR-B21-04 examples (PLY-5, RULE-2, GUI-5 and the additional identified replacement narration) are now concise current-entry pointers; operative uses of “replace” are product behavior. However, the dated v1.0 baseline snapshot and repeated TBC-11 status chronology remain in the active document. See RR-B21-06. |
| Historical amendments transfer with dates, identifiers, approvals, and traceability | **Partial** | All 29 Markdown blockquote excerpt strings in the changelog were independently compared, with whitespace normalization, to `ac10bb6:docs/requirements.md`; all 29 match. The active-document pointers for those sections exist, but 13 changelog “Current entry” links point to headings that do not exist under those anchor names. See RR-B21-07. |
| All in-repository links and references are updated | **Not met** | I independently checked the 63 Markdown links from `requirements.md` to `requirements-changelog.md`; all 63 heading targets resolve. The reverse links in the new/current-entry sections of the changelog include 13 stale heading anchors, including RULE-2, ENG-1, PLY-4/ELO-1, IF-5, ELO-2, UI-1/UI-2, ANA-1, GUI-2/GUI-5, NFR-4, and DAT-4. The author’s reported 142-reference/zero-error scan is therefore not supported by the current file state. |
| No requirement wording, verification status/case, approval, or decision changed during extraction | **Pass for the reviewed dispatch-7 changes** | The current PLAT-4 SIGHUP rule and G3 approval trace remain; PLY-2 Q48 and PLY-4 Q41/Q70 behavior remain; TBR-4 remains closed/accepted by CR-15 with CT-ST-085, CT-ST-001, and CT-APP-33 mapping intact. The changed lines replace historical narration with pointers or current labels. `git diff --check` passes. This is limited to the reviewed extraction changes and does not assess unrelated/pre-existing worktree edits. |
| Independent review confirms completeness, consistency, and retained traceability | **Partial** | The cited behavior/status evidence and 29 excerpts are traceable. RR-B21-06 and RR-B21-07 prevent acceptance of the full cleanup. |

## Findings

| ID | Severity | Rule / characteristic | Evidence | Impact | Recommended action |
|---|---|---|---|---|---|
| RR-B21-06 | **Major** | Completeness / current-history separation | `docs/requirements.md` lines 7–10 are explicitly a dated “Baseline statement (v1.0, 2026-10-26)” and list the then-open TBDs and status (“No detail is TBR”). They remain duplicated in the current requirements document although the change log already holds the full v1.0 history. Line 16 keeps point-in-time claims “none remain at v1.0” and “all accepted by Q75 at v1.0” inside the status legend. The broader history scan also misses the dated TBC-11 status sequence at line 1355: CR-21 (2026-11-09) and CR-25 (2026-11-11) each restate “STILL OPEN” and non-blocking handling while the register’s current state is already Open. | The dated baseline block and repeated TBC-11 event history are snapshots/chronology, not current requirements or necessary current status definitions. They preserve redundant historic status in the live requirements presentation and are outside the 41-line regex disposition that the evidence calls complete. | Keep the concise document-control row, current status definitions, and current TBC-11 state/owner/close-by/non-blocking disposition. Move the v1.0 baseline snapshot and the superseded/redundant TBC-11 status events to the change log with current-entry pointers. Remove only the point-in-time qualifiers from the status legend; do not alter the current requirements or open-item status. |
| RR-B21-07 | **Major** | Traceability / hyperlink integrity | Changelog “Current entry/entries” links do not match current requirement heading anchors at lines 699 (RULE-2), 707 (ENG-1), 719 (PLY-4 and ELO-1), 727 (IF-5), 739 (ELO-2), 757 (UI-1), 765 (UI-2), 773 (ANA-1), 781 (GUI-2), 789 (GUI-5), 797 (NFR-4), and 807 (DAT-4). Example: line 699 links to `#rule-2-agreed-2026-10-26-q60-draw-resignation-and-abort`, while the current heading is “RULE-2 (AGREED; amended 2026-10-26, Q42/Q52/Q60) Game end actions.” | The new historical excerpts do not reliably lead back to their current controlling requirement entries. This fails the link/reference acceptance criterion and undermines bidirectional traceability. | Update each link to the anchor generated from the actual current heading, or use a stable explicit anchor. Re-run the same full-repository scan after fixing and retain the exact scanner/dependency/version and output. |

## Prior findings and the residual-history search

- **RR-B21-03:** substantially addressed. PLAT-4 retains current SIGHUP behavior and approval while pointing to moved older wording/revert path; PLY-2 and PLY-4 retain current approved behavior and point to extracted old rules; TBR-4 retains CR-15 closure and the verification map, with earlier CR-12/13/14 status moved to the changelog.
- **RR-B21-04:** resolved for its cited “This replaces…” examples. These are now history pointers. The product-operational uses of “replace” (installing the app/symlink, import collision behavior, and backup replacement) are current behavior, not historical prose.
- **RR-B21-05:** resolved. The ledger now has 522/522 exact line-to-source matches.

The evidence report’s residual query returns 41 lines. I classify them as follows:

| Match group | Lines | Assessment |
|---|---|---|
| Point-in-time v1.0 status | 7, 8, 16 | Historical snapshot; move the baseline summary and retain only current status definitions/document-control metadata. Lines 9–10 are part of the dated baseline block but do not match this particular search expression. |
| Current product uses of “replace” | 107, 108, 529, 582 | Operative behavior (CLI link replacement, app update, import behavior, and v1 backup behavior); retain. |
| Current requirement/approval/verification text | 84, 585, 734, 1131, 1341, 1356 | Mostly current rule, test, open/closed state, or approval evidence. Retain current facts and concise trace pointers; TBC-11’s repeated chronology is a separate search gap below. |
| Concise pointers to extracted history | 135, 159, 198, 220, 231, 250, 297, 305, 351, 386, 443, 525, 567, 760, 776, 801, 802, 806, 825, 826, 827, 878, 948, 1104, 1118, 1133, 1257 | Navigation/provenance links, not copied history blocks; retain if the destinations resolve. The 13 stale reverse links in RR-B21-07 are not covered by these source-to-log pointers. |
| Current definitions/reference to implementation steps | 1296 | Current glossary/status/sequence context; retain. |

The evidence’s 41-line search is not sufficient on its own to declare all residual history complete: TBC-11 line 1355 contains two date-stamped status-event notes but does not match that regex. A document-wide search must include status-event markers such as `Status YYYY-MM-DD`, `STILL OPEN`, and duplicated dated approvals, then disposition each result.

## Verification and limits

- Blockquote excerpt comparison: **29/29 exact normalized matches** to `ac10bb6:docs/requirements.md`.
- Classification ledger: **522 rows**, 515 retained and 7 extracted-history pointers; **522/522** exact current line matches; no empty reasons or duplicate line numbers.
- Requirements-to-changelog links: **63 links, 0 missing anchors** in the current document.
- Changelog-to-current requirement links: identified **13 stale heading anchors** at the locations listed in RR-B21-07. The author’s broader scan claims 344 Markdown files / 142 references / zero unresolved; I did not independently reproduce that claimed count, but the listed mismatches are directly checkable against current headings.
- Residual-history query: **41 lines**, grouped above; additional TBC-11 status chronology was found by a separate status-date search.
- `git diff --check` over current requirements, changelog, ledger, and evidence: passed.
- No product verification was run. This review does not decide legal or licensing questions or validate the correctness of system requirements.

## Assumptions and next step

`ac10bb6` is the intended source snapshot for history excerpts. Retaining current requirements, current decision/status values, verification mappings, and approval authority takes precedence over deleting their source trace.

Address RR-B21-06 and RR-B21-07, then repeat the full link audit and status/history search. Do not close `chess-a0r.3.188.4` until an independent reviewer verifies the resulting diff and all acceptance criteria. This review does not alter the B21 baseline or approve a requirements decision.
