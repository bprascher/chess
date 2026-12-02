# CR-43 — Reconcile D-119 empty-database recovery and implement Store fresh start

**Status:** APPROVED by Brian Prascher on 2026-12-01; B9 recorded locally in Beads  
**Date:** 2026-11-30  
**Changes:** B8 → proposed B9  
**Decision basis:** Brian chose Option B on `chess-a0r.3.80`, confirming D-127's empty-database exception.

**Beads:** CR `chess-a0r.3.81`; approval gate `chess-s9x`; deferred tasks `chess-a0r.3.81.1` through `.4`.

**Gate state:** approval gate `chess-s9x` resolved; delta tasks opened under B9.

## Approval and process disposition — 2026-12-01

Brian's verbatim response: “For the C5, CR-43, and D4 decisions, I accept your recommendations.”

- **C5 (`chess-a0r.3.76`):** Option A accepted the four durable tracker comments as corrective cross-references. Original helper closure events and empty close-reason fields remain untouched. The finding is closed with Brian's disposition recorded.
- **CR-43 (`chess-s9x`):** Option A approved this delta and authorized a local B9 Beads baseline. The issue/gate/task updates, branch, and export are recorded locally; no Git commit, Git push, or remote Beads sync occurred.
- **D4R-03 (`chess-t38`):** Brian accepted the recommendation to hold acceptance until C5 was dispositioned. C5 `.3.76` and the later recurrences `.3.93` / `.3.94` were dispositioned on Brian’s acceptance of the PM recommendations. The C5 corrective-record questions are closed; D4R-03 now needs its separate deliverable acceptance decision.

**Post-approval audit note:** C5 `.3.76` remains closed as Brian accepted for its four named helper issues. A compliance audit found additional closed issues `.3.85` and `.3.88` with no close reasons. Brian accepted the evidence-preserving corrective references and `.3.93` / `.3.94` are closed; original closure history remains unchanged. D4R-03 proceeds to its separate deliverable acceptance gate. This does not change CR-43 approval or B9 and does not block the Store implementation.

## Request

Approve the documentation and implementation delta required to make the accepted D-119/D-127 recovery behavior executable. B8 closed Store Part C task `chess-a0r.3.8` without `Store::create_fresh`; App A (`chess-a0r.3.12`) requires the missing-store recovery path under DAT-5. This CR reconciles the approved decision records, implements the Store-owned operation and its tests, and adds an independent review. The approved D-119 API and set-aside behavior remain in force.

## Decision already made

Brian's 2026-11-30 choice B confirms that `Store::create_fresh` may complete first launch when an empty `chess.db` exists; a schema-bearing or unreadable database is refused. This supersedes only the earlier F-A07 wording that refused every existing `chess.db`. The rest of F-A07 Option A remains: Store owns the data-directory operation, traces/backups/related leftovers are moved into a unique `missing-<date>/`, and nothing is deleted. D-126 and DAT-5 remain active. See [the D-119 decision record](D119-EMPTY-DB-CONFLICT.md), `docs/architecture.md` D-126/D-127/D-136/D-137, and `docs/design/SDD-chess-store.md` §3.9.1 notes 14 and 23.

## Proposed delta

| Order | Work | Owner | Estimate | Dependency | Acceptance |
|---|---|---|---:|---|---|
| 1 (`.3.81.1`) | Reconcile architecture and Store/App SDD records for the confirmed D-127 rule; preserve historical notes and mark the current ruling accurately | System Architect | 60 min | CR approval gate `chess-s9x` | Architecture, Store SDD, App SDD, and allocation text agree; no prior decision history is rewritten |
| 2 (`.3.81.2`) | Update the requirements Decision Log to record Brian's 2026-11-30 D-119/D-127 ruling and links | Systems Engineer | 30 min | CR approval gate `chess-s9x` | Decision Log identifies the exact superseded detail and preserves D-126/DAT-5 |
| 3 (`.3.81.3`) | Implement `Store::create_fresh` and CT-ST-016 behavior | Software Engineer | 240 min | Task 1 | Empty DB completes first launch; schema-bearing/unreadable DB is refused; exact traces/backups set-aside rules, suffix allocation, durability, and interruption recovery are tested |
| 4 (`.3.81.4`) | Independently review the Store fresh-start implementation and evidence | Software Engineer, Reviewer stance; separate invocation | 90 min | Task 3 | Findings and verdict recorded; no self-review |

