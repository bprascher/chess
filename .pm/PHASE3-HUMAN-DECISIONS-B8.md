# Phase 3 human decisions and process disposition

**Baseline:** B8  
**Date:** 2026-11-30  
**Purpose:** Decision package for the blockers now holding chess-app Part A. Beads human gate `chess-ufy` blocks `chess-a0r.3.12`. The PM has not approved any decision or gate.

## Responses recorded — 2026-11-30

This section records the response to the package; the decision request and compliance snapshot below are retained as issued.

- **Item 1:** Brian Prascher: “I accept all option A recommendations.” Recorded on `chess-a0r.3.36` and closed. F-A04..F-A08 Option A were confirmed, with D-119 empty-database behavior subsequently clarified by Option B on `chess-a0r.3.80`.
- **Item 2:** Brian Prascher: “A.” FIND-APP-A-001 disposition is Fix to the approved B8 SDD API; implementation remains open on `chess-a0r.3.12`.
- **Item 3:** Brian Prascher: “A.” FIND-APP-A-002 disposition is Fix under the current requirement and App SDD; Store API implementation and A002 verification remain open under CR-43.
- **Item 4:** Brian Prascher: “I accept your recommended disposition.” C1 is accepted as a process exception with the original event history retained and a gate-resolution check required before future dispatch. `chess-a0r.3.75` is closed and Phase 3 dispatch is active.
- **Follow-up:** On the D-119 empty-database conflict package, Brian chose Option B. D-127's empty-database exception is confirmed; it supersedes only the literal refusal of every existing `chess.db`. CR-43 and gate `chess-s9x` are open; implementation tasks remain deferred pending CR approval and local B9 baseline recording.
- **Still open:** C5 process finding `chess-a0r.3.76` awaits Brian's disposition of the appended corrective cross-references. GATE-114 remains pending/not ready until App A implementation, review, and evidence are complete.

**Phase dispatch state:** stopped on `chess-a0r.3` pending Brian's disposition of critical process finding `chess-a0r.3.75`.

## Decisions needed

Please reply by item (for example, `1: confirm D-116..D-120; 2: A; 3: A; 4: A`). You may choose different options for individual store decisions.

### 1. Reconcile the five store Part A rulings — `chess-a0r.3.36`

The tracker says F-A04 through F-A08 are **not yet ruled**. The source records conflict: `docs/engineering/store-completion-allocation.md` §9 says none is decided; the Store SDD §7 note 9 also says they are not ruled, while its later Addendum L says D-116..D-120 were Brian's 2026-11-11 Option A decisions but also says “not reviewed, not approved” and has no verbatim source. The App SDD repeats parts of those choices with the same unapproved Addendum L status. The decision bead was reopened on 2026-11-29 because the prior close had no human-decision reference.

**Recommended:** confirm whether the five Option A choices below are your actual rulings. If yes, I will record the confirmation on `chess-a0r.3.36` and reconcile the SDD/Decision Log through the applicable change-control path. If no, state the choices you want, or say that all five remain open.

| Item | Option A recommendation | Alternatives / consequence |
|---|---|---|
| F-A04, G3 stored rating shape | Keep `k=0`, `game_id=NULL` for initial/reset points; treat them as points, not games. | Nullable `k` requires DDL and invariant changes; a next-game K value misstates history. |
| F-A05, G2 error catalogue | Keep the store guard and return `HasUnfinishedGames{ids}` for the atomic archive recheck. | App-only precheck can race; `InvariantViolated` misclassifies a normal refusal. |
| F-A06, G3 DTO/stored values | App passes `preferences_json`; timed-game checkpoint starts at base time; store derives `self_play` and `custom_start`. | Alternatives weaken all-or-nothing player creation or introduce nullable/duplicated state. |
| F-A07, G2 recovery API/data directory | Add `Store::create_fresh(options)`; refuse if `chess.db` exists; move traces, backups and related leftovers into a unique `missing-<date>/`. | Putting reset behavior behind `Store::open` hides an action; app-owned file moves violate store ownership. Confirm whether `backups/` moves too. |
| F-A08, stored `store_uuid` source | Keep 16 `RandomState` bytes and test distinct stores; treat the value as an identifier, not a secret. | Add `getrandom` to the store edge or inject bytes through app options. |

### 2. Disposition FIND-APP-A-001 — `chess-a0r.3.12.1`

The approved app/store SDDs specify `JournalWriter::append(JournalRecord) -> Seq`; the implementation accepts `(wall_ms, Payload) -> Result<u64, JournalError>`. Sequence allocation and durable-before-ack behavior appear aligned by source inspection, but the provider API diverges. The report also found that `Seq` has no Rust declaration in the repository and the SDD does not state whether input `rec.seq` is authoritative. Evidence: [.pm/FIND-APP-A-001-append-contract-assessment.md](FIND-APP-A-001-append-contract-assessment.md).

**Recommended disposition: Fix to the approved B8 contract.** Have the Software Engineer expose the record-taking API, preserve provider-owned sequence allocation and durability semantics, and specify/test `Seq`'s Rust representation and the input-sequence rule. If you prefer the field-based API, that requires a controlled baseline change before implementation resumes.

