# Independent architecture review — B21 dispatch 11

**Date:** 2026-12-06  
**Mode:** Review / Review Board stance  
**Scope:** Exact dispatch-10 architecture and change log, consolidation evidence, marker inventory, Stockfish fetch evidence/script, and prior FND-B21/GLO-R1 dispositions. Independent documentation desk review; no architecture decisions or implementation approval.  
**Project gate:** G0 text-only. Risk score: blast 1, reversibility 0, novelty 0, regulatory/safety 0, cost 0, data sensitivity 0, coupling 0 = 1 (R0).  
**Skills:** `architecture-governance`, `architecture-evaluation`.

## Summary and verdict

The dispatch-10 §8.1 correction resolves FND-B21-04: it explicitly says the network-isolated Stockfish start test remains to be run and says the non-isolated 2026-11-09 run does not verify that behavior. Current §8.2 and ASM-3 continue to list the check as open. The prior boundary, link-audit, and glossary first-use findings also remain resolved for their stated scopes. I found no new Major or Minor finding against the architecture task's acceptance criteria.

**Verdict: Approve for the documented CR-60 architecture scope, with the limits below.** Approval here is an independent engineering review only; the task remains subject to the PM's process and human gate. FND-B21-01/-02/-03/-04 and GLO-R1 are resolved as stated.

## Acceptance criteria

| Criterion | Result | Evidence and limits |
|---|---|---|
| One internally consistent current architecture description and definition | **Pass for reviewed current-status content** | §8.1 marks the network-isolated test as not run; §8.2/ASM-3 list the same open condition. The SHA/pin status is closed in §4.6/§8.2/ASM-3 with source evidence; the source-archive pin, documentary-only tag commit, license/net-license, Intel hardware, and OQ-32 conditions are distinct. D-112's decision-time statement remains preserved as history. |
| Current diagrams agree with narrative | **Pass for changes made; syntax validated** | Compared Mermaid blocks against `ac10bb6`: 14 blocks remain; only block 1 changed, to expand TUI and WAL in labels. These labels agree with the nearby narrative and glossary. No topology or behavior changed. FIDE's first prose use is expanded. All 14 blocks parse. |
| Historical change-log material moved with dates and references retained | **Pass for reviewed changes** | The §8.2 Addendum J proposal is no longer inline. Its archived passage matches the original `ac10bb6` line after indentation normalization. The proposal/not-approved status and then-pending pin statement remain historical. §4.6/ASM-3 current text links to the history; the original D-112/D-115 decision rows remain intact. |
| Existing identifiers and approvals remain intact | **Pass for D-112/D-115 and the reviewed changes** | D-112 and D-115 decision rows are byte-identical to `ac10bb6`. Engineering evidence records the later asset SHA confirmation separately; no decision or approval wording was rewritten. This is not a full repository-wide decision audit. |
| All in-repository links/references updated | **Pass for the bounded architecture-reference audit** | Independently ran the repository audit: 346 Markdown files, 441 inbound local references to the two architecture documents, zero unresolved targets. Scope excludes non-Markdown references, external URLs, unrelated repository links, and semantic correctness. |
| Mermaid diagrams validate | **Pass: syntax** | Ran `node /private/tmp/chess-mermaid.CYzJBY/scripts/validate-mermaid.mjs docs/architecture.md docs/architecture-changelog.md`; result `14/14 mermaid blocks parsed OK`. |
| Independent review finds no decision or traceability loss | **Pass for reviewed material** | The exact Addendum J proposal source and its approval state are retained; D-112/D-115 are unchanged; later SHA closure points to the engineering evidence; the remaining open checks remain separate. No exhaustive approval audit was performed. |

## Prior finding dispositions

| Finding | Result | Evidence |
|---|---|---|
| FND-B21-01 — Major, current/history boundary | **Resolved** | Superseded §4.6/§8.2 proposal text is in the change log; live sections contain concise current status and dated links. |
| FND-B21-02 — Minor, reference audit reproducibility | **Resolved within documented scope** | Reproducible script and independent rerun show 441 references and zero unresolved targets. |
| FND-B21-03 — Major, incorrect SHA/pin status | **Resolved** | Engineering evidence §8 records Brian's release-page SHA confirmation and applied pin; `fetch.sh` contains and checks `PIN_ASSET_SHA256`. Live current text agrees. Historical pending text remains labeled and preserved. |
| FND-B21-04 — Major, offline start claim | **Resolved** | §8.1 now states the network-isolated test remains to be run and explicitly rejects the non-isolated probe as verification. This agrees with engineering evidence §8. |
| GLO-R1 — Minor, first-use expansions | **Resolved** | First uses expand TUI (“terminal user interface”), WAL (“write-ahead log”), and FIDE (“Fédération Internationale des Échecs”), matching the glossary. |

## Source and inventory checks

- Engineering evidence §8 records `PIN_ASSET_SHA256` as confirmed by Brian against the release page and enforced by `fetch.sh`. The script has the value at line 56 and chooses it for the release asset. `PIN_SOURCE_SHA256` is empty and the unused source path refuses; `PIN_COMMIT` is explicitly documentation only and not enforced.
- The remaining checks are GPL/net-license review, network-isolated offline start, Intel hardware verification, and OQ-32 out-of-range `UCI_Elo`. The report does not treat the embedded NNUE evidence as a successful offline start.
- The marker ledger has 308 rows. I checked every listed line against the current `docs/architecture.md` excerpt after trimming indentation: 308 matched, zero mismatches. Its stated category counts match the dispatch-10 consolidation evidence. This verifies row mapping/counts, not semantic correctness of every classification.
- `git diff --check` passed. The final Markdown artifact itself uses intentional trailing double spaces for rendered line breaks.

## Limits and non-blocking observation

This was a source-backed desk review, not a full architecture ATAM or exhaustive approval audit. No product tests or network fetch were run. Diagram review compared all 14 Mermaid blocks to `ac10bb6`, checked the single edited diagram's labels against the narrative, and parsed all blocks; it did not re-evaluate every architectural relationship.

The fetch script still emits a generic `next: copy archive_sha256 into PIN_...` message at line 311 even when the asset pin is already set. This does not alter the script's current asset-pin enforcement or the architecture verdict, but the operator guidance is stale.
