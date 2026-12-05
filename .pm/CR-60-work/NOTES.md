# CR-60 architecture cleanup: work so far (2026-12-05)

Brian approved starting on a copy ("B"). `docs/architecture.md` is unchanged. B21 is not recorded; child tasks are still deferred.

## Done (script, not reviewed)
- `architecture.md` (copy): the opening history block (143 lines) replaced by a short status paragraph.
- `architecture-changelog.md`: that block, word for word. Script check: no source line missing from the two files together.
- `history-markers-remaining.tsv`: line, section and start of each line still carrying a history marker (rough pattern match).

## Not done
- Sections 1 to 14 are not rewritten; dated notes remain inline. Section 11 (decisions) is untouched: decide first whether decisions stay or move to their own log.
- Status paragraph wording needs checking (the old status line listed D-21 as deferred and "every decision is AGREED"; it moved to the log).
- Open items that were listed at the top must be checked against section 14.
- Links into the old opening block from other files, link anchors, Mermaid validation, independent architecture review.
- Re-apply to the live file: other uncommitted work does not touch architecture.md as of this note; recheck with git diff before copying.

## Largest remaining history-marked sections (KB of marked lines)
- 11. Decisions: 117
- 11.4 Amendment 8: stored-format batch, items for Brian, drafted logging text (APPROVED by Brian, 2026-11-04; addenda A to D): 61
- 14. Assumptions and open items: 25
- 7.6 Move journal: the local cache that always wins (Q54, D-23): 22
- 5.7 Internal interface contracts: 13
- 4.6 Computer Players: 10
- 11.3 Door type, consequences, and revisit triggers: 9
- 3.4 Baseline versions (CR-7.3, FIND-006): 9
- 11.2 Decision log: 7
- 7.2 Data model (baseline v1.0): 6

## requirements.md (.3.188.4), done by script 2026-12-05, not reviewed
- Copy `requirements.md` and draft `requirements-changelog.md`: amendment narratives, the change-history table, the baseline-v1.0 state summary and the long status cell moved word for word. 470 KB to 415 KB; requirement headings unchanged (86).
- Source lines not found verbatim in the two files: 1 (expected: the closing "Decisions are logged" line, kept without its bullet dash).
- Not done: amendment notes inside requirement entries (about 102 KB of marked lines, rough match) are untouched; the Decision Log (166 KB) stays in place (decide whether it moves); status wording and baseline statement need checking; inbound links; independent requirements review.
- Copied from the working tree, which holds uncommitted edits to `docs/requirements.md` from the December 5 Codex session. If that file changes, rerun before applying.
Applied to the live files 2026-12-05; superseded. See HANDOFF section 15.
