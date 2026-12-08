# CR-60 Combined Independent Review — B22 Glossary and Requirements

**Review ID:** CR-60-RR-B22-COMBINED-D14  
**Date:** 2026-12-06  
**Owner:** Independent systems-engineering reviewer  
**Stance:** Reviewer  
**Work products:** `chess-a0r.3.188.3` dispatch 4; `chess-a0r.3.188.4` dispatch 13  
**Overall disposition:** Requirements work product accepted. Glossary accepted with a human scope disposition still needed for GLO-R1; the reviewer does not decide that scope.

## 1. Glossary review — `chess-a0r.3.188.3`

### Acceptance criteria

| Criterion | Result | Evidence and assessment |
|---|---|---|
| Covers terms, acronyms, and abbreviations in the current architecture and diagrams | **Met with comment** | The coverage matrix maps 63 architecture section/subsection rows and diagrams D01–D14. Current `docs/architecture.md` remains 2,371 lines. The glossary’s domain, platform, persistence, protocol, verification, decision, and reference groups cover the mapped topics. As in the prior review, this is a representative group-based index rather than an exhaustive token-to-entry inventory, so it is credible but not a mechanical proof of every prose term. |
| Provides concise definitions and context consistent with controlling sources | **Met** | Sampled chess/game-state, persistence, platform/security, engine, test, and licensing entries against the cited requirements and architecture/design sources. Definitions include project context and source references; open topics such as XDG and identifier boundaries are surfaced as unresolved rather than decided in the glossary. |
| Does not create new requirements or decisions | **Met** | The draft identifies itself as explanatory, not an acceptance record. Sampled entries defer contract meaning to controlling requirements/design sources; no new binding requirement or unrecorded project decision was found. |
| Expands abbreviations on first use where appropriate | **Met in current architecture text; scope disposition pending** | The prior GLO-R1 examples now show first-use expansions in the architecture: `TUI (terminal user interface)` at line 42, `WAL (write-ahead log)` at line 63, and `FIDE (Fédération Internationale des Échecs)` at line 127. This resolves the cited textual omissions. The prior finding also raised a human-only boundary question about whether the glossary task itself must change architecture text. The reviewer does not decide that scope; see options below. |
| Fixed `[Rreg]` link | **Partially met** | `.pm/CR-60-work/glossary-draft.md:437` now targets `../../docs/requirements.md#L1232`, which resolves to the `Open Questions` heading. The glossary label and its uses refer to the requirements register; that register starts at line 1292. The whole-repository scanner reports no broken anchor, but this target does not navigate to the named register. See GLO-R2. |
| Independent coverage and consistency review | **Met with GLO-R1 comment** | This review is independent of the glossary author pass and reuses the B21 review as the comparison baseline, rechecking the changed pointer and first-use examples against current architecture text. |

### Glossary disposition and GLO-R1 options

**Verdict: Accept with comments, pending two dispositions.** The observed first-use omissions are now expanded in the architecture. The reviewer does not make the human-only GLO-R1 scope decision. The `[Rreg]` anchor resolves syntactically but should target the actual register at line 1292. Recommended options for the PM/human are:

1. Record GLO-R1 as resolved because the current architecture now expands the cited terms at first use, without requiring a glossary-owned architecture change; or
2. Record that the glossary acceptance criterion applies only to expansion of glossary entries, and explain why architecture first-use edits are outside this task.

Either option should be stated in the tracker/review disposition rather than inferred. The coverage matrix should be reconfirmed if the architecture changes after this review.

For GLO-R2, update the link target to the register heading (currently `#L1292`) and rerun the local reference check. This navigation correction need not alter glossary definitions.

### Glossary finding

| ID | Severity | Rule / characteristic | Evidence | Impact | Recommended action |
|---|---|---|---|---|---|
| GLO-R2 | **Minor** | Traceability / source-reference accuracy | `.pm/CR-60-work/glossary-draft.md:437` defines `[Rreg]` as `../../docs/requirements.md#L1232`, which targets `## Open Questions`; the requirements register heading is `### TBD / TBR / TBC register` at line 1292. | The target exists, so automated link validation passes, but the label and uses do not take readers directly to the named register. | Retarget `[Rreg]` to the current register heading and check its uses. This review does not edit the glossary. |

