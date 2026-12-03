# GATE-115: chess-domain c–c draw response and replay correction

| Field | Value |
|---|---|
| Gate | GATE-115 |
| Baseline | B10 |
| Tier | **G2 required** — Q2 yes (cross-component public interface semantics); Q9 yes, Q10 no |
| Approver | Human (Brian Prascher), per SWE-001; decision pending |
| Status | **RETURNED — SA G1 approval not granted; human G2 decision required** |
| Work item | `chess-a0r.3.12.28`; finding `chess-a0r.3.12.27` |
| Evidence / assessment | SA assessment `chess-a0r.3.12.26`; UT-APP-05 regression in `chess-a0r.3.12.25` |

## Change proposal

- **Goal:** Enforce the existing architecture §4.4 rule that c–c games cannot offer or answer draws, both in `Policy::check` and when replay applies a `Fact::DrawOffer`.
- **Components and interfaces:** One existing component, `chess-domain`. No function signature, public action, `ReplayError` variant or shape, journal record, or persisted format changes. c–c `RespondDraw` now returns the existing `DrawNotAvailable`; replay rejects c–c `DrawOffer` with the existing `WrongState { state }` variant at the current state.
- **Design summary:** Deny `RespondDraw` when the context matchup is c–c. In `Game::apply_fact`, reject c–c `DrawOffer` after the existing state gate and before changing `pending_offer` or state. Tests cover both c–c offerer sides, the policy denial, valid h–c engine and h–h human responses, and the existing h–h offer/decline/accept path.
- **Q1:** No — policy and replay changes remain within one existing `chess-domain` component.
- **Q2:** Yes — `Policy::check(Action, &GameContext)` is a provided public interface consumed by `chess-app` through `EngineGateway` (SDD-chess-app §5.7 / IFR-APP-04). Its result semantics change for a supplied c–c `DrawOffered` context: `Ok` becomes the existing `DeniedReason::DrawNotAvailable` (`policy.rs:332–344`). That context is unreachable through valid c–c game actions under architecture §4.4, so this is a correction to intended policy; however, SWE-001 Q2 explicitly includes changed semantics on an externally used interface and does not exempt out-of-invariant supplied contexts. I therefore classify this as G2 despite unchanged signatures, types, error variants, and h–c/h–h outcomes.
- **Q3:** No new component, service, library, process, deployable, or store.
- **Q4:** No dependency edge changes.
- **Q5:** No schema, data ownership, transaction, or persistence technology changes; journal format is unchanged.
- **Q6:** No concurrency, process, deployment, protocol, or sync/async changes.
- **Q7:** No architecture contradiction is introduced. The correction enforces architecture §4.4. SA assessment `.3.12.26` confirmed the row should be denied, but explicitly did **not** approve this gate.
- **Q8:** No safety, security, regulated, or irreversible change identified.
- **Q9:** Yes — observable behavior of the existing `chess-domain` component changes for c–c `RespondDraw` and replayed c–c `DrawOffer` facts.
- **Q10:** No — production behavior changes, so this is not G0.

## Process sequence disclosure

The implementation and focused tests were written and run in the shared working tree **before this GATE-115 proposal artifact was requested and created**. This records the actual sequence; it is not backdated and does not represent prior approval. The code and tests remain unmerged and uncommitted. Following the independent review and SA disposition below, the proposal is RETURNED for a human G2 decision; no approval is claimed.

## Evidence

All commands below ran after the implementation. The replay test was rerun after expanding the case to both White and Black c–c offerers.

| Command | Result |
|---|---|
| `rustfmt --edition 2024 crates/chess-domain/src/policy.rs crates/chess-domain/src/game.rs crates/chess-domain/tests/policy.rs crates/chess-domain/tests/game.rs` | Exit 0; no output |
| `cargo fmt -p chess-domain -- --check` | Exit 0; no output |
| `cargo test -p chess-domain --test policy cc_cannot_respond_to_draw_but_hh_and_hc_responses_remain_available -- --nocapture` | 1 passed, 0 failed, 21 filtered |
| `cargo test -p chess-domain --test game replay_rejects_c_c_draw_offer_fact_without_changing_replay_error_shape -- --nocapture` | 1 passed, 0 failed, 41 filtered; covers both offerer sides |
| `cargo test -p chess-domain --test game ut_dom_039_rule_2_offer_decline_block_and_accept -- --nocapture` | 1 passed, 0 failed, 41 filtered |
| `cargo test -p chess-app --features test-support gateway::tests::ut_app_05_mapped_policy_outcomes_match_the_architecture_table -- --nocapture` | 1 passed, 0 failed, 46 filtered |

## Impact, risk, and rollback

