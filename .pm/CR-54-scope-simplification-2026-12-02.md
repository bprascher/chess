# CR-54: Scope reduction for GATE-115 and CR-45 (Option A)

**Status:** APPROVED IN PART and baselined B16 (Brian Prascher, 2026-12-02, relayed: answers 1, 2, 4; decision `chess-a0r.3.119`). **Not authorized:** replacing `chess-a0r.3.81.8.3` (so the DAT-8 restatement and the marker-item closures wait); any G2 (`chess-ama`, item 9 wording). Added in B16: `.114.9` (item 10 mitigation). The text below is as offered; see `.pm/B16-baseline-record-2026-12-02.md`.
**Modifies:** B15. **Proposes:** local B16. **Prepared:** 2026-12-02 by the program manager.
**Attachments:** `.pm/CR-54-requirement-redline.md` (v0.3) and `.pm/CR-54-design-delta.md` (v0.2). Review: `.pm/CR-54-independent-review.md` (READY WITH CONDITIONS C1 to C6, on the v0.1 attachments). **Inputs:** `.pm/SCOPE-simplification-SA-2026-12-02.md`; `.pm/PHASE3-closeout-plan-2026-12-02.md`. Where this summary and an attachment differ, the attachment's exact text is what is offered, and the difference is a finding.

## 1. Authority and its limits

Brian Prascher, direct chat message in the main session on 2026-12-02: "Go with option A". Relayed to the program manager by the coordinating session. Recorded at `chess-a0r.3.113`.

It chooses the option. It is not approval of this text or of B16, not a G2 pass, not corrective acceptance, not closure or acceptance of any finding or risk, not a ruling on U1, and not push authority.

## 2. What goes beyond the option you chose (please read)

You chose Option A from a short summary: drop the legacy scope, keep the draw-offer code, make interrupted set-aside safe by reordering renames. The following were **not** in it:

| # | Addition | Why |
|---|---|---|
| B1 | The kept code **must change**: it fails two existing `chess-domain` tests (finding `chess-a0r.3.12.32`, Major). Proposed: computer-vs-computer (c-c) `RespondDraw` returns `state_not_allowed` in every unfinished state, consistent with your D-100. One test oracle changes, by someone other than the code fix author | Test run later the same day |
| B2 | The set-aside **moves more files**: every root entry starting `chess.db` except `chess.db` itself, including the `chess.db.pre-restore-*` copies that restore writes, and hand-made files with that prefix. Without this, "start fresh" cannot finish for a store that was ever restored | Review R01; defect exists before CR-54 |
| B3 | `chess.db.pre-restore-*` also **counts as a sign of a lost store** beside an empty database (amends D-137). Becomes one-way at the first release | Delta 5.1 |
| B4 | A **third directory sync** | Delta 5.1 |
| B5 | After an interrupted set-aside, **restore is refused** until "start fresh" is retried; today a restore from a chosen backup can start. The error shown is the existing `Corrupt`, so the message must point to "start fresh" | Review R02 |
| B6 | DAT-8 gains two clauses: the new store does not take the old identity, and files holding earlier data are kept unchanged. This **replaces part of your earlier choice** on `chess-a0r.3.81.8.3` that an interrupted operation stay non-openable until safely resumed | Review R04 |
| B7 | Withdrawing the CR-51 draft bullets also drops other draft obligations, including **keeping the journal bytes when replay rejects a record**. No other requirement states that (see item A3) | Redline 2.4; R07 |
| B8 | The CR-48 architecture (FF-3) edit; `functional_decomp.md` and use-case additions for DAT-8 | Redline 5.3 |

The SA's 7 h estimate and its "no further `chess-domain` change" statement no longer hold.

## 3. Change

1. **Premise ASM-SCOPE-1** (redline section 1): no build able to write user data has been distributed, and no existing store or journal must be kept readable. It expires at the first distributed build that can write a store. NFR-2 crash safety is not relaxed.
2. **DAT-7** (redline sections 2, 4): withdraw the four CR-51 draft bullets (marked withdrawn, history kept). Add the U1 bullet (A or B) or register U1 as TBD-37.
3. **DAT-8** (same ID; one proposed text, redline 3.2): "While a Store set-aside is incomplete and the data directory still holds data that marks the earlier store as lost, the Game shall not report that directory as a successfully initialized first-launch store." With (a) new identity and (b) preservation, and the terms and completion bullets in the redline. Marker scope, L1 and D1 removed.
4. **Design** (delta 5 and 6): new decision D-158. Moved set: `store.id`, temporary id files, `journal/`, `backups/` and every `chess.db*` root entry except `chess.db`. Order: `store.id` first, then entries that are not provenance traces (D-137), then provenance traces. Directory syncs after archive reservation, after `store.id`, before the first provenance rename, and after the last. `chess.db.pre-restore-*` joins the provenance traces. Restore on a split directory is refused (delta 5.3). Store SDD new note 36 and layout-row note; notes 14 and 29 annotated; note 35 and the CR-49 and CR-51 sections and traces superseded.
5. **c-c draw reply** (delta 3, 6.3): D-159, domain SDD amendment 1.0.3, option B (`state_not_allowed`).
6. **GATE-115 record:** dated addendum (delta 4). The process-sequence disclosure and the SA refusal of G1 stay.
7. **Code:** `chess-domain` correction; `chess-store` set-aside (`fresh.rs`, one predicate in `datadir.rs`, failpoints). No new stored format, public command, public error or exit code (inference; no G3 trigger found, which depends on item 1).
8. **Verification** (delta 10, redline 5.2): while a marking item remains, no initialized store is returned and no new identity is written; once none remains the set-aside is complete; a retry finishes it; path and byte manifest shows nothing holding earlier data lost. Includes a fixture made by a real restore, restore refused on split states, sync-error injection, full `chess-domain` and `chess-store` tests, offline gate reported as it is. Power loss and other volumes are not tested. The App-level case V54-03 is blocked until App startup exists (`.3.12.6`) and is not in this CR.
9. **CR-48:** the FF-3 edit (delta 6.2) and a repository-made integer-zero fixture added to `i82.4` acceptance.