Proposed additional dependency: App A `chess-a0r.3.12` may finish independent work, but its A002 recovery acceptance cannot close until task 3 is complete and its Store API is integrated. This dependency will be added only after CR approval and included in B9.

## Impact

- **Scope:** Adds one Store implementation/recovery deliverable omitted from the closed Part C acceptance, plus the decision-record reconciliation and independent review.
- **Estimate:** 420 agent minutes total. The critical chain is 60 min architecture reconciliation → 240 min implementation → 90 min review = 390 min. The Decision Log task can run in parallel. These are PM estimates, not commitments; estimate confidence is medium-low because the current source lacks `create_fresh` and the empty-database/import edge is not verified.
- **Contingency:** 20% (84 minutes) for recovery/failure-injection rework; excluded from the task estimates.
- **Baseline:** B9 is recorded locally: 304 issues stamped `baseline=B9`, program metadata `baseline_current=B9`, Beads branch `baseline-b9`, and snapshot `.pm/baseline-b9.jsonl`. `bd diff baseline-b9 HEAD` is clean. No Git commit, Git push, or remote Beads sync occurred.
- **Gate:** Human CR approval before opening the deferred delta tasks. No new G2 design choice is requested; Brian has made the D-119/D-127 decision. If implementation reveals a different public contract is needed, stop and raise a new decision/CR.
- **Risks:** If the set-aside sequence mishandles an interrupted rename, recovery evidence could fail and the App A path remains incomplete. If the established import path cannot use an empty database safely, report that as a finding; do not weaken DAT-5 or silently change the contract.

## Pre-gate process compliance

**Result: C5 corrective disposition accepted; one Minor hygiene finding remains; Phase 3 exit remains NOT READY because App A and other Phase 3 work are incomplete.** This snapshot preceded approval. C5 was closed by Brian's Option A; the original helper close events and empty fields remain unchanged. The CR-43 approval gate is resolved; App A Major findings have human-approved Fix dispositions and remain in implementation.

| Check | Result | Evidence / action |
|---|---|---|
| C1 gate integrity | Historical exception accepted; corrective action active | `chess-a0r.3.75` records Brian's C1 acceptance and requires gate-resolution verification before future claims. The affected D4 start event is preserved. Current claims followed a gate check. |
| C2 gate evidence | Pass for current relevant gates; historic sample only | GATE-112 `chess-7cq`, GATE-113 `chess-e80`, and Part A decision gate `chess-ufy` have linked packages and recorded user decisions. Other historical gates were not exhaustively audited in this cycle. |
| C3 baseline integrity | Pass with controlled draft | `bd diff baseline-b8 HEAD` includes the deferred CR-43 delta and the documented scope-preserving split of `chess-a0r.3.60`; no CR-43 task has been opened or dispatched. |
| C4 readiness | Pass for current dispatch | Part A began after its closed prerequisites; current readiness conditions are tracked in Beads. |
| C5 acceptance evidence | **Disposition accepted** | Brian accepted the four tracker comments as corrective records on `chess-a0r.3.76`; original close events and empty fields remain preserved. |
| C6 independence | Pass for sampled work | D4 and Store C have separate engineering/review records. CR-43 includes a separate Reviewer invocation after implementation. |
| C7 traceability | Not fully verified | Full Phase 3 requirements-to-design-to-test traceability audit remains outstanding. |
| C8 finding closure | Pass for closed Phase 3 findings sampled | `chess-a0r.3.72` and `.3.73` cite independent re-review PASS evidence; C1 cites human disposition and correction. |
| C9 decisions | Pass for CR-43/C5 | `.3.76` records Brian's C5 disposition; `chess-s9x` records CR-43 Option A and is resolved. `.3.36` and `.3.80` retain prior decisions. |
| C10 autonomy | Pass | `.3.12` and `.3.60.1` are run-to-gate work; the reviewer task is not dispatched before implementation. |
| C11 human-only actions | Pass | No PM/agent gate pass, risk acceptance, or finding waiver is claimed. |
| C12 plan hygiene | **Open Minor** | `bd lint` reports five legacy issues/six warnings, including missing epic success-criteria sections. `chess-a0r.3.77` tracks the wider hygiene audit; CR-43 tasks have owners, estimates and acceptance. |
| C13 claim hygiene | Pass after monitor action | Two active software tasks have distinct assignees and current heartbeats. `.3.12` had one >15-minute heartbeat-silence signal; the agent replied with an active test command and refreshed heartbeat, so the churn flag was cleared. |
| C14 artifact currency | Not verified | The previously referenced external plan artifact was unavailable for comparison; Beads baseline diff was checked. |
| C15 execution sequence | Pass for current dispatch | Current task claims followed resolved blockers; D4's historical exception remains recorded under C1. |
| C16 duplicate effort | No confirmed duplicate | `bd find-duplicates` reports 15 generic review-title pairs across components; no duplicate deliverables were confirmed. |

