# Phase 3 close-out plan, 2026-12-02

**Author:** program-manager (Planner and Monitor stance). **Skills:** pm-governance, pm-tracker-adapter, pm-progress-monitor, pm-churn-detector, pm-process-compliance.
**Scope:** planning only. No code or controlled document edited, nothing dispatched, committed or synced. No gate passed, no risk accepted.
**Revision 2 (about 12:30 CST):** Brian chose scope-simplification Option A ("Go with option A", relayed by the coordinator; `chess-a0r.3.113`). Choice of option only. Draft CR: `.pm/CR-54-scope-simplification-2026-12-02.md` (`chess-a0r.3.114`).
**Source state:** beads read 2026-12-02 about 11:40 CST; branch `wip/phase3-checkpoint-2026-12-02`, commit `b01458c` (not pushed, not on `main`).
**Tracker writes made:** released the expired leases on `.3.106.3` and `.3.107.1`; recorded decision `.3.113`; raised finding `.3.12.32`; created draft CR `.3.114` with deferred tasks `.114.1` to `.114.7`, gate `chess-cn6` and records task `.3.115`; deferred `.101`, `.101.5`, `.103`, `.106`, `.106.3`, `.107`, `.107.1`, `.21.5-.7`, `.22.3-.5` on hold pending CR-54; comments on `chess-ama`, `chess-26s`, `chess-45r`, `chess-kn0`, `.3.96`, `.3.84`, `.12.27`, `.12.28`, `.21`, `.22`, `.22.11-.14`. `bd dep cycles` clean.

## 0. Result

**Overall: BLOCKED** (rule: the critical path waits on human gates and on open Critical finding `chess-a0r.3.96`).

**Phase 3 cannot close today.** Gate G-4 (`chess-a0r.3.25`) sits behind most of chess-app Part A, all of Part B, the protocol types, the CLI, the server, four reviews, integration tests, measurements and a desk review. None of Part B, protocol, CLI or server is started. The longest chain is about 62 to 75 hours of estimated agent work plus gate waits.

**New finding from this session (Major, `chess-a0r.3.12.32`):** the unaccepted GATE-115 c-c code fails two existing `chess-domain` tests at `b01458c`: `policy.rs::ut_dom_020_ply_5_full_product_equals_the_table_oracle` and `policy_independent.rs::df_08_...` (120 unexplained differences). By inspection, the new c-c check in `Policy::check` (`RespondDraw`) runs before the state check, so c-c `RespondDraw` outside `DrawOffered` returns `DrawNotAvailable` where the oracles expect `StateNotAllowed`. Whether all 120 differences have that one cause was not checked. The GATE-115 record and review `.3.12.29` ran only filtered tests. Consequences: GATE-115 is not ready for G2 on this code; SA Option A's "no further `chess-domain` change" and its estimate do not hold. Brian's choice was made on a summary that did not include this.

## 1. Inventory to close Phase 3

Progress: 86 of 111 direct children of `chess-a0r.3` closed (77%) per `bd epic status`. The count overstates completion: the open items include the largest work. Estimates are tracker values in minutes. They are estimates, not commitments.

### 1.1 App chain

| Bead | Work | Min | State / blocker |
|---|---|---:|---|
| `.3.12` | chess-app Part A (parent) | 600 | blocked, partly built; remaining effort not re-estimated |
| `.3.95.2` | AnalysisWorker | 240 | gate `chess-4wb` (G2) |
| `.3.95.3` | Review of worker | 90 | `.95.2` |
| `.3.12.6` | Core startup, recovery, shutdown (low confidence) | 360 | `.95.3`, `.81.3`, `.81.4` |
| `.3.12.14` | REV-002 (build) and REV-003 (error shape) | 135 | `chess-4wb`, `chess-a0r.22`, `.12.6` |
| `.3.12.2` | FIND-APP-A-002 recovery mode (Major) | 30 | `.81.3` |
| `.3.12.28` / `.12.27` | c-c draw fix and finding (Major) | 120 | `chess-ama`, `.3.96`; code exists, unaccepted |
| `.3.84` | Align four D4 recovery tests | 90 | `.3.12` (file ownership) |
| `.3.12.10/.11/.12/.23` | App A findings | in tasks above and 1.3 | open |

### 1.2 Remaining Step 2 build (the formal G-4 chain)