### Glossary limits

- The 63-row matrix is representative/group-based, not a tokenized exhaustiveness proof.
- The prior review found all 68 glossary reference labels paired with definitions; this review independently checked all 78 current local reference definitions for missing files/out-of-range line anchors (0 failures). The prior count differs because it counted labels used in the earlier draft; current file contains 78 definitions.
- No Mermaid parser or external source validation was run in this pass. The previous independent review also did not treat those as glossary acceptance checks.

## 2. Requirements evidence review — `chess-a0r.3.188.4`

### Acceptance criteria

| Criterion | Result | Evidence and assessment |
|---|---|---|
| Active requirements present current requirements, definitions, verification, and decisions without embedded history | **Pass, carried from dispatch 11 review** | The prior independent report checked the current/history boundary, v1.0/TBC-11 separation, TBR-4, PLAT-4, PLY-2/PLY-4, retained status/approval/verification content, the ledger, and all 36 quoted source strings. No dispatch-12 change to requirements or changelog is claimed. |
| Historical amendments preserve identifiers, approvals, dates, and traceability | **Pass, carried from dispatch 11 review** | The dispatch-11 independent comparison found 36/36 quoted strings matching `ac10bb6`, 522/522 current-source ledger rows, and resolved links in both requirements-document directions. Dispatch 12 updated evidence only. |
| All in-repository links and references resolve | **Pass; RR-B21-08 resolved** | Independently reran `python3 .pm/CR-60-work/audit-requirements-links.py`: 354 Markdown files scanned, 163 relevant local references, 68 requirements→changelog and 44 changelog→requirements references resolved, 0 unresolved anchors. This agrees with the dispatch-12 evidence. The former glossary pointer now targets line 1232. `git diff --check` passed. |
| No requirement wording, verification status/case, approval, or decision changed during extraction | **Pass for reviewed extraction scope** | Dispatch 12 reports an evidence-only change for RR-B21-08; the active requirements and changelog were not modified in that dispatch. The dispatch-11 review independently checked the named current decision/status cases and exact ledger lines. |
| Independent review confirms completeness, consistency, and traceability | **Pass** | Dispatch 11 supplied the independent technical review; this report verifies the final audit claim and resolves the sole remaining repository-link issue. The earlier dispatch-11 finding report accurately captured the state at that time but its statement that RR-B21-08 remained open is superseded by the dispatch-12 repair and this scan. |

### Requirements disposition

**Verdict: Accept with an evidence update comment.** The post-resolution audit claim matches an independent rerun. RR-B21-08 is resolved. This report supplements, rather than edits, the dispatch-11 review artifact; its earlier unresolved-link finding remains an accurate historical record of the state reviewed then. The evidence report still labels the independent-review criterion “pending”; that was true when dispatch 12 was written, and should be refreshed to link this report before the evidence package is treated as current.

| ID | Severity | Rule / characteristic | Evidence | Impact | Recommended action |
|---|---|---|---|---|---|
| REQ-EVID-01 | **Editorial** | Evidence status currency | `.pm/CR-60-work/requirements-extraction-evidence-2026-12-06.md` says the independent review is pending. This report now supplies that review. | Readers of the evidence report alone may not see that the acceptance review has occurred. | Add this review report as the independent-review evidence and update the pending label. No requirements or changelog content needs to change. |

### Requirements limits

- This invocation reviewed dispatch-12’s evidence-only update and reran the link audit; it did not repeat the 522-row comparison or 36-excerpt comparison. Those were independently performed and recorded in `.pm/CR-60-work/independent-review-requirements-b21-final3-2026-12-06.md`.
- The repository scanner validates local Markdown links/reference definitions and anchors. It does not inspect external repositories, generated consumers, or non-Markdown references.
- No product verification, licensing analysis, or substantive requirements adequacy assessment was performed.

## Findings and next step

GLO-R2 is a minor navigation finding, and REQ-EVID-01 is an editorial evidence update. GLO-R1 remains a human scope disposition only; the reviewer has not chosen between the options above. Requirements issue `.188.4` meets its technical acceptance criteria after RR-B21-08 repair. PM should route the `[Rreg]` correction to the glossary author and record the GLO-R1 disposition with the human before updating tracker statuses through the normal review gate. This report does not close either issue or modify author artifacts.
