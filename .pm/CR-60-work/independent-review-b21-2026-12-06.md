# Independent architecture review — B21

**Date:** 2026-12-06  
**Mode:** Review / Review Board stance  
**Scope:** Current `docs/architecture.md`, `docs/architecture-changelog.md`, their delta from `ac10bb6`, and source decision/approval traces relevant to the delta. This is a documentation-change desk review, not a full architecture ATAM or an approval of product implementation.  
**Gate:** G0 documentation-only change; no new architecture decision. The underlying architecture contains higher-gate decisions, whose original gates and approval authorities remain controlling.  
**Skills:** `architecture-governance` and `architecture-evaluation`.

## Criterion results

| Acceptance criterion | Result | Independent evidence and scope |
|---|---|---|
| Internally consistent current architecture | **Partial** | The delta correctly presents the D-112 range (`1320..=3190`) as current and expressly labels the earlier proposal/unknown wording as historical; the ASM-3 current-status cell lists what remains open. The CR-59 paragraph in §3.2 labels the API and factory content as approved design, while preserving Not Run verification and implementation status as separate matters. However, §4.6 and ASM-3 still require reading through a long, mixed dated record to separate present status from historical statements. This is materially clearer but not a fully consolidated current description. Evidence: `docs/architecture.md` §3.2, §4.6, §14 ASM-3; §11 D-112. |
| Diagrams agree with narrative | **Partial** | Revision 2 changed no Mermaid blocks in the source diff; all **14/14** blocks in `docs/architecture.md` parse with the command below. This establishes syntax and no diagram edits in this revision, not semantic agreement of all 14 diagrams with the current narrative. Spot-check: §2 runtime context describes three front ends and the diagram shows CLI, localhost server/browser and Tauri paths. No exhaustive diagram-by-diagram semantic trace was performed. |
| Dated history and references retained | **Partial** | The top-level architecture status links to the changelog, which has the dated CR-60 revision 2 record and preserves the earlier D-42 spelling in its decision row while documenting D-68's later format. The change log records the D-112 and CR-59 sources. Inline dated amendment notes remain, notably the lengthy Addendum J/K material in §4.6 and historical proposal wording in ASM-3. Thus retention is evidenced, but extraction and separation from the current description are incomplete. |
| Identifiers and approvals unchanged | **Pass for reviewed delta** | `git diff --numstat ac10bb6 -- docs/architecture.md docs/architecture-changelog.md` reports 6 additions/4 deletions in architecture and 21 additions/0 deletions in changelog. The relevant current text cites D-68, D-112, CR-59 without changing their identifiers. Source traces: D-68 row in `docs/architecture.md` §11 records Brian's 2026-11-04 approval; D-112 row records Brian's 2026-11-09 decision; App SDD §11.10–11.10.3 retains CR-59 approval wording and Not Run tests. This conclusion is limited to the documentation delta and these affected source traces, not every approval in the repository. |
| In-repository links/references updated | **Partial** | The changed architecture header links to `architecture-changelog.md`; the new changelog text links to the D-112 row, Stockfish evidence, App SDD §11.10 and requirements decision log. Prior recorded PM evidence reports a Marked 12.2.0 scan across 333 Markdown files, checking 428 inbound local references to the two live architecture docs with zero unresolved file/heading targets (GitHub `#L` counted as line refs). I did not independently rerun that scan because the command/script was not present in the supplied evidence. Its scope is inbound references to these two targets, not all Markdown links in the repository. |
| Mermaid diagrams validate | **Pass** | Ran exactly: `node /private/tmp/chess-mermaid.CYzJBY/scripts/validate-mermaid.mjs docs/architecture.md docs/architecture-changelog.md` from repository root. Result: `14/14 mermaid blocks parsed OK`. Changelog contains no Mermaid blocks. Parser success does not validate diagram readability or semantics. |
| No decision/traceability loss | **Partial** | The reviewed revision preserves the D-42 historical row and D-68 accepted format, D-112 current accepted value and residual open items, and CR-59 links to its approval/design source. No relevant identifier or approval changed in the diff. But extensive remaining dated notes have not all been individually reconciled to current decisions; therefore no-loss across the entire architecture cannot be established from this bounded review. |

## Findings

### FND-B21-01 — Major — Current/history boundary remains difficult to interpret

**Lens:** Evolution / simplicity. **Targets:** `docs/architecture.md` §4.6 and §14 ASM-3; `docs/architecture-changelog.md` CR-60 revision 2 record.  
**Evidence:** §4.6's current paragraph explicitly states D-112 and lists remaining open items, but the same section retains the older Addendum J proposal and Addendum K decision in full. ASM-3's status cell says facts (1) and (2) are closed, while its evidence cell includes the historical sentence “ASM-3 stays open until Brian says otherwise.” It is labeled historical/proposed, so this is not a proven decision reversal, but the reader must reconcile multiple status layers. The changelog itself acknowledges 306 marker-bearing lines with 36 unresolved and 52 unresolved/mixed classifications and says they are candidates, not dispositions.  
**Required action:** Keep the status distinctions explicit and complete source-backed disposition of remaining mixed/unresolved notes before claiming the architecture is a single current description. Do not alter decisions or approvals without their authority.

### FND-B21-02 — Minor — Repository reference audit not independently reproducible here

**Lens:** Traceability. **Targets:** inbound references to `docs/architecture.md` and `docs/architecture-changelog.md`.  
**Evidence:** PM's recorded result is 428 references across 333 Markdown files with zero unresolved targets using Marked 12.2.0. The scan command/script was not included in the evidence I inspected, so I cannot independently reproduce it. Reported scope excludes a general audit of all repository links and does not prove non-Markdown references are current.  
**Required action:** Preserve the scan command and output with the review evidence, or bound the acceptance claim to the audited inbound references.

## Review limits and verdict

No architecture decisions were made or changed by this review. No product tests were run. I did not independently enumerate every decision/approval row, validate all repository links, or semantically trace every diagram to every narrative statement. The stale marker inventory is explicitly heuristic; its unresolved classifications are prompts for review, not findings that each line is erroneous.

**Verdict: Approve with conditions for the bounded revision 2 corrections.** The current hash spelling is consistent with approved D-68 and the source decision/approval traces checked here remain intact. Do not treat the broader architecture consolidation/reconciliation as complete: resolve FND-B21-01 and retain reproducible evidence for FND-B21-02. Mermaid syntax validation passed. This report does not claim human sign-off.

**Prior-review convergence:** After forming the assessment above, I read `.pm/CR-60-work/architecture-review-resume-2026-12-06.md`. Findings converge on incomplete current/history separation and the need to bound or reproduce the repository reference audit. One difference: this review reran Mermaid validation successfully (the prior report records a missing-`jsdom` failure for a different validator path); the designated temporary validator path now parses all 14 blocks. The prior report's broader caution that this is not a full semantic diagram review remains applicable.