| Bead | Work | Min | After |
|---|---|---:|---|
| `.3.13` | chess-app Part B | 480 | `.12` |
| `.3.14` | Protocol types, ts-rs, FF-1 | 240 | `.13` |
| `.3.15` | App review | 180 | `.14` |
| `.3.17` / `.3.18` | CLI headless, then TUI | 360 + 480 | `.14` |
| `.3.19` | CLI review | 120 | `.18` |
| `.3.20` / `.3.21` | Server and its review | 420 + 120 | `.14` |
| `.3.22` | Integration tests | 360 | `.15`, `.19`, `.21` |
| `.3.23` / `.3.24` | Measurements, desk review | 120 + 90 | chain |
| `.3.25` | Gate G-4 (Brian) | 45 | `.24` |

Total 3,015 min.

### 1.3 Change requests, findings and gates

| Stream | Open work | Min | Note |
|---|---|---:|---|
| CR-43/45 set-aside | `.81.3` 240, `.81.4` 90, `.101.5` 60, `.107.1` 120, `.22.3` 360, `.22.4` 120, `.22.5` 60; findings `.81.6/.7/.8`; gates `chess-45r` (G2), `chess-kn0` (G3) | 1,050 | SA assessment proposes replacing most of it |
| CR-46/50/51 GATE-115 | `.106.3` 75, `.21.5` 360, `.21.6` 150, `.21.7` 120, `.3.96` 30; gates `chess-ama`, `chess-26s` | 735 | Same |
| CR-47/53 analysis_used | `.108.2` 150, `.108.3` 90, `19w.7` (Major), `19w.3` 240, `19w.5` 60 | about 540 + fix | `19w.3` returned once for rework; a G2 on the public timeout result will follow `.108.3` |
| CR-48 think_ms | `i82.3` 90, `i82.4` 90, `i82.5` 45; `i82.6`; finding `.12.23` | 225 | G2 direction approved (`.3.109`); architecture edit not in any task (D4 below) |

**Total estimated open agent work to G-4:** about 7,100 min (about 120 h) on the B15 plan. With CR-54 as drafted: about 6,100 min (about 102 h) (B15 total less about 1,635 min of superseded tasks `.101.5`, `.106.3`, `.107.1`, `.12.28`, `.21.5-.7`, `.22.3-.5`, `.81.4`, plus CR-54 preparation and delta 575 min and `.115` 60), plus U1 if ruled in (2 to 4 h, low confidence). Floors: they exclude rework and gate waits.

**Also due before or at G-4:** `chess-ddu` (before CLI/UI code), `chess-nkf` (Brian G2 recommended before TS types, affects `.3.14`), `chess-9ao` (carry into app review), `chess-dfi` (Major, npm audit vacuous), `chess-a0r.3.30` (licence, release), `.3.35`, `.3.71` (accepted release risk), `.3.77`. The other open Phase 1/2 findings need a disposition sweep before the G-4 package.

### 1.4 Critical path

The tracker's own edges give a 13-task closure of 3,615 min with a longest chain of 2,895 min (48 h): `.12 -> .13 -> .14 -> .17 -> .18 -> .19 -> .22 -> .23 -> .24 -> .25`. This is wrong low: it omits the children of `.3.12`, the gates and Brian's condition on `chess-4wb`. With those edges added (method: longest estimate chain by script, `.3.12` counted at its full 600):

| Case | Longest chain |
|---|---|
| Current plan | about 4,500 min (75 h): `.107.1 -> chess-ama -> .21.5 -> .21.6 -> .21.7 -> chess-26s -> .3.96 -> chess-4wb -> .95.2 -> .95.3 -> .12.6 -> .12.14 -> .12 -> .13 -> .14 -> .17 -> .18 -> .19 -> .22 -> .23 -> .24 -> G-4` |
| CR-54, `chess-4wb` still after `.3.96` | about 4,200 min (70 h): CR-54 chain 435, then 30 (`.3.96`), `.95.2` onward as above |
| CR-54, `chess-4wb` decided at package 1 | about 3,900 min (65 h), then through `.114.5` and `.81.3` (taken at its full 240) rather than the worker |

## 2. Can it close today?

No. Realistic outcomes today:

