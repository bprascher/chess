# CR: Targeted App Core private-shutdown G1 slice

**Version:** 0.1 · **Status:** BASELINED B22 · **Date:** 2026-12-06  
**Tracker item:** `chess-a0r.3.190` (approved and closed) · **Modifies:** B21 · **Baseline:** B22

## Decision requested

**Decision recorded:** Brian approved CR v0.1 and Option B for B22 on 2026-12-06. This targeted baseline authorizes the private App Core shutdown corrections and remaining lifecycle tests. It carries forward only B21 CR-60 tasks still open when B22 was recorded. The Option B strategy leaves the Phase 3 legacy mismatch set out of the baseline.

## Goal and scope

Finish and independently verify the private `chess-app` shutdown/lifecycle slice already represented by the uncommitted changes in `core.rs`, `core/tests.rs`, and `session.rs`. Complete the four surviving mutation cases from FIND-CLR-07 (`M3`, `M6`, `M7`, `M8`) and retain evidence for the failing-suspension recovery case. The slice stays inside `chess-app`; no public API, protocol, dependency, persistence, or production-wiring change is proposed.

The existing `.3.177` and `.3.178` issues are closed and remain closed. Their current code is reviewed as part of the complete diff. `.3.180` remains the source finding and is closed only after the new test task is complete. Parent `.3.12.6` remains incomplete.

## Explicit exclusions

- Public `Core`, `ServerStopping`, production factory wiring, and protocol/`FrontEndSession` work.
- `.3.182` protocol part A and `.3.183` failed-start-after-recovery behavior. SWE recommends a separate G2 CR with public Core integration after design questions 1–4 are resolved.
- The other 50 direct Phase 3 baseline-mismatch children and nested work. No phase-wide B22 restamp is proposed.
- Any new crate edge, dependency, stored format, or design decision.

The follow-on G2 work will need its own approved CR. The current review evidence says the normal App build still reports 109 `dead_code` diagnostics; this G1 slice does not claim to resolve public wiring or the normal build.

## Baseline impact

At baseline creation, `.3.188.2` was closed; `.3.188.3` and `.3.188.4` were still open and were stamped B22 with the new G1 task sequence. The actual human gate `chess-8zk` blocks public Core/G2 work in `.3.12.6` until an explicit G1 pass and separate G2 change control. Preserve the B21 pointer. `.3.188.5` was not released in B21 and remains outside this CR. The other 50 legacy mismatch items remain outside this baseline. `.3.182` is not authorized for re-dispatch.

Brian approved this CR on 2026-12-06. The six approved CR issues are open for execution except the CR parent, which is closed after baseline creation. The current baseline is B22; its local Dolt commit is `m9g5ep5l`, with branch `baseline-b22` and snapshot `.pm/baseline-b22.jsonl`. No remote Dolt sync or Git commit/push was performed.

## Proposed work breakdown

| ID | Deliverable / owner | Estimate | Acceptance and dependency |
|---|---|---:|---|
| `chess-a0r.3.190.1` | Complete private shutdown mutation coverage · SWE | 240 min (low confidence; 2–5 h range) | Kill M3/M6/M7/M8; verify failed suspension is reported and the journal remains resumable; run `cargo test --offline -p chess-app --lib --features test-support` and record the exact result; no public/API/dependency/storage change. Input: current private diff and `.3.180`. |
| `chess-a0r.3.190.2` | Independent code review · fresh SWE Reviewer | 90 min | Review exact diff, each mutation case, suspension recovery, test profile/result, scope and limits. Depends on `.190.1`. |
| `chess-a0r.3.190.3` | SA G1 desk review · fresh SA Reviewer | 60 min | Assess applicable G1 conditions C2/C3/C5 and the private/public boundary; recommend pass, pass-with-conditions, or return. Depends on `.190.2`. |
| `chess-a0r.3.190.4` | Prepare G1 decision package · PM | 30 min | Package criteria, evidence, reviews, findings, process-compliance result, risks and the exact human decision. Depends on `.190.3`. |
| `chess-a0r.3.190.5` | Human G1 gate · Brian | Human time | Explicitly pass or return the G1 package; silence is not acceptance. The gate applies only to this private slice. Depends on `.190.4`. |

**Estimate:** 420 minutes nominal (7 hours), plus 25% contingency (105 minutes). The SWE implementation range is 2–5 hours because four specific mutation cases remain; the review estimates use comparable focused App review and G1 desk-review tasks. These are planning estimates, not commitments. Human review time is excluded.

**Critical path:** `.190.1` → `.190.2` → `.190.3` → `.190.4` → `.190.5`.

## Baseline record

- Human approval: Brian Prascher, “Approve CR-AppCore-G1 v0.1 and Option B for B22 baseline.” Recorded on program issue `chess-a0r`.
- Included execution scope: `.190.1`–`.190.5`; carried B21 tasks `.188.3` and `.188.4` because they remained open at baseline time; architecture task `.188.2` remained closed.
- Human gate: `chess-8zk` blocks `.3.12.6` pending the G1 decision and separate G2 change control. `.3.182` remains outside this baseline and is not authorized for re-dispatch.
- B22 verification: targeted `bd lint` passed for all eight included task issues; dependency cycles none; `bd diff baseline-b22 HEAD` reports no changes. Full repository `bd lint` still reports 36 legacy issues with 42 template warnings; these are outside the B22 issue set and were not edited. Carried B21 documentation estimates remain unrecorded, so no effort projection is claimed for them.
- Execution status: `.190.1` was claimed by SWE at `2026-12-06T16:09:01Z`; the private test implementation and supported-profile rerun are underway.

## Authority and gate

The immediate implementation is classified as G1 because the reviewed private correction changes internal `chess-app` lifecycle behavior without changing an interface, dependency graph, or stored format. A fresh independent SWE review and SA desk review precede the human G1 decision. The previous G1 approval of earlier work does not automatically approve this exact diff. If the implementation crosses the public boundary, work stops for a separate G2 CR.

## Risks and open items

- A surviving mutation may expose a production defect; fix it within this narrow private slice and rerun review.
- The parent `.3.12.6` remains open for public Core, startup/recovery, `ServerStopping`, and production wiring; this proposal does not complete it.
- The normal App build and wider workspace checks remain open from the prior review; the immediate test command is the supported library profile with `test-support`.
- The current changes are uncommitted. Preserve the existing worktree; Git commit, push, and remote Dolt sync remain outside this CR.

## Options

1. **Approve this targeted CR (recommended):** record B22 for this slice and any still-open B21 work, then dispatch `.190.1` after baseline approval.
2. **Return the CR:** comment with the changed task, gate, estimate, or boundary needed; keep all five draft items deferred.
3. **Defer:** keep B21 and this CR draft unchanged. The private code remains unaccepted and no new code task is dispatched.

**Approval statement:** “Approve CR-AppCore-G1 v0.1 and Option B for B22 baseline” — recorded 2026-12-06.