- **Compatibility impact:** At the public policy boundary, a supplied synthetic c–c `DrawOffered` context changes from `Ok` to `Err(DrawNotAvailable)`. This context violates the intended mode policy, but it is still an input accepted by the public function signature and the semantic result changes for its external caller. A c–c `DrawOffer` journal fact that previously replayed now stops replay with `WrongState { state: AwaitingMove }` (`game.rs:651–658`). No valid command path should produce such a fact because c–c offers are denied. The journal bytes and `journal_version` are unchanged. The current evidence does not establish how a shipped application would preserve, quarantine, or recover a pre-existing journal with this invalid fact; that operational compatibility behavior must be decided and specified at G2 before release.
- **Risk:** An existing journal containing an illicit c–c `DrawOffer` has a non-replayable suffix under the correction; replay retains the valid prefix and reports the existing `WrongState` error shape. The implementation adds no migration or legacy replay mode. This is distinct from the policy-only synthetic context and should be included in Brian's compatibility decision. Valid h–c/h–h draw flows remain unchanged.
- **Rollback:** Before acceptance, revert the two implementation hunks and their regression tests. No data migration or stored-format rollback is needed.
- **Changed files:** `crates/chess-domain/src/policy.rs`, `crates/chess-domain/src/game.rs`, `crates/chess-domain/tests/policy.rs`, `crates/chess-domain/tests/game.rs`.

## Review and approval record

- **Independent software review:** Completed, `chess-a0r.3.12.29` (2026-12-01). Reviewer found no functional defect and recorded the Q2 classification question; the reviewer did not approve this gate.
- **System Architect desk review (2026-12-01; reviewer identity: system-architect agent, fresh invocation): RETURNED; G1 not approved.** Rationale: SWE-001 Q2 asks whether semantics of an externally consumed provided/required interface change; `Policy::check` is public and consumed by `chess-app`, and its returned result changes for a supplied c–c `DrawOffered` context. Architecture §4.4 supports that `Ok` was an implementation defect relative to intended policy, but does not make the public result change disappear. Since Q2=yes classifies G2, only Brian Prascher may decide whether to authorize this semantic change. The expected behavior and implementation defect remain noted; this SA disposition does not pass GATE-114 (`chess-4wb`) or any human gate.
- **Options for Brian's G2 decision:** (A) approve the semantic correction as proposed, after defining the handling/preservation of old journals with an illicit c–c offer; (B) require a compatibility design that can read or quarantine such journals while refusing to create new invalid state, with at least two alternatives and rollback/migration impact; or (C) defer the behavior change and keep the issue open, accepting that the cross-component engine path can receive an allowed result for an impossible context. The SA recommends A or B; confidence Medium because the legacy-journal recovery contract was not inspected end-to-end in this review.
- **Evidence inspected:** architecture §4.4 (`docs/architecture.md:742–754`); public policy implementation (`crates/chess-domain/src/policy.rs:332–344`); replay guard (`crates/chess-domain/src/game.rs:651–658`); tests (`crates/chess-domain/tests/policy.rs:866–897`, `crates/chess-domain/tests/game.rs:553–583`); interface card (`docs/design/SDD-chess-domain.md:349–362`); independent reviewer record in `bd show chess-a0r.3.12.29`. Independent reviewer reports focused tests/format checks passing; this SA desk review did not rerun them.
- **Engineer:** No self-approval. No commit, merge, release, or closure is claimed.

## Addendum (CR-54, 2026-12-02)

Nothing above is rewritten. The process sequence disclosure and the System Architect's refusal of G1 stand.

1. **Compatibility.** Under ASM-SCOPE-1 (requirements; expires at the first distributed build that can write a store) no existing journal must be kept readable. No legacy replay mode, migration, quarantine or recovery protocol is required.
2. **Replay.** A c-c `Fact::DrawOffer` is rejected with the existing `ReplayError::WrongState { state }`. Replay keeps the valid prefix.
3. **Policy (replaces the c-c `RespondDraw` result in "Change proposal" and "Q2").** c-c `RespondDraw` returns `state_not_allowed` in every unfinished state; `voided` and `game_over` still take precedence. Against `main`, only a supplied synthetic c-c `DrawOffered` context with an engine offeree changes, from allowed to `state_not_allowed`.
4. **Defect found after this record's evidence.** The code at `b01458c` returned `draw_not_available` and failed `ut_dom_020_...` and `df_08_policy_check_...` (120 reachable cases). The evidence above and review `chess-a0r.3.12.29` ran filtered tests (finding `chess-a0r.3.12.32`).
5. **Recovery limit.** U1 (DAT-7 and a replay-rejected record) is ruled **A** by Brian Prascher, 2026-12-02, relayed (`chess-a0r.3.120`): resume the moves before the record and keep the original file; DAT-7 governs although RULE-5 and NFR-2 promise acknowledged moves; if nothing before the record is readable, the game is offered for voiding. Until that is built, such a journal cannot be resumed.
6. **Gate.** G2 at `chess-ama`: passed by Brian Prascher, 2026-12-02, relayed (`chess-a0r.3.125`), for the CR-54 reduced scope. Corrective acceptance is at `chess-26s` and is not passed. No approval is backdated.

## Addendum 2 (corrective acceptance, 2026-12-03)

Nothing above is rewritten. Recorded by the system architect from Brian Prascher's reply of 2026-12-03, relayed, verbatim in decision `chess-a0r.3.138`.

1. **Acceptance.** "1. Yes, I accept the corrected work at gate chess-26s". This is the corrective acceptance that item 6 of the first addendum left open. The offline gate was still red.
2. **No retroactive approval.** The original implementation, written before the G2 approval, is not retroactively approved. The sequence disclosure and the refusal of G1 stand.
3. **Open work.** "2. Carry as open work": V54-03 and V54-05 are Not Run, not passed and not waived ([trace](../CR-54-DAT-verification-trace.md)).
4. **Finding.** "3. Yes": `chess-a0r.3.96` is closed.
