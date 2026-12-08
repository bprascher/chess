# Independent architecture review — B21 dispatch 5

**Date:** 2026-12-06  
**Mode:** Review / Review Board stance  
**Scope:** Current `docs/architecture.md`, `docs/architecture-changelog.md`, dispatch-4 marker dispositions, and the prior findings. Documentation-only desk review; no architecture decision or implementation approval.  
**Project gate:** G0 text-only. **Risk score:** blast 1, reversibility 0, novelty 0, regulatory/safety 0, cost 0, data sensitivity 0, coupling 0 = 1 (R0).  
**Skills:** `architecture-governance`, `architecture-evaluation`.

## Criterion results

| Acceptance criterion | Result | Evidence and limit |
|---|---|---|
| One internally consistent current architecture description | **Partial** | The principal conflict in §4.6 is resolved: current D-112 value/status is stated once, and the old Addendum J/K passages are pointers to the changelog. The current ASM-3 row also states D-112 closure and lists the remaining open items, while the historical row is preserved in the changelog. However, §8.2 still contains the full Addendum J proposal (`docs/architecture.md` §8.2, “PROPOSED, not approved,” including “the pin is not applied” and “Step 2 stays as written”) alongside the later Addendum K statement that step 1 is chosen (`docs/architecture.md` §8.2, D-112/D-115 note). The text is date-labelled, but the historic proposal remains embedded in the current description and is also represented in the changelog. The document's opening status text still permits dated notes to differ from preceding text and says the note is later. This leaves the current/history boundary incomplete. |
| Diagrams agree with narrative | **Partial** | Dispatch 4 changed no Mermaid blocks. The designated validator passed `14/14 mermaid blocks parsed OK`. This verifies syntax, not semantic agreement. The affected §4.6 roster text has no diagram; I did not semantically trace all 14 diagrams against every narrative section. |
| Dated history and references retained | **Pass for the reviewed changes; broader extraction partial** | The former §4.6 Addendum J/K paragraphs and full ASM-3 historical row now have dated pointers and preserved source history in `docs/architecture-changelog.md`. The evidence table records source links. Other dated history remains embedded, including the §8.2 Addendum J proposal described above, so a claim that all historical notes have been extracted would be too broad. |
| Existing identifiers and approvals unchanged | **Pass for the reviewed delta** | The dispatch-4 evidence identifies the affected decision/status facts and sources; current D-112/D-115 identifiers and Brian attribution remain. The moved Addendum J/K history appears in the changelog. I found no changed decision or approval in the targeted edits. This is not a repository-wide approval audit. |
| In-repository links/references updated | **Pass for the bounded inbound-reference audit** | Independently ran `node .pm/CR-60-work/audit-architecture-links.mjs`: 340 Markdown files, 440 inbound local references to the two architecture documents, 0 unresolved targets. The saved prior log is also present. Scope excludes non-Markdown references, external URLs, unrelated links, and semantic correctness. |
| Mermaid diagrams validate | **Pass: syntax only** | Ran `node /private/tmp/chess-mermaid.CYzJBY/scripts/validate-mermaid.mjs docs/architecture.md docs/architecture-changelog.md`; result `14/14 mermaid blocks parsed OK`. |
| No decision/traceability loss | **Partial** | The targeted D-112 and ASM-3 history is retained with current status and source references. The review did not enumerate every decision/approval or trace every diagram and requirement. The §8.2 proposal/current-state overlap also leaves chronology embedded in the current description. |

## Findings

### FND-B21-01 — Major — Current/history boundary remains incomplete

**Status:** Not resolved by dispatch 4.  
**Lens:** Evolution / simplicity. **Targets:** `docs/architecture.md` opening status, §8.2 D-112/D-115 material, and `docs/architecture-changelog.md`.  
**Evidence:** §8.2 retains the full 2026-11-09 Addendum J proposal, including the statements that the hash pin is not applied and “Step 2 stays as written.” The same section contains the later Addendum K/D-112/D-115 decision that the official universal asset path is chosen and the tag commit is the fallback pin. These dated statuses are understandable as chronology, but this is precisely historical proposal material still embedded in the current description and duplicated in the change log. The architecture introduction also says dated amendment notes may remain and later notes can supersede preceding text.  
**Required action:** Move the superseded proposal narrative from §8.2 to the change log, leaving a concise current rule and a dated pointer. Preserve the open SHA comparison, licence, offline-start and hardware verification conditions as current status where they are needed. Do not alter D-112/D-115 or their approvals.

### FND-B21-02 — Minor — Reference audit reproducibility

**Status:** Resolved for the bounded acceptance claim.  
The reproducible script `.pm/CR-60-work/audit-architecture-links.mjs`, saved log, and independent rerun now support the stated 440 inbound-reference audit. The acceptance claim must remain limited to that scope.

## Review limits and verdict

This is an independent desk review of the documentation delta and the prior findings, not a full architecture ATAM, implementation review, or exhaustive semantic diagram/approval audit. No product tests were run. `git diff --check` passed for the reviewed architecture documents and dispatch-4 evidence files. The link and Mermaid checks were run directly as described above.

**Verdict: Rework.** Dispatch 4 resolves the major §4.6/ASM-3 status confusion and makes FND-B21-02 reproducible, but FND-B21-01 remains Major because §8.2 still embeds the superseded proposal beside the current decision. Do not accept/close the architecture cleanup until that passage is reconciled and independently rechecked. This report does not claim human sign-off.