- **A — Fix to B8 SDD (recommended):** conform the provider API; no persisted format change.
- **B — Change the approved contract:** authorize a change request for `(wall_ms, Payload)` and its exact return type; update dependent SDDs and review before implementation.
- **C — Defer:** keep Part A blocked.

### 3. Disposition FIND-APP-A-002 — `chess-a0r.3.12.2`

The recovery report finds an implementation seam, not a confirmed requirements conflict. DAT-5 requires missing-store import; the approved app SDD offers recovery commands when `Store::open` returns Missing/Corrupt without a `Store` handle. `RestoreService` can operate from `DataDir`, but missing-store import sequencing and `Store::create_fresh` are not implemented/verified. Evidence: [.pm/FIND-APP-A-002-recovery-contract-assessment.md](FIND-APP-A-002-recovery-contract-assessment.md).

**Recommended disposition: Fix under the current requirement and app SDD.** Implement recovery context independently of an opened `Store`; define and verify missing-store import setup, failed-apply behavior, and restore preservation. Coordinate `CreateFreshStore` with the F-A07 ruling. Raise a change request only if the existing requirement cannot be met safely.

- **A — Fix under the current baseline (recommended):** preserve DAT-5 and the approved recovery commands; add lifecycle design and end-to-end evidence.
- **B — Change the Store/app recovery contract:** require a change request and impact review before changing the interface.
- **C — Defer:** keep Part A blocked. Removing missing-store import would conflict with DAT-5.

### 4. Process deviation — `chess-a0r.3.75`

The Beads history records `chess-a0r.3.40` as claimed at **2026-11-29 21:23:21Z**; human gate `chess-7cq` (GATE-112) was created at **22:05:45Z** and closed at **22:05:50Z** with your approval. This is a **critical C1 sequencing deviation** in the tracker: D4 was recorded in progress before its approval gate was resolved. The task's final close reason cites the later approval, passing independent reviews, and verification evidence. That later approval does not erase the sequence record.

**Recommended disposition:** accept the recorded sequencing deviation as a process exception, retain the original history, and require future dispatch to confirm every blocking human gate is resolved before claim. GATE-112 remains approved as you directed. D4 subsequently passed fresh independent software and architect reviews and you approved its gate, so the recommendation is to keep that technical acceptance and avoid re-execution. You may instead require additional review or re-execution. The process finding stays open until you decide; the PM does not waive it.

## Process/compliance snapshot

**Result: VIOLATIONS (1 critical, 1 major, 1 minor), with several checks not fully verified.** This is **not** a Phase 3 exit recommendation or a clean phase-gate audit.

- Phase 3: `bd epic status` reports **49/76 (64%)**; that includes the operational state event `chess-a0r.3.78`, so excluding that event the work-item count is **48/75 (64%)**. `chess-a0r.3.12` remains blocked and incomplete. GATE-114 is pending, not ready for review.
- C1: critical deviation recorded above. No dependency cycles or orphans found.
- Phase dispatch is formally stopped in Beads as `dispatch:stopped` on `chess-a0r.3` (event `chess-a0r.3.78`) until Brian dispositions the C1 deviation.
- C3: B8 diff has five findings and one human gate added, plus two runtime status changes and the operational event `chess-a0r.3.78`; no baseline plan structure change was identified. No commit, push, or remote Beads sync was performed.
- C4: the focused Part A readiness report is READY-WITH-CONDITIONS, and work began after its prerequisite issues were closed.
- C5: four legacy closed gate-helper tasks lack close reasons (`chess-a0r.4.14`, `.2.10`, `.1.10`, `.1.3`). PM added comments on each with successor-gate/decision evidence while preserving the original close events. The close-reason fields remain empty; finding `chess-a0r.3.76` remains open pending disposition of that corrective record.
- C12: `chess-a0r.3.77` records 48 of 87 open/blocked task, bug, feature, or spike records lacking estimates and 37 lacking an agent owner label (all 87 have acceptance criteria); `bd lint` reports six issues/eight missing-section warnings. `bd dep cycles` and `bd orphans` are clean.
- C13: two finished assessment claims were reconciled to blocked/unassigned; there are now no active Beads claims.
- C16: `bd find-duplicates` reports 15 mechanical pairs of generic review titles across different components; no duplicate deliverable was confirmed.
- C2, C6–C11: current GATE-112/GATE-113 approvals and finding assessments were spot-checked; historical gate records were not exhaustively re-audited in this pass.
- C7, C14, C15: not fully verified. The connected plan artifact was not available for comparison, and no full-program traceability or execution-order audit was performed.

## What happens after your response

1. Record your decisions verbatim on their Beads issues; never infer a choice from silence or conflicting SDD notes.
2. If you select Fix for the Part A findings, create/claim scoped engineering tasks under B8 and resume Part A after confirming the gates and dependencies.
3. Keep GATE-114 pending until all Part A acceptance criteria, independent reviews, and required evidence are complete.
4. Continue Phase 3 monitoring; GATE-109 condition `chess-a0r.3.60` remains due before first release, and the accepted Part C power-loss gap remains recorded as release risk `chess-a0r.3.71`.