| Outcome | Likelihood (judgement) | Condition |
|---|---|---|
| CR-54 package 1 (redline, design delta, independent review) ready about 15:00 | High | Preparation starts now |
| CR-54 approved, B16, G2 `chess-ama` | Medium to high | Brian answers; review passes first time |
| Controlled edits applied and verified | High if approved | |
| CR-53 design and independent review | Medium to high | none |
| RELEASE_NOTES, Decision Log, README (`.3.115`) | High | none |
| CR-48 App SDD edit (`i82.3`) and verification | High / medium | none |
| Code, review, evidence, `chess-26s` package | Low to medium: about 5 h after G2, so about 20:30 at best, and test runs are slow | G2 by about 15:30 |
| `.3.96` closed | Low | `chess-26s` accepted today |
| AnalysisWorker built and reviewed (5.5 h) | Low | Override of `chess-4wb` at package 1 |
| Green offline gate | Very low: three separate causes (section 5) | |
| G-4 | None | |

## 3. Ordered dispatch list (Option A path)

Rules for all: one Cargo-using agent at a time (one `target/`). Set `BEADS_ACTOR` to the agent's name. No commit, push, sync, gate action or risk disposition. Agent output is not approval.

| # | When | Agent / stance | Bead | Needs Brian first? | Writes | Parallel with |
|---|---|---|---|---|---|---|
| W1 | now | systems-engineer, engineer | CR-54 preparation (`.3.114`) | no (`.pm/` only) | `.pm/CR-54-requirement-redline.md` | W2, W4, W6, W7 |
| W2 | now | system-architect, engineer | CR-54 preparation, finding `.3.12.32` | no (`.pm/` only) | `.pm/CR-54-design-delta.md` | W1, W4, W6, W7; holds Cargo if it runs tests |
| W3 | after W1, W2 | system-architect, fresh reviewer | CR-54 preparation | no | `.pm/CR-54-independent-review.md` | W5 |
| W4 | now | system-architect, engineer | `.3.108.2` (B15) | no | `.pm/CR-53-timeout-architecture.md` | W1, W2 |
| W5 | after W4 | system-architect, fresh reviewer | `.3.108.3` | no | `.pm/CR-53-independent-review.md` | W3 |
| W6 | now | systems-engineer (second invocation, or after W1) | `.3.115` (G0) | no, already authorized | `RELEASE_NOTES.md`, `docs/requirements.md` Decision Log, `README.md` | W1, W2 |
| W7 | now | software-engineer, engineer | `i82.3` (B14, G2 `chess-zhn` closed) | no | `docs/design/SDD-chess-app.md` | W1, W2, W6 |
| W8 | after W7 | software-engineer, fresh reviewer | `i82.4`, then systems-engineer `i82.5` | no for the current acceptance; fixture check is added by CR-54 | evidence | needs Cargo |
| W9 | after package 1 A1 | SE `.114.1`, SA `.114.2`, then fresh SA `.114.3` | CR-54 | A1 (A2, A3, A7) | controlled docs | W10 |
| W10 | after A1 and A4 | software-engineer `.114.4` then `.114.5` | CR-54 | A1, A4 | `chess-domain`, `chess-store` | W9 |
| W11 | after W9, W10 | fresh software-engineer `.114.6` | CR-54 | no | review | |
| W12 | after W11 | systems-engineer `.114.7`, then PM full compliance check and package 2 | CR-54 | package 2 | evidence | `.3.84` may follow `.114.5` |
| W13 | only if A8 = override | software-engineer `.95.2`, fresh `.95.3` | CR-44 | A8 | `chess-app` | contends for Cargo |

W1 to W3 are preparation of a draft change request, not execution of its deferred delta. W7 leaves `docs/architecture.md` FF-3 inconsistent with the App SDD until `.114.2` (item A7); if you prefer no interim inconsistency, hold W7 until package 1.

**CR-47 lane:** W4 and W5 only. `19w.3` and `19w.7` wait for the CR-53 G2. `19w.5` shows as ready but its acceptance needs the corrected implementation; do not dispatch.
**Held:** all items listed in the tracker writes above, including `.3.101.5` (the earlier approved step), superseded in intent by the Option A choice.

### Work orders

**W1** (systems-engineer, Engineer stance; skills se-requirements, se-change-config-management, se-rvtm-traceability). Goal: exact proposed requirement text for CR-54. Inputs: `.pm/CR-54-scope-simplification-2026-12-02.md` sections 3, 4, 7; `.pm/SCOPE-simplification-SA-2026-12-02.md` sections 3, 5, 6; `docs/requirements.md` (DAT-5, DAT-7, DAT-8, NFR-2, RULE-5, Decision Log); `docs/engineering/CR-49-DAT8-verification-trace.md`, `CR-51-DAT7-first-open-verification-trace.md`. Deliverable: `.pm/CR-54-requirement-redline.md` with old and new text for: ASM-SCOPE-1 and expiry; withdrawal of the four CR-51 DAT-7 bullets; restated DAT-8 (same ID) with verification wording; U1 as two alternative texts plus a deferred open item; Decision Log entry draft; trace and RVTM changes. Acceptance: every change cites a CR-54 item and superseded decision ID; no ID renumbered; nothing reads as approved. Constraints: write only that file; coordinate DAT-8 wording with W2. Report: file path, per-criterion status, open points, anything unverified.

