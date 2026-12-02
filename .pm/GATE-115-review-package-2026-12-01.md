# GATE-115 review package — reconciled SE/SA proposals

**Date:** 2026-12-01 (America/Chicago)  
**Baseline:** B11  
**Gate:** `chess-ama` (G2 design gate)  
**Related corrective gate:** `chess-26s`  
**Critical finding:** `chess-a0r.3.96`  
**Status:** Presented for Brian's review; gate remains open; no implementation authorized.

## Decision requested

Review the aligned SE/SA proposals and decide whether to pass GATE-115 with conditions, return the design for further work, or defer/reject CR-46. Separately confirm the SA's proposed G3 requirement before any implementation. Resolving G2 would not close the critical process finding or corrective evidence gate.

## Current package

- SE contract proposal v0.2: `.pm/GATE-115-DAT7-recovery-contract-proposal-B11.md`
- SA compatibility architecture v0.2: `.pm/GATE-115-compatibility-architecture-B11.md`
- Approved change request and B11 baseline context: `.pm/CR-46-chess-domain-cc-draw-legacy-compatibility.md`, `.pm/baseline-b11.jsonl`
- Original GATE-115 technical evidence: `docs/engineering/gates/GATE-115-chess-domain-c-c-draw.md`
- Recorded choice 2: Beads decision `chess-a0r.21.9`

The SE and SA tasks `.21.3` and `.21.4` are closed with PM acceptance evidence. SE v0.2 proposes tolerant replay and, for a later semantically invalid record, preservation of the entire original journal followed by a Store-owned active-prefix rebase. SA v0.2 reconciles the append-only EOF/all-valid cases with that semantic-invalid-suffix requirement. To make recovery survive process restarts, the SA proposal adds a durable recovery-intent manifest that must be recognized before generic Store reconciliation; `.rebase` alone is insufficient under the current startup behavior. This manifest and state transition are proposals, not existing verified Store capability.

## PM verdict

**NOT READY TO PASS OR IMPLEMENT on current evidence.** The artifacts are ready for human review, but the pre-gate compliance check identifies an open critical process finding `.3.96`; the corrective evidence gate `chess-26s` is still open. The architecture also contains open Major design/evidence risks around Store manifest feasibility and crash recovery, while its “Review Board” section is in the same authored artifact and is not independent review evidence. G2 is required. SA classifies G3 as required for the proposed durable manifest and persistent-state transition; that tier needs Brian's disposition before implementation.

The earlier implementation remains unaccepted. No retroactive approval is claimed. A G2 pass would not close `.3.96` or `chess-26s`.

## Process compliance — full pre-gate check

| Check | Result | Evidence / disposition |
|---|---|---|
| C1 Gate integrity | Pass for current sequence | `chess-ama` remains open and blocks `.21.5` and `.3.12.28`; no later-phase work is in progress. Other open gates remain `chess-26s`, `chess-4wb`, and `chess-n3k`. |
| C2 Resolved-gate evidence | No new gate resolved | Choice 2 is recorded at `.21.9`; it does not resolve `chess-ama`. |
| C3 B11 baseline integrity | Pass; expected execution/draft records only | `bd diff baseline-b11 HEAD` shows `.21.3/.21.4` closure, `.21.9` decision, and the CR-45/47/48 draft updates. The three CR roots and their 15 deferred child proposals now target B11 and propose B12; they remain unapproved and deferred. No controlled requirement, architecture, implementation scope, or baseline pointer changed. |
| C4 Readiness honored | Pass for this work | No NOT-READY verdict was bypassed in the SE/SA reconciliation. |
| C5 Acceptance evidence | Historical record exceptions | Six closed actionable records lack a `close_reason`; PM comments on each preserve a cross-reference to the evidence or superseding gate/review. Original events are not rewritten. This remains a tracker-record quality gap, not missing GATE-115 proposal evidence. |
| C6 Independence | Pass for SE/SA authorship; independent review not claimed | `.21.3` and `.21.4` are separate agent tasks/artifacts. The SA's embedded Review Board section is not counted as an independent review. Human G2 review remains required. |
| C7 Traceability | Met as proposals; controlled updates remain pending | SE and SA trace DAT-7, RULE-5, NFR-2 and Domain/App/Store SDD gaps and define provisional verification criteria. No controlled SDD/RVTM change or execution result is claimed. |
| C8 Findings | **Open critical and major findings** | Critical `.3.96` remains open; Major `.3.12.27` remains open. Neither is closed or accepted as risk by this package. |
| C9 Human decision record | Pass | Choice 2 is closed decision `.21.9` with Brian's exact response and bounded interpretation. |
| C10 Autonomy | Pass for bounded analysis | Phase 3 is run-to-gate; work stopped at the next human gate. No implementation dispatch occurred. |
| C11 Human-only actions | Pass | No agent/PM gate pass, risk acceptance, or waiver recorded. |
| C12 Plan hygiene | Minor legacy exceptions | No dependency cycles or orphans. `bd lint` reports 6 issues / 7 template warnings, including legacy epic/decision sections and finding `.3.12.23`. |
| C13 Claim hygiene | One external/human claim unresolved | `.3.77` is assigned to Brian with a lease expired since 00:15Z; prior PM notes state another model may be using this shared worktree. PM has not reclaimed or reassigned it. SA `.21.4` is complete and closed. |
| C14 Artifact currency | Pass | Both proposal artifacts state B11 and their current v0.2 revisions; B11 remains the active local baseline. |
| C15 Sequence | Pass | SE revision was PM-accepted and closed before SA revision began; SA v0.2 was then PM-accepted and closed. |
| C16 Duplicated effort | No active overlap found | `bd find-duplicates` reports generic review-template pairs; no two active tasks edit the same GATE-115 artifact. |

