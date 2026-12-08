# Independent glossary review

**Review ID:** GLO-RVW-B21-2026-12-06  
**Stance:** Independent systems-engineering reviewer  
**Input:** `.pm/CR-60-work/glossary-draft.md` Draft 0.2; `docs/architecture.md`; `docs/requirements.md`; cited design and test sources  
**Tracker:** `chess-a0r.3.188.3` · B21

## Verdict

**Accept with comments; one minor acceptance item remains open.** The glossary is internally coherent, its cross-reference definitions resolve, and its coverage index represents all 63 architecture section/subsection rows and all 14 Mermaid diagrams. The terminology coverage is credible but the acceptance criterion about first-use expansion is not fully evidenced: the glossary supplies expansions, while the architecture still uses some abbreviations without expanding them at first use.

## Acceptance criteria

| Criterion | Verdict | Evidence |
|---|---|---|
| Covers current architecture and diagram terms, acronyms and abbreviations | Met with comment | The coverage matrix at glossary lines 277–343 contains 63 section/subsection entries. I independently counted 14 Mermaid blocks in `docs/architecture.md` (lines 34, 95, 222, 432, 527, 803, 856, 1058, 1095, 1130, 1207, 1389, 1559, 2045) and confirmed the matrix assigns D01–D14. The glossary includes corresponding platform, protocol, chess, engine, persistence, dependency and verification term groups. The matrix is representative/group-based rather than a per-token inventory, so it is useful coverage evidence but cannot alone prove every natural-language term was captured. |
| Gives concise definitions and context consistent with controlling project sources | Met | Sampled chess/game definitions against RULE-1/RULE-2 and the game-state and rating sections; persistence definitions against §§7.1–7.6 and the data/recovery requirements; platform/security definitions against §§2, 6, and 8. Definitions generally separate project-specific decisions from general meaning and cite source locations. The unresolved XDG and identifier-boundary topics are explicitly surfaced at glossary lines 345–351 rather than silently resolved. |
| Does not create new requirements or decisions | Met | Definitions are explanatory and repeatedly defer exact contract meaning to cited requirements/design. The draft says it is not an acceptance record (line 5); XDG is explicitly not adopted as a storage decision (line 215); future network terms are identified as future/rejected scope (lines 213 and 329). I found no new “shall” requirement or unrecorded decision in the reviewed material. |
| Expands abbreviations on first use where appropriate | Partially met — GLO-R1 | The glossary expands many entries (for example TUI/GUI, WAL, APFS, CORS/CSP, FIDE), but it does not demonstrate that first use in the architecture is expanded. The architecture's first TUI occurrence is in the D01 label at line 42; WAL appears in that diagram at line 63; and FIDE appears in prose at line 127 without an expansion. Those definitions exist in the glossary, but the architecture text itself has no first-use expansion. Whether to change the architecture or explicitly scope the criterion to the glossary needs a recorded disposition. |
| Independent coverage and consistency review | Met | This report is separate from the glossary draft and its author pass. |

## Findings

| ID | Severity | Rule / characteristic | Evidence | Impact | Recommended action |
|---|---|---|---|---|---|
| GLO-R1 | Minor | Acceptance criterion: abbreviations expanded on first use where appropriate | `docs/architecture.md:42` uses `TUI` in the D01 diagram label; `docs/architecture.md:63` uses `WAL`; `docs/architecture.md:127` uses `FIDE` without spelling out the term at first use. The glossary expands these at `.pm/CR-60-work/glossary-draft.md:30, 109, 161`. | Readers still need to consult the glossary for expansions at first occurrence in the architecture. The criterion's intended document boundary is ambiguous for this glossary-only task. | Either make targeted first-use expansions in the architecture (including diagram labels where appropriate) under the applicable change control, or have the PM/human record that this criterion applies to glossary entries only and close the finding with that scope rationale. Do not silently treat glossary presence as first-use expansion in the architecture. |

## Additional checks and limits

- The coverage index has 63 entries and maps 14 unique diagram IDs. D08 is intentionally referenced from both §6.1 and its “Screens” subordinate row; it is not an extra diagram.
- All 68 Markdown reference labels used by the glossary have definitions; no undefined reference label was found. This checks reference-label pairing, not every linked target or anchor.
- The architecture file was 2,371 lines during the author pass as stated in the draft. Because the architecture cleanup is proceeding in parallel, the matrix must be rechecked against the final architecture disposition before the glossary is accepted.
- I did not re-run Mermaid parsing, full repository links, or external source checks; those are outside this glossary review and should be evidenced by the respective architecture task.

## Disposition

**Accept with comments, pending GLO-R1 disposition.** The glossary is suitable for use after the architecture version is stabilized and the first-use expansion boundary is resolved.