**W2** (system-architect, Engineer stance; skills architecture-governance, decision-records, interface-contracts). Goal: exact design delta for CR-54 and resolution proposal for finding `chess-a0r.3.12.32`. Inputs: CR-54 draft; SA assessment sections 3 to 5; `docs/architecture.md` (4.4, D-100, D-119, D-126, D-127, D-137, FF-3); `docs/design/SDD-chess-store.md` (notes 14, 22, 29, 33, 35, CR-51 sections), `SDD-chess-app.md` CR-51 sections, `SDD-chess-domain.md` IFP-DOM-1; `docs/engineering/gates/GATE-115-chess-domain-c-c-draw.md`; `crates/chess-domain/src/policy.rs`, `tests/policy.rs`, `tests/policy_independent.rs` and its table; `crates/chess-store/src/store/fresh.rs`. Deliverable: `.pm/CR-54-design-delta.md`: old and new text per document; GATE-115 addendum; D-119 order amendment; CR-48 FF-3 edit; analysis of both failing tests covering all differences (run `cargo test -p chess-domain --test policy --test policy_independent --offline` and cite output); expected c-c `RespondDraw` result for each state and actor, reconciled with D-100 and architecture 4.4, at least two options, whether code or oracle changes and who may change the oracle; options including A-r revert; consumer impact, rollback, verification list, G2/G3 classification. Acceptance: each claim tagged [OBS]/[RAN]/[INF]/[UNV]; rename-order argument checked against source. Constraints: write only that file; no code, test or controlled edits. Report: path, recommendation, unresolved points.

**W3** (system-architect, fresh invocation, Review Board stance; architecture-evaluation). Goal: independent review of W1 and W2 and of the SA assessment's rename-order argument. Deliverable: `.pm/CR-54-independent-review.md`: findings with severity and evidence, check of the supersession list in CR-54 section 4 for omissions, verdict READY / READY WITH CONDITIONS / REWORK for approval and G2. Acceptance: reviewer authored none of the inputs; no gate or risk disposition. One correction round at most; a second REWORK goes to Brian.

**W4** (system-architect, Engineer; interface-contracts, architecture-styles-patterns). `bd show chess-a0r.3.108.2`. Inputs: `.pm/CR-53-CR47-timeout-contract-2026-12-02.md`, `.pm/CR-53-timeout-requirements.md`, `.pm/CR-47-timeout-design-options-2026-12-02.md`, `.pm/CR-47-timeout-independent-SA-review-2026-12-02.md` and SE review, `.pm/CR-47-analysis-used-design-condition-B12.md`, `crates/chess-app/src/session.rs`, `gateway.rs`, App SDD, architecture 5.5/5.6. Deliverable: `.pm/CR-53-timeout-architecture.md`. Acceptance (bead): concrete interface, consumer and fallback, timing basis, actor and terminal schedules, G2/G3 classification evidenced; unresolved issues escalated; the eight-second figure stays unapproved unless a basis is shown. No code or controlled edits. Claim the bead and heartbeat.

**W5** (system-architect, fresh, Review Board). `.3.108.3`. Deliverable `.pm/CR-53-independent-review.md`: disposition of each prior finding, compatibility, timing and cancellation, verdict. No gate approval.

**W6** (systems-engineer, Engineer, G0). `.3.115`. Inputs: `bd show` of CR-42 to CR-54 records and decisions, `.pm/B12` to `B15` baseline records, `git log`, `git diff main..b01458c --stat`, CR-54 draft, this plan sections 0 and 5. Deliverable: new top `RELEASE_NOTES.md` entry; missing Decision Log entries; README Phase 3 status. Acceptance: as in the bead; CR-54 shown as DRAFT with option chosen only; failing tests and red build stated; relayed decisions marked relayed; no requirement statement changed; no earlier entry rewritten. Note the Decision Log `CR-n` numbering and the tracker CR numbering and report any collision.