**Not in this CR:** App A completion; U1 implementation if ruled in (about 2 to 4 h, low confidence); CR-47/53; CR-44. **Found, not fixed:** a zero-length `chess.db` beside a non-empty `-wal` leaves recovery at a dead end (delta OP-W2-2); a finding is to be filed.

## 4. Decisions superseded or amended on approval

| Decision | Effect |
|---|---|
| `chess-a0r.21.8`: CR-46 Option A (B11) | Legacy-tolerant replay and app recovery direction withdrawn; strict new writers stand |
| `chess-a0r.26`: continue the approved CR-46 path for `.3.96` (only with item A5) | Replaced by section 6 |
| GATE-115 Option B (comment on `chess-ama`, 2026-12-01), choice 2 (`chess-a0r.21.9`), Option B again (`chess-a0r.3.102`) | Compatibility question answered by the premise |
| CR-50 (`chess-a0r.3.105`, gate `chess-y84`) | Remaining scope cancelled |
| CR-51 (`chess-a0r.3.110`, gate `chess-bxr`) | Remaining scope cancelled; artifacts kept as history |
| CR-45 approval (`chess-a0r.23`, B12) | Goal and DAT-8 intent kept; marker candidate withdrawn |
| CR-49 (`chess-a0r.3.104`, gate `chess-9fd`, B13) | Marker alignment withdrawn |
| `chess-a0r.22.7` (L1), `.22.8` (D1 older-binary launch floor), `.22.9` (v1.2 boundary) | Withdrawn |
| CR-52 (`chess-a0r.3.111`, gate `chess-kqz`) | Remaining scope cancelled |
| D-119 (`chess-a0r.3.36`) **items 5 (moved set) and 7 (order)**, and with them the D-136 confirmation of `create_fresh` as to those items | Amended by D-158 |
| D-137 (provenance traces) | Adds `chess.db.pre-restore-*` |
| `chess-a0r.3.81.8.3` (your Option A on finding `.3.81.8`) | "Non-openable until safely resumed", with a marker as candidate, is replaced. The finding closes only on the D-158 property and evidence |
| Decision Log rows for tracker CR-45, CR-46, CR-49/CR-50, CR-51/CR-52 | Kept as history; superseded in part (redline 5.1) |
| `chess-a0r.27` (`chess-4wb` waits for `.3.96`) | **Superseded only if you choose the override in item A8**; otherwise untouched |
| Risk records `.22.10` to `.22.14` | Per item A6 only |

`chess-a0r.28` (CR-45 G2 returned) stays as history. CR-47, CR-48 and CR-53 decisions are not changed.

## 5. Plan delta

### New tasks (created, deferred)

| Bead | Owner | Work | Min | After |
|---|---|---|---:|---|
| `.114.1` | systems-engineer | Apply approved requirement, trace and Decision Log edits, with the `RELEASE_NOTES.md` entry | 40 | `chess-cn6` |
| `.114.2` | system-architect | Apply delta 6.1 to 6.5 and 4 | 60 | `chess-cn6`, `chess-ama` |
| `.114.3` | system-architect, fresh | Verify applied edits | 20 | `.114.1`, `.114.2` |
| `.114.8` | software-engineer, not the fix author | Edit the `tests/policy.rs` oracle and focused test from the applied SDD text | 30 | `chess-cn6`, `chess-ama`, `.114.2` |
| `.114.4` | software-engineer | Correct `policy.rs` only | 30 | `chess-cn6`, `chess-ama`, `.114.2`, `.114.8` |
| `.114.5` | software-engineer | Set-aside per approved delta, with tests | 150 | `chess-cn6`, `chess-ama` |
| `.114.6` | software-engineer, third invocation | Code and oracle review; full four-file c-c diff; `.81.6/.7` re-check | 90 | `.114.3`, `.4`, `.5`, `.8` |
| `.114.7` | systems-engineer | Trace and corrective evidence | 60 | `.114.6` |
| `chess-a0r.3.115` | systems-engineer | RELEASE_NOTES, Decision Log, README (authorized separately; done, PM-verified) | 60 | none |