## Churn check — 2026-12-01

- `chess-a0r.3.77`: expired human-held lease (heartbeat 00:10Z; lease expired 00:15Z), in progress beyond 2x its 45-minute estimate. Cause uncertain because another model may be active in the shared worktree; PM has not reclaimed or reassigned. This is a repeat signal already logged on the issue, not evidence of abandonment.
- `chess-a0r.21.4`: lease briefly expired while SA work was ongoing; the agent successfully heartbeated, delivered v0.2, stopped, and PM closed the issue. Resolved, no intervention required.
- `.21.3/.21.4` each have one reopen; below the default two-reopen threshold. No repeated artifact or parallel-edit conflict found.

**Required checks run:** `bd gate list`, `bd diff baseline-b11 HEAD`, `bd stale -d 3`, `bd dep cycles`, `bd orphans`, `bd lint`, `bd find-duplicates`, Beads histories and current issue/lease states, and artifact cross-check. Stale open issue scan found none; the expired in-progress `.3.77` claim is distinct from stale-open detection. No tests were run because this was proposal review only.

## Exit-criteria table

| Criterion | Status | Evidence |
|---|---|---|
| New c-c offers remain prohibited while historical offer facts are handled deterministically | Proposed; needs approved controlled contract | SE v0.2 §Proposed contract; SA v0.2 §§3.1–3.2 |
| EOF and all-valid suffix recovery preserves the source prefix and resolves pending offer before a writable session | Proposed; runtime evidence absent | SE scenarios A–D; SA §§3.2, 4, 6 |
| Later semantic-invalid suffix resumes from the valid prefix and retains the full original bytes | Proposed; new Store mechanism required | SE scenario E/V-DAT7-02; SA §§3.3, 4.1, 5 |
| Restart recognizes the pending recovery operation before generic reconciliation | **Open design delta**; proposed manifest/startup interception | SA §§3.3, 5.1; current Store behavior is explicitly insufficient evidence |
| Move count includes taken-back Move facts and selected Store-synthesized moves once | Proposed; App mapping unverified | SE §Proposed contract; SA §4.3 |
| User gets success count or actionable typed failure/retry; no unsupported export promise | Proposed; frontend behavior unverified | SE scenario matrix; SA §4.4 |
| Rollback and downgrade remain safe | Open; no runtime/build matrix evidence | SA §5.2–5.3, UNV-4 |
| G2 and G3 tier classification | G2 required; SA recommends G3 required for the manifest/state transition | SA §8; human disposition required |
| Corrective process finding `.3.96` | Open; no retroactive approval | `.3.96` and `chess-26s` |

## Options

| Choice | Consequence | Cost / risk |
|---|---|---|
| **A. Pass G2 with explicit conditions** | Accept the A2 design direction, keep `.3.96` and `chess-26s` open, and require a separate G3 approval before implementation of the manifest/state transition. The PM would first record the G3 gate/plan dependency so `.21.5` cannot start early. | Allows work to continue toward implementation, but the present PM compliance verdict is NOT READY; choosing A is an explicit human override/acceptance to proceed with the critical process finding still open. Store feasibility and independent review remain prerequisites. |
| **B. Return for one bounded design/review cycle (PM recommendation)** | Keep GATE-115 open; obtain an independent architecture review and a concrete Store feasibility/crash protocol, then return with G2/G3 sequencing and a corrective path that keeps `.3.96` visible. | Delays implementation; addresses the open Major architecture evidence and avoids passing while compliance says NOT READY. Does not erase the historical violation. |
| **C. Defer/reject CR-46** | Do not authorize this recovery design; keep the unaccepted implementation blocked and process a rollback/defer path under change control. | Avoids new Store persistence behavior but leaves the c-c defect and corrective issue unresolved. |

**PM recommendation:** B, medium confidence. The contract is now aligned, but the proposed manifest intercepts startup reconciliation and changes durable recovery state. The Store mechanism has not been independently reviewed or demonstrated, G3 is required by the SA proposal, and `.3.96` remains critical/open. Passing G2 without a tracked G3 blocker would risk exposing `.21.5` prematurely.

## What each answer means

- **A:** Brian explicitly accepts proceeding despite the PM NOT-READY verdict and the open `.3.96` finding. PM records the exception and adds an approved G3 gate/dependency before `.21.5` can be claimed; GATE-115 alone still does not close `.3.96`.
- **B:** Keep `chess-ama` open and authorize one independent SA review/Store feasibility refinement, then re-present. No code starts.
- **C:** Keep `chess-ama` open; prepare the approved rollback/defer change path. No code starts.

No Git commit, push, or remote Beads sync is requested or authorized. No code, tests, controlled requirement/SDD edits, or gate resolution occurred in this review cycle.

## PM update — current B12 monitor and compliance check (2026-12-01)

The current full Phase 3 audit is `.pm/B12-process-compliance-phase3-2026-12-01.md`. The critical finding `.3.96` remains open; independent CR-47 review also returned Major `.19w.7` for the unbounded actor grant-acknowledgment wait. CR-47 implementation `.19w.3` is open and undispatched. This strengthens the NOT READY recommendation. The GATE-115 gate `chess-ama` remains open and reviewable; no gate decision is inferred from prior CR-46 approval or GATE-115 choice 2.

Before taking Option B work, PM will prepare the required change request because a new independent SA feasibility/review task adds work beyond approved B11. Option A would require Brian to explicitly choose the gate outcome despite the audit's NOT READY recommendation and open process/finding state. Option C requires a controlled defer/rollback path. `chess-26s` remains the later corrective-acceptance gate.