**W7** (software-engineer, Engineer; swe-governance, implementation-design-1016). `bd show chess-i82.3`. Inputs: `.pm/CR-48-G2-decision-2026-12-02.md` (Option A), `.pm/CR-48-SA-G1-review-2026-12-02.md`, `.pm/CR-48-UT-APP-16-SE-trace-B12.md`, App SDD about lines 1221 and 1320, `journal_codec.rs`. Deliverable: App SDD wording decode(encode(f)) = C(f), only `Move.think_ms: None` to `Some(0)`. Acceptance (bead): exact property defined; payload schema unchanged; trace references correct. Do not edit `architecture.md` or code.

**W9 to W12:** use the bead descriptions and acceptance of `.114.1` to `.114.7` with the approved package attached; do not issue before the approvals in the table.

## 4. Decisions for Brian

Full text in `.pm/CR-54-scope-simplification-2026-12-02.md` section 8. Two touches:

- **Package 1** (one combined review, about 2.5 h after W1/W2 start): A1 approve CR-54 and B16; A2 confirm ASM-SCOPE-1; A3 rule U1 or defer; A4 G2 `chess-ama` including the c-c result and keep-and-correct versus revert; A5 replace the `.3.96` corrective path; A6 risk records; A7 CR-48 FF-3 edit; A8 `chess-4wb` keep or override; A9 temporary build suppression.
- **Package 2:** acceptance at `chess-26s`, closure of `.3.96`; CR-53 G2 if ready.

A8 is the only item worth answering early if the schedule matters: it lets the App A chain start before package 2. PM formal position on A8 is to keep your rule (an open Critical finding makes the gate verdict not ready).

Also to say now, because it was not in the summary you answered: the GATE-115 code fails two existing tests (`.3.12.32`).

Not needed today: `.3.30` licence, `.3.35`, `.3.71`, pushing the branch.

## 5. Can the build go green early?

Three independent causes keep the offline gate red at `b01458c`:

| Cause | Evidence this session | Fix route |
|---|---|---|
| `chess-app` does not compile (35 dead-code errors) | gate log and rerun | `.12.11`, blocked through Core wiring |
| Two `chess-domain` tests fail | lower-crate run | `.3.12.32` through `.114.4`, after G2; today possible |
| Four `chess-store` recovery tests fail (15 pass, 4 fail); `create_fresh` 8 of 8 pass | targeted run | `.3.84`; CR-54 moves it off `.3.12`; today possible after `.114.5` |

The full lower-crate run was stopped after about 25 minutes (slow first launch of test binaries on this Mac), so `chess-rules`, `chess-engine` and the rest of `chess-store` are **not** fully checked this session; more failures may exist. Clippy was not run.

| Route for `chess-app` | Assessment |
|---|---|
| Wire Core (intended fix) | Legitimate. Needs `chess-4wb`, `.95.2`, `.95.3`, `.114.5/.6`, `.12.6`: about 16 h or more. Not today |
| Temporary suppression | Legitimate only with your approval (A9) and a G1 proposal with SA desk review. SWE-001 ASM-S2 allows a suppression with a written reason, and one exists (`gateway.rs:20`), but `.3.12.14` says do not suppress and neither `.12.11` nor `.12.14` would close. Prefer `cfg_attr(not(test), expect(dead_code, reason = ...))` [UNV] |
| Export helpers publicly | Rejected: breaks the curated facade, G2 |
| Cap lints, drop `-D warnings`, exclude `chess-app` | Not legitimate; at most a labelled partial diagnostic |

## 6. Process and record problems

### Churn

| Signal | Evidence | Cause | Action |
|---|---|---|---|
| GATE-115 design loop, no convergence | CR-46 v0.1 returned; v0.2; CR-50 v0.3 review rework, correction, pass 2 rework; CR-51 first review rework (R01 to R05 Major), pass 2 never delivered | Plan: a requirement for data that does not exist | Stop the line; superseded by CR-54 if approved |
| CR-45 design loop | G2 returned; v1.2; CR-49 reject, correction, recurring Major; CR-52 v0.1 rework, v0.2 unverified | Same | Held; CR-54 |
| Loops hidden by new CRs | Each new CR resets `reopen_count`; per-task counts stay at 1 | Threshold works per bead only | Count review cycles per finding family from now on |
| CR volume | CR-42..CR-53 in about 3 days; baselines B8 to B15 | Small deltas each with a baseline | Batch into B16 |
| App A lease deaths | Two abandoned engineer leases (`.3.12` comments); two more expired today | Agent loss | Re-dispatch only bounded scopes |

### Compliance (quick check; not a full pre-gate audit)