### Changes to existing records, applied only on approval, in this order

| Order | Record | Change |
|---|---|---|
| 1 | `.101`, `.101.5`, `.103`, `.106`, `.106.3`, `.107`, `.107.1`, `.21.5`, `.21.6`, `.21.7`, `.22.3`, `.22.4`, `.22.5`, `.12.28` | Close as superseded by CR-54. **This must happen before `chess-ama` is resolved**, because that gate also blocks `.21.5` and `.12.28` |
| 2 | `chess-ama` | Rewrite the gate text: single G2 for this reduced scope (its present text describes the legacy design) |
| 2 | `chess-26s` | Rewrite the gate text; depends on `.114.7` instead of `.21.7` |
| 3 | `chess-45r` (G2), `chess-kn0` (G3) | Close as superseded; not passed |
| 3 | `.3.96` | Stays Critical and open until `chess-26s` |
| 3 | `.12.27`, `.12.32` | Depend on `.114.6`; close only on its evidence |
| 3 | `.81.3` / `.12.14` | Wait on `.114.5` instead of `chess-a0r.22` |
| 3 | `.81.4` | Superseded by `.114.6`; `.12.6` waits on `.114.6` |
| 3 | `.81.8` | Wait on `.114.6` instead of `.22.5` and `chess-kn0` |
| 3 | `.3.84` | Wait on `.114.5` instead of `.3.12` |
| 3 | `i82.4` | Add the fixture sentence of delta 6.2 to acceptance |
| 3 | `chess-a0r.21`, `.22` | Re-scoped under CR-54, closed with evidence |
| 3 | `chess-a0r.3.25` (G-4) | Add dependencies on App A children and open Phase 3 findings |
| 3 | `chess-4wb` | Item A8: add dependency on `.3.96`, or record your override |

### Effort and critical path (estimates, PM)

Delta tasks 480 min and `.3.84` 90 min remain: **about 9.5 h**, 12 h with 25% contingency. Preparation (planned 180 min) is done.

Path after your package 1 answer: `.114.2` 60 -> `.114.8` 30 and `.114.4` 30, with `.114.5` 150 beside them but sharing one Cargo target (about 210 in total) -> `.114.6` 90 -> `.114.7` 60 = **about 420 min (7 h)** to the corrective-evidence package. Test runs are slow on this Mac, so treat it as a floor. Autonomy unchanged: run-to-gate.

## 6. Corrective path for `chess-a0r.3.96`

Approved CR and B16 -> superseded tasks closed -> G2 `chess-ama` -> controlled edits and verification -> correction and set-aside code -> independent review -> SE evidence -> your acceptance at `chess-26s` -> close `.3.96`. The record that code preceded G2 is not changed and no approval is backdated. Finding `.3.96` itself names an explicit CR and new baseline with defined legacy behavior as one corrective path.

## 7. Risks (none accepted by this draft)

RSK-S1 premise wrong, a legacy store gets no special recovery (confirm A2). RSK-S2 premise forgotten at first release (add its expiry to release gate checks). RSK-S3 rename order regresses (every-rename test). RSK-S4 concurrent recovery commands, U2 (revisit at front-end recovery design). RSK-S5 a replay-rejected journal gets no recovery until U1 is built, and no requirement keeps its bytes if U1 is deferred. RSK-S6 power-loss and volume behaviour unverified.

## 8. What you are asked to approve

The questions, options and recommendations are in `.pm/DECISION-PACKAGE-2026-12-02.md`. Item map: A1 text and B16; A2 premise; A3 U1; A4 G2 (A4a c-c result, A4b set-aside design and `pre-restore`, A4c restore refused); A5 corrective path; A6 risk records; A7 CR-48 edit; A8 `chess-4wb`; A9 build suppression. A1 without A4 applies only the requirement, trace and Decision Log edits (`.114.1`). A1 without A4 does not apply D-158 or D-159.

**A6 (rewritten per R06).** The set-aside still renames and syncs, so power-loss and volume exposure remains. The earlier acceptance covered the CR-45 marker path and does not carry over.

| Record | Proposed |
|---|---|
| `.22.11` power loss | Re-scope to the D-158 rename and sync sequence; leave **open and not accepted**; disposition at release review |
| `.22.12` volume coverage | Same |
| `.22.13` root lock | Close as not applicable if A2 is confirmed; the concurrency remainder is held as RSK-S4 (new open risk record) |
| `.22.14` pre-marker state | Close as not applicable if A2 is confirmed |
| `.22.10` (the acceptance decision) | Kept as history; note that it no longer covers any open item |

`chess-a0r.3.71` is limited to `chess-store` part C and does not cover the set-aside.

## 9. Verification state of this package

Run earlier today: two `chess-domain` test failures, four `chess-store` recovery failures, `create_fresh` 8 of 8, `chess-app` compile failure; the SA reran the two domain targets. Not run: anything about the proposed set-aside order, moved set, restore refusal or c-c option B (case counts come from a model). Delta v0.2, redline v0.3, iteration 2 and the task records were re-checked by reading (review pass 2); nothing was run. Premise A2 is unverified beyond one Mac.

Not published as an artifact.
