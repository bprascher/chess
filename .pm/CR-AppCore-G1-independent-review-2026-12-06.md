# REV-AppCore-G1-independent-review-2026-12-06

Stance: Reviewer; independent of the implementation and test author (`/root/app_core_g1_mutation_tests`). Scope: current private shutdown diff in `crates/chess-app/src/core.rs`, `crates/chess-app/src/core/tests.rs`, and `crates/chess-app/src/session.rs`; `.pm/CR-AppCore-G1-test-evidence-2026-12-06.md`; and the lifecycle conditions in `docs/engineering/review-chess-app-core-lifecycle.md`. Intent: B22 task `chess-a0r.3.190.2`; private G1 lifecycle correction only. No source or tracker edits were made.

## Baseline and evidence

- [OBS] The scoped worktree contains changes only in `core.rs`, `core/tests.rs`, and `session.rs`; no manifest, public export, wire type, stored-format, or dependency change appears in the scoped diff. The current source diff includes earlier B22 private changes as well as the test task's additions; the evidence record says `core.rs` and `session.rs` were pre-existing B22 edits.
- [RAN, reported by author and independently rerun by PM] `cargo test --offline -p chess-app --lib --features test-support` completed with **114 passed, 0 failed, 0 ignored** after test restoration. I did not rerun this command in this Reviewer invocation. The unsupported no-feature profile and normal package build limitations remain as described in the earlier review evidence.
- [RAN, author evidence] `git diff --check -- crates/chess-app/src/core/tests.rs crates/chess-app/src/core.rs crates/chess-app/src/session.rs` passed after restoring temporary mutations. I did not rerun it.
- [OBS] Prior G1 desk disposition for the earlier private slice was `APPROVED WITH CONDITIONS`; it lists `.3.177`, `.3.178`, and the full `.3.180` mutation/failure coverage as conditions before `.3.12.6` acceptance. That decision explicitly does not accept `.3.12.6` or authorize public Core, `ServerStopping`, or production wiring. [docs/engineering/review-chess-app-core-lifecycle.md, “G1 desk review decision”]

## Acceptance review

| `.3.190.2` criterion | Assessment |
|---|---|
| Independent report evaluates criteria and existing G1 conditions | Met here. Existing G1 conditions remain distinct from this code review; this report is not an SA desk decision. |
| M3/M6/M7/M8 mutation failures and test-to-requirement quality | Evidence records controlled mutations and expected failures for all four. M3 maps to the mailbox-full shutdown test, which checks the actor eventually closes and suspension is durable (`session.rs:1364-1439`). M6 maps to the post-lock phase recheck (`core/tests.rs:558-570`); M7 maps to recovery not overriding shutdown (`:573-606`); M8 maps to recovery surviving caller cancellation (`:608-632`). The author reports the corresponding mutated tests failed, then the restored suite passed. M8 now awaits and asserts the caller task's cancellation before releasing the readiness gate. Updated evidence records that the direct-await mutant still fails after this ordering correction. |
| Failing suspension report/release/journal resume assertions | Met. The test injects a panic from the session time source at shutdown (`core/tests.rs:802-825`), asserts `suspend_failed`, `!task_failed`, `Closed`, stable repeat report, ended actor, released Store, successful `resume_game`, and absence of a Shutdown record. |
| Supported command/result | Supported feature-enabled command and result are recorded above. Root/PM independently reran the exact full command per work order; this invocation relies on that record. |
| Exact changed-file scope and limits | Three private App source files are changed; the test evidence is an added planning/evidence file. No G2/public Core work was reviewed or claimed. Clippy, formatting, workspace checks, coverage, security scans, and full mutation rerun were not performed in this review. |

## Findings

### FIND-REV-APP-CORE-01 [Minor][LIKELY][FIXED] M8 regression can race the caller abort against gate release

- Original location: `crates/chess-app/src/core/tests.rs:624-625`.
- Original issue: the caller's abort was not awaited before opening `ready_gate`, leaving a schedule where the M8 direct-await mutant might finish before cancellation was observed.
- Corrective change observed: the test now awaits `recovery` and asserts `JoinError::is_cancelled()` before `probe.ready_gate.send_replace(true)` (`core/tests.rs:624-626`). The updated evidence records the direct-await mutant failed after the correction, the focused M8 test passed 1/1, and the full supported profile passed 114/114. Root independently reran the focused test, full profile, and scoped `git diff --check` per the work order.
- Disposition: **FIXED** for the test-ordering concern. The initial finding does not remain open. These reruns are reported evidence; I did not execute them in this Reviewer invocation.

No other finding from the scoped diff. In particular, waiting indefinitely for an actor/persistence operation during orderly shutdown remains a known design limitation tracked outside this scope (`.3.159` / CR-53 §8 A13), not a new finding in this review.

## Gate and verdict

Candidate classification remains **G1** for this exact private `chess-app` scope: one existing component, no external signature, dependency edge, stored format, or architecture change observed. This report is a software Reviewer desk review only; it does **not** approve the G1 gate or change the prior SA conditions. No G2/G3 work was examined.

**Verdict: APPROVE for the software review evidence only.** The M8 cancellation-ordering finding is resolved by the reviewed corrective change and reported mutant/test reruns. This is not SA G1 approval, acceptance of `.3.12.6`, or closure of any Beads issue.

## Conformance statement and limits

No MISRA, CERT, AUTOSAR, or other coding standard is identified as in force for this scope; no conformance claim is made. No static analyzer or formatter was run by this Reviewer. The report relies on the supplied controlled mutation results and PM's independent focused/full test and diff-check reruns rather than rerunning tests or applying temporary mutations in this invocation.

Not reviewed: public Core/protocol behavior, production wiring, `ServerStopping`, factory-owned shutdown handle, `.3.183`, broad workspace build/CI, clippy, coverage, security, stalled-persistence behavior, or independent reproduction of M3/M6/M7/M8 mutations.