| ID | Severity | Finding | Action |
|---|---|---|---|
| P1 | Critical, known | `.3.96` open | Corrective path through `chess-26s` |
| P2 | Major | Brian's condition "`chess-4wb` not before `.3.96` closes" is a comment, not a dependency | Add the edge, or record the A8 override |
| P14 | Major, new | GATE-115 focused evidence and review `.3.12.29` ran filtered cases only; two existing domain tests fail. Acceptance evidence was insufficient | `.3.12.32` raised; require full-crate test runs as acceptance for every code task |
| P15 | Minor | The Option A choice was relayed by the coordinator, and was made before `.3.12.32` was known | Package 1 asks for approval of the actual text in Brian's own words |
| P3 | Major | G-4 dependencies omit App A children, CR trees and open findings; epic could look near complete | Add edges in B16 |
| P4 | Major | No `RELEASE_NOTES.md` entry for CR-42..CR-53; Decision Log mentions only CR-43/45/49/51 of them; README still says GATE-112 open | Step 2 |
| P5 | Major | Audit attribution: several PM and agent records show actor "Brian Prascher" (for example comments on `.3.96`, `chess-4wb`, `.81.3`; creator of `chess-ama`), because `BEADS_ACTOR` was unset. Human authorship cannot be read from the actor field | Set the actor on every write; do not rewrite history; verify human decisions by quoted text |
| P6 | Major | `i82.3` was dispatched while a required SA review was unrecorded (`i82.6`); caught by the engineer before edits | Close `i82.6` on evidence |
| P7 | Minor | CR roots stale: `chess-a0r.22` and `19w` descriptions still say DRAFT, `.106` `cr_status=proposed` after approval; some CR roots closed as decision records (`i82`), others held open and used as blockers (`.22` blocks `.81.3`) | Clean up in B16; replace `.22` blocker with the specific task |
| P8 | Minor | Stale open Major findings already decided: `chess-kce`, `chess-7ms` (D-94), `chess-7n3` (D-91); decided by Brian 2026-11-09 | Close with the decision reference |
| P9 | Minor | Claim hygiene: `.81.4` open but assigned; `.81.3` blocked with partial uncommitted-then-checkpointed code; `.12.28` assigned to PM | Tidy at next dispatch |
| P10 | Minor | Stale bd memory (`phase-3-paused-2026-11-28-brian-weekly`) says D4 blocked on GATE-112; false | Replace (text below) |
| P11 | Minor | `bd lint` 6 issues / 7 warnings; Phase 3 epic carries both `baseline:B14` and `B15` labels; `.3.77` open | PM hygiene |
| P12 | Note | Checkpoint `b01458c` contains unaccepted GATE-115 code. `.3.96` requires it stay unaccepted and unmerged | Do not merge the branch to `main` before acceptance |
| P13 | Note | CR packages since B8 live as `.pm/` files; operating rules ask for artifacts the human can comment on | Publish CR-54 package 1 as one artifact |

`bd dep cycles`: none. `bd stale -d 3`: none. Not checked: C2, C5, C7, C14 (plan artifact currency), independence of each past review, orphan scan.

Proposed memory replacement: "Phase 3 as of 2026-12-02: checkpoint b01458c on wip/phase3-checkpoint-2026-12-02 (unpushed, unmerged); offline gate red (chess-app dead code, .3.12.11); GATE-112 and GATE-113 approved; open: chess-ama, chess-26s, chess-45r, chess-kn0, chess-4wb, finding .3.96; Brian chose scope Option A (chess-a0r.3.113); CR-54 draft chess-a0r.3.114 awaits approval (gate chess-cn6); old marker/legacy tasks deferred; finding chess-a0r.3.12.32 (c-c code fails 2 domain tests); 4 store recovery tests fail; plan .pm/PHASE3-closeout-plan-2026-12-02.md."

## 7. Verified and not verified

Also run this session: the two domain test failures, four store recovery failures, `create_fresh` 8 of 8. Verified from beads and files: issue states, dependencies, estimates, gate states, lease expiry, the build failure log, presence and version marks of the CR-51/52 files, absence of CR-43..CR-53 entries in the latest `RELEASE_NOTES.md` section. Not verified: any agent-reported test result before this session except those just listed, the content quality of CR-52 v0.2, the SA scope assessment's source claims, remaining effort on `.3.12`.

## 8. Next step

Dispatch W1, W2, W4, W6 and W7 now. When W3 returns, the PM publishes CR-54 package 1 as one private artifact.