Additional checks: `bd dep cycles`, `bd orphans`, and `bd stale -d 3` are clean. The two running tasks are `chess-a0r.3.12` and `.3.60.1`. Before making App A edits, the engineer reported the current shared-tree Store suite failed `d4_fixes::d4r_03_startup_does_not_delete_a_journal_because_of_a_symlink` at `tests/d4_fixes.rs:83` and four recovery tests with `NotFound`/done-path assertion failures; 18 sibling D4 tests passed, other completed test binaries were passing, and the full command remained active at the latest heartbeat. App baseline passed 2/2. This is agent-reported and has not been independently rerun or root-caused by the PM.

## Options

**A — Approve CR-43 and authorize local B9 Beads baseline recording.** After approval, record B9 locally, open/dispatch the tasks in dependency order, and keep App A's independent work moving. This is the recommended path because it implements the confirmed recovery contract and closes the design-to-code gap.

**B — Approve the scope but defer B9 recording.** The delta remains deferred and no CR-43 task is dispatched until local baseline recording is authorized.

**C — Defer or reject CR-43.** The approved D-119/D-127 decision stays recorded, but `Store::create_fresh` remains unimplemented; FIND-APP-A-002 and the missing-store recovery path remain open, so App A cannot close.

## Separate process disposition: C5 (`chess-a0r.3.76`)

The four affected closed helper tasks (`chess-a0r.4.14`, `.2.10`, `.1.10`, `.1.3`) now have durable comments pointing to their successor gate/decision evidence. Their original close reasons and timestamps cannot be repaired without rewriting historical closure records.

- **A — Accept the appended cross-references as the corrective record** (recommended). Preserve original closure events, close C5, and retain the comments as the durable links.
- **B — Require another correction.** Keep C5 open and state the additional record/action required.
- **C — Leave C5 open.** No correction is accepted now; the CR-43 gate remains not-ready under the pre-gate compliance rule.

Disposition: **A accepted by Brian on 2026-12-01**. The comments remain durable cross-references without invented approvals or rewritten closure history. The finding is closed.

## Recommendation

Recommend **A**. It preserves the decisions Brian has made, keeps the Store in control of its files, and gives the existing DAT-5 recovery behavior an implementation and independent evidence. No implementation or SDD change from this CR has been applied.

## Approval record

CR-43 Option A is approved and the authorized B9 baseline is recorded. The CR-43 child tasks are open and ready by dependency; implementation remains in progress and still requires independent review. No gate or deliverable acceptance is inferred from the CR approval.
