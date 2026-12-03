# SDD-chess-domain: Software Design Description for the `chess-domain` crate (Policy and Game domain)

| Field | Value |
|---|---|
| Document | docs/design/SDD-chess-domain.md |
| Version | **1.0.3** (amendment of 2026-12-02, D-159, to the baselined 1.0.2; see the change log) · **1.0.2 BASELINED** (amendment of 2026-11-09 to 1.0.1, which amended the 1.0 baseline of 2026-11-05; 1.0 supersedes 0.4.6 DRAFT) |
| Date | 2026-11-09 (amendments 1.0.2 and 1.0.1; v1.0: 2026-11-05; v0.4.3: 2026-11-04; v0.3.1: 2026-11-01; v0.1: 2026-10-30) |
| Style | IEEE 1016-style (viewpoints and design entities). No conformance to a numbered edition is claimed |
| Owner | Software engineer role (Claude), for Brian Prascher |
| Approver | **Baselined at v1.0 by Brian Prascher (G2), 2026-11-05 (tracker chess-a0r.1.53, decision recorded); G1 desk reviews as recorded in the Gate record; open conditions are listed in the 1.0 row of the change log. No other approval is claimed.** *Earlier status, kept as history and superseded by the preceding sentence:* **Pending.** Design-only work (documents, no code) is gate **G0** (SWE-001 §3), so no approval is needed to hold this draft. The rulings applied in v0.2 were approved by Brian Prascher on 2026-10-31 (SDD-architect-triage section 5, decisions 1 to 13; requirements Amendment 7, CR-9.1); this revision applies them as text. **Versions 0.4.2 and 0.4.3 also carry decisions that are not part of that approval:** D-85 and D-87 are the architect's own rulings (architecture Addendum E; not ratified by Brian, not reviewed); D-78 was ruled by the architect under Brian's delegation and **ratified by Brian Prascher on 2026-11-04 (option A, G2; architecture OQ-28, Addendum F)**; D-79 was ratified by Brian on 2026-11-04. The SDD adds no decision of its own. Implementation inside the crate with the §3.2 edges and §5.7 contracts unchanged is G1 (system-architect agent, desk review). Items in section 10 that remain open and touch an edge, a dependency, a journal record kind or a protocol are G2 (Brian Prascher). No approval of this SDD itself is claimed. **Version 0.4 carries architecture Amendment 8 (D-63 to D-73, SF-01 to SF-22; approved by Brian Prascher on 2026-11-04, carried into the SDDs) into the text; it had no desk review, *(Update 2026-11-04: the two OQ-16 desk reviews were held on version 0.4.1 of the three SDDs and returned PASS WITH CONDITIONS; version 0.4.2 answers them and has not been re-reviewed.)* and OQ-16 stayed open until the system-architect and the systems engineer had reviewed the batch in the SDDs.** *(Status 2026-11-05: OQ-16 is closed, closed 2026-11-04 by Brian Prascher, gate G-2, beads chess-a0r.1.47 `[OBS architecture.md:2764]`; the sentence is the history of 0.4 to 0.4.3.)* The domain parts that Amendment 8 marks G2 (`StartPosition`, the terminal re-check on resume, `Suspend.cause`, the SAN policy of replay) were approved by Brian as decisions, not as this text **Amendment 1.0.1 (2026-11-09):** G1 text amendment, one crate, recording decisions already made by Brian Prascher on 2026-11-09 (G-3 passed with conditions: B2 `ROSTER_NAMESPACE` accepted, B3 journal ply base, B5 finals clocks not journaled; tracker chess-b9j, chess-9mm, chess-7m5, chess-4yc, chess-ebi, chess-0yz) and the as-built behaviour confirmed by the G1 desk review of the code ([desk-review-G1-step1.md](../engineering/desk-review-G1-step1.md), PASS WITH CONDITIONS, rulings D1 to D20). The Decision Log entry is **CR-16** (entered in requirements.md 2026-11-09). No approval of this amendment is claimed; the baseline of 1.0 by Brian Prascher (2026-11-05) is unchanged. **Amendment 1.0.2 (2026-11-09, task chess-bmx):** G1 text, one crate, recording Brian Prascher's decisions of 2026-11-09 typed in the session and relayed by the coordinator (R-1, R-2, PD-2; architecture Addendum I, D-98 to D-100); the amendment text is unreviewed and no approval beyond his decisions is claimed. |
| Status | BASELINED v1.0 (2026-11-05; was DRAFT v0.4.6), amended as 1.0.1 and 1.0.2 on 2026-11-09 (status stays BASELINED; *1.0.2:* G1 text recording Brian Prascher's policy decisions R-1, R-2 and PD-2, architecture D-98 to D-100, unreviewed; the amendment is G1 text and awaits the Reviewer's and the architect's review of the text, see the 1.0.1 row). *1.0.1:* the step-1 code of `crates/chess-domain` exists and was built and tested by its author; Rust signatures are the public API as built unless a section says sketch. `Code:` lines in section 4 still read "(pending)" and are not updated by this amendment `[UNV]` |
| Blocks (architecture §2.2 names) | `chess-app core :: Policy` and `chess-app core :: Game domain` (crate `chess-domain`, pure): `Game`, state machine, `Clock`, `EloCalc`, `RosterGen`, `VariationTree`, `EcoTable`, `BoardGrid`, stats aggregation |
| Upstream baselines read | architecture.md v1.0 through Amendment 8 and Addenda B to F of 2026-11-04 (D-63 to D-88, SF-01 to SF-22, §7.2, §7.6, §11.4) in addition to amendment 7 (D-38 to D-50, §3.2, §5.7, §7.6, FF-1 to FF-8); functional_decomp.md v1.0; requirements.md v1.0 Amendment 8 with extensions 1 and 2 (CR-9 to CR-12); test-strategy.md 1.0 Amendment 8 `[UNV: not re-read for 0.4.5]`; SWE-001 v1.1.1; [SDD-architect-triage](SDD-architect-triage.md) (approved 2026-10-31); [SDD-SE-desk-answers](SDD-SE-desk-answers.md) (resolved 2026-10-31) |
| Sibling SDDs | [SDD-chess-rules](SDD-chess-rules.md), [SDD-chess-store](SDD-chess-store.md), [SDD-chess-engine](SDD-chess-engine.md), [SDD-chess-app](SDD-chess-app.md), [SDD-chess-server](SDD-chess-server.md), [SDD-chess-cli](SDD-chess-cli.md), [SDD-ui](SDD-ui.md), [SDD-desktop-tauri](SDD-desktop-tauri.md) |

Evidence tags follow `swe-governance` §6: `[OBS file:line]` read in this session, `[INF]` inferred, `[UNV]` not verified, `ESTIMATE` a design value without a measurement. There is no SRS in the repository (SWE-001 "Upstream artifacts"), so the trace runs from requirement and function IDs of the upstream documents straight to design entities `DD-DOM-nnn`. Line numbers in `[OBS architecture.md:n]` refer to the amendment 6 text read for v0.1 and may have shifted in amendment 7 `[UNV]`; re-anchor them at the next full read.

### Change log

| Version | Date | Change |
|---|---|---|
| 0.1 DRAFT | 2026-10-30 | First draft. Edit E-10 of the consistency review (journal DTO wording in 3.4) was applied by the reviewer. |
| 0.2 DRAFT | 2026-10-31 | G0 text edits implementing approved decisions only. **TR-3** (D-40): `GameId` and `PlayerId` are UUID newtypes defined here; integer ids never appear. **TR-4** (D-41): the implicit-resume fallback is removed; `Fact` maps 1:1 to journal record kinds (table in 3.11.1) with `DrawDropped`, `PlayResume`, `SuspendResume`. **TR-6** (D-43): `Personality` with `error_permille: u16` is the stored and identity type (DD-DOM-020); no `engine -> domain` edge. **TR-7** (D-44): this crate owns the counting predicate and arithmetic; SQL views are gone. **TR-9** (D-46): `RosterGen` takes a plain `UciEloRange`; the engine constant is not named here and no numeric range is written. **TR-11** (D-50): feature `ts` on the six wire value types; `Command` is `GameCommand`. **TR-12**: `SplitMix64` duplicated in the engine with shared vectors (FF-8); `error_pick_seed` is here; `TimeSource` and `Rng` traits here, implementations in `chess-app`. **TR-1** (D-38): `BoardGrid::from_fen`, `BoardView.last_move` as UCI text, `BoardStyle` names; no `cli -> domain` edge. **XC-14**: ECO per move, app reads `view().eco`. **XC-17**: this crate owns `slot_holders`, `check_player_action` and the `WhatIf` precondition; `archived_player` added. **XC-23**: `ClockSpec::from_minutes_plus_seconds`. **XC-24, decision 13**: `VariationTree` consumer is the PGN mapping; saving from the final position is refused. **UR-25**: the Elo chart renderer is the CLI's. **UR-26/Q-SE-22, Q-SE-4/5/25**: interpretations recorded. **XC-29**: scope wording. **XC-30**: IDs written `PREFIX-nnn`, none renumbered (one- and two-digit forms zero-padded to three digits); new IDs added at the end of each family. Interface-card IDs (`IFP-`, `IFR-`) keep their single-digit form because architecture §5.7 and the triage cite them (for example IFP-RUL-5). FIND-DOM-001 to FIND-DOM-012 marked RESOLVED where a ruling settled them (section 10). |
| 0.3 DRAFT | 2026-10-31 | G0 text edits applying the joint-review rulings ([SDD-v0.2-joint-review](SDD-v0.2-joint-review.md) section 7; requirements CR-9.8 to CR-9.12; architecture amendment 7 addendum A, D-41, D-46, D-50, D-51, D-52, D-58). No new decision. **FIND-JR-003, FIND-JR-004:** the `Fact` table (3.11.1) is rewritten to the architecture §7.6 table, which is authoritative: every payload field the record has is a `Fact` field (`DrawDropped{by, cause}`, `Start` gains `white_kind`, `black_kind`, `custom_start`, `Clock` carries `running_side`); the variant names `Ended` and `Aborted` stay, and the table names the journal kinds `GameEnd` and `Abort`; the `Voided` field is `reset_player`. **FIND-JR-002 (domain part), D-58, OQ-DOM-007 closed:** `Game::decide` is the only emitter of `DrawDropped`; crash recovery is `decide(Suspend)` then `decide(SuspendResume)`. **FIND-JR-008, D-46, OQ-DOM-006 closed:** `first_k_after(category, stored: &[u32])` takes every stored `roster_index`; the store computes nothing (the name `next_roster_index` is dropped). **CR-9.11:** the "standard start only" restriction on `EcoTable::observe` and `eco_for_import` is removed. **CR-9.8, CR-9.11, OQ-DOM-005 closed** as far as they go; **CR-9.12, CR-9.13, D-59 (ACCEPTED; OQ-ECO-1 to OQ-ECO-3 decided):** `eco_for_import` is replaced by an outcome type `EcoImportOutcome` (agree, mismatch, tag only, table only, neither) and a resolve step (IFP-DOM-6, 3.11.9; G1 for this design as architecture §5.8 states); new tests UT-DOM-071, 112, 113. OQ-DOM-009 records the remaining points. **FIND-JR-005, OQ-DOM-008 closed:** `Orientation` is in the curated list (architecture §3.2, §5.7). **FIND-JR-010:** the "`RngFactory`" wording is removed (no such type exists). **OQ-DOM-004** narrowed (D-50). Finding prefixes are unchanged (CR-9.9). |
| 0.3 DRAFT (addendum) | 2026-11-01 | G0. User rulings of 2026-11-01 and [SDD-v0.3-joint-review](SDD-v0.3-joint-review.md). **FIND-JR3-006:** ECO tag normalisation (`normalize_eco_tag`; A00 to E99; malformed counts as no tag; stored code normalised; name empty when the PGN's ECO is kept) and ply-0 lookup of a custom start; OQ-DOM-009 RESOLVED. **FIND-JR3-005 (domain part):** `Mismatch` needs no tag name. **FIND-JR3-007:** IFP-DOM-6 prints only `classify_import`, `resolve`, `EcoChoice`; `eco_for_import` is retired. **FIND-JR3-008:** the CR-9.11 ECO test is renamed UT-DOM-114 (UT-DOM-111 stays the `Personality` test). **FIND-JR3-013:** `FIND-RUL-1` cited as `FIND-RUL-001`. |
| 0.3.1 DRAFT | 2026-11-01 | G0. Applies architecture addendum B and C: `normalize_eco_tag`, ply-0 lookup and `classify_import`/`resolve` already follow D-60; no domain change from D-62. Version label unified. Cites D-60 (ECO import refinements), D-61 (`EngineFactory` owned by `chess-app`) and D-62 (PGN duplicates and the ECO question stay two steps; OQ-23 closed). Nothing is approved; no code exists |
| 0.4 DRAFT | 2026-11-04 | G0 (text). Carries architecture **Amendment 8** into the domain design (approved by Brian Prascher on 2026-11-04, carried into the SDDs; no desk review; OQ-16 open). **D-64, SF-02, SF-13:** `StartPosition = Standard \| Custom(Fen)` defined once (3.11.6 and DD-DOM-005), the standard-start test compares all six FEN fields, the constructor normalises, `custom_start` is derived from it. **SF-15:** the `EndReason` table gains the journal reason codes (3.5). **SF-10:** `VoidReason` journal strings `reset` and `unreadable`. **SF-16:** `Fact::Start` keeps `started_at` but the journal record has no `started_at` field; it is the record's `wall_ms` (3.11.1). **SF-21:** `Fact::Suspend` and `decide(Suspend)` carry `cause: SuspendCause` (`Detach`, `Shutdown`, `Recovered`). **D-63, SF-01:** the three time totals are not in the `Fact`; the domain states the accrual rule once (new 3.11.13, `TimeTotals`). **D-65 part 1:** a pure terminal check on the replayed position, reported by `replay`, and a command that emits the missing `Ended` (3.11.1, 3.11.2). **D-72 (BP-013):** a SAN mismatch with a legal `uci` is a logged warning, not a replay error. **SF-22:** a `DrawDropped.by` mismatch is logged and replay continues. **D-67 (v), D-69:** T18 also accepts `Voided` after `Ended` when replaying a journal (3.10). **D-64:** `StatsRow.custom_start` and `rating_track` use the one definition. **F6 (D-76 consequence):** `cargo tree -e normal,build` in 3.4 and CT-DOM-003. **P10 (rest):** the `uuid`, `serde` and `thiserror` lookup note (3.4, 11.4). **L5 (D-76):** `FZ-DOM-001` keeps its ID and becomes a `proptest` random-input property test; `cargo-fuzz` removed; the accepted loss is stated. New tests UT-DOM-115 to UT-DOM-122. No ID renumbered. Not approved, not desk-reviewed |
| 0.4.1 DRAFT | 2026-11-04 | G0 (text; the rulings were made by the architect under Brian's delegation and are reversible by him). **D-78 (Addendum D, ruling 1):** 3.11.13 replaces the open XC-DOM-A8-1 text by the `seed_from_facts` rule and the stated loss; UT-DOM-122 extended, UT-DOM-123 added; XC-DOM-A8-1 closed. **D-79 (ruling 2):** IFP-DOM-2 `ReplayItem` and `MoveCheck` are public types, no longer a proposal; 3.11.1 SAN policy is the five-step reading (any `fen_after` difference is `FenMismatch`); UT-DOM-118 extended; XC-DOM-A8-2 closed. XC-DOM-A8-3, -4 and -5 stay open for the desk review. No ID renumbered. Not approved, not desk-reviewed; OQ-16 stays open |
| 0.4.2 DRAFT | 2026-11-04 | G1 (text). Answers the domain-owned items of the OQ-16 desk reviews (architecture Addendum E, chess-a0r.1.31, **not reviewed**): ASM-10 closed in 3.11.13 on design evidence; D-78 marked not ratified and awaiting Brian's choice (OQ-28), XC-DOM-A8-1 re-labelled "applied, open" (M-2, m-8); D-79 marked ratified by Brian (2026-11-04); **D-85** `ended_at` of the terminal re-check (3.11.1); **D-87** XC-DOM-A8-3 resolved (§4.3 diagram shows the replay-only transition); the damaged-journal note for the seed (D-83). Nothing is approved |
| 0.4.3 DRAFT | 2026-11-04 | G1 (text) carrying Brian Prascher's decisions of 2026-11-04 (architecture Addendum F, chess-a0r.1.41; requirements CR-12), **not reviewed**. **OQ-28 (G2, option A):** D-78 is ratified; 3.11.13 states the loss as "may lose up to one turn of time per stop; not required to", defines `total_active_ms`, gives the bounds L(P) <= T(P) <= U(P), and states the treatment of `DrawOffered` time and of an open draw-offer interval at a stop (the seed counts none); **UT-DOM-122 and UT-DOM-123 are reworded to bounds** (the "equals ... minus the unfinished turn" wording is removed, XC-DOM-A8-4, m-10); new UT-DOM-124. **OQ-27 (G3, option A):** 3.11.6 notes that the canonical form omits `SetUp` and `FEN` for the standard start (a `chess-rules` function, UT-RUL-031) and that UT-DOM-115 row 4 covers the classification only. **RR-A-2:** XC-DOM-A8-3 says `GameEnd` only; T18 and the §4.3 diagram are unchanged (`Voided` only from `Completed`). **RR-S-1:** the DAT-3 matrix row lists UT-DOM-122, 123, 124. **RR-S-6:** the Approver row names D-85, D-87 and D-78 correctly; approver text reads "approved by Brian Prascher on 2026-11-04, carried into the SDDs". No ID renumbered. No Mermaid block edited |
| 0.4.4 DRAFT | 2026-11-05 | **G0** for the wording items, **G1** for the UT-DOM-118 fixture text (needs the later architect desk review; not self-approved) (chess-a0r.1.38, chess-a0r.1.44). **F-07:** UT-DOM-118 gains the en passant two-spelling fixture; XC-DOM-A8-5 stays open (the normalisation choice is not made). **Drift guard (SF-02):** UT-DOM-115 gains the one-variant-per-field rows shared with UT-RUL-031 row (5). **FIND-R23-006:** header and Amendment 8 row status marker (OQ-16 closed 2026-11-04, Brian Prascher, G-2, chess-a0r.1.47). **FIND-R23-007:** "Upstream baselines read" refreshed. No ID renumbered. Not approved, not desk-reviewed |
| 0.4.5 DRAFT | 2026-11-05 | **G0** for the wording items, **G1 (text; needs the architect desk review, not self-approved)** for the UT-DOM-118 fixture (chess-a0r.1.44, "G1 desk review fixes", fix cycle 1). **FND-G1-001:** the en passant row of the drift-guard table (UT-DOM-115, 3.11.6) is marked expected result pending XC-DOM-A8-5, with both outcomes named; the sentence of 3.11.6 and the table now agree. **FND-G1-003:** the table is defined once in UT-RUL-031 row (5) (seven rows) and referenced; the "four BP-005 starts plus one variant" wording is removed. **FND-G1-004:** UT-DOM-118 names 1.e4 (no capture possible) and 1.a3 d5 2.a4 d4 3.e4 (capture possible; `-` gives `FenMismatch`). **FND-G1-011:** "SWE-001 v1.1.1" cited. XC-DOM-A8-5 stays open. No ID renumbered. Not approved |
| 0.4.6 DRAFT | 2026-11-05 | **G0** for the citation fix; **G1 (text)** for UT-DOM-118 (work order CR-4 T-B reopen 1, chess-a0r.1.54.2, applying `SDD-G1-rereview-2026-11-05.md`). **FND-RR2-08:** the leading clause no longer says a text-only en passant difference is not an error; fixture (a) is marked expected-result-pending XC-DOM-A8-5 and states what is asserted and what waits for step-1 code; fixture (b) states that a normalisation that drops the en passant field is a failure; XC-DOM-A8-5 stays open. **FND-RR2-03 (editorial):** the `ClockSync` cite is `architecture.md:602`, not `:477`. The rules SDD step 5 wording ("as parsed") is not edited here. Nothing compiled or run `[UNV]`. No Mermaid edited. No ID renumbered. G1 (text); **not desk-reviewed by an independent reviewer after this fix**; not self-approved; no label changed to 1.0. |
| 1.0 BASELINED | 2026-11-05 | **Baselined by Brian Prascher (G2), tracker chess-a0r.1.53 (ruling of 2026-11-05 accepting the PM recommendations).** Label change only: no design content changed from 0.4.6 DRAFT. Basis: readiness-step2-3.md (READY-WITH-CONDITIONS), the OQ-APP-015 cycle (D-89, option B; SDD-G1-rereview-2026-11-05.md, APPROVE WITH CONDITIONS, fix pass applied). Residual risks accepted by Brian: FIND-R23-015 (lightly reviewed text); fix-pass text after the limited re-review not independently re-reviewed; OQ-APP-016(b) open, Minor. Open conditions: chess-ddu (OQ-APP-016(b), FND-RR2-04 and FND-RR2-06; owner software-engineer with an architect desk review; before the CLI and UI reducers are coded); chess-bix (architecture 11.4.15 fact 8 and D-89 untimed-game alignment; owner architect; with the next architecture amendment, before app code); chess-2bb (XC-DOM-A8-5; owner software-engineer; at step-1 domain code); chess-e64 (TBR-4, NFR-2 full-sync refusal case; systems-engineer proposes, Brian reviews; before store code chess-a0r.3.6); chess-out (OQ-17 part 1, final G2 acceptance by Brian of docs/engineering/dependency-lookup-step1.md v0.2; before the first Cargo.toml entry, chess-a0r.2.2); chess-ckq (OQ-14 spike scope and GATE-101+ records; owner software-engineer; first store code and each block's first code task); TBD-36 (CLI signal and subcommand exit status; Brian, G3; chess-a0r.3.16, before CLI code). The rules SDD (0.3.5 DRAFT) is not part of this baseline. No other approval is claimed |
| 1.0.1 BASELINED (amendment) | 2026-11-09 | **G1 (text, one crate; chess-fwm = C-D1, baseline B4; Decision Log CR-16).** Reconciles this baselined SDD to the step-1 code and records decisions already made on 2026-11-09 (architecture Addendum H, D-90 to D-95). Applies desk-review drafts **A-D1 to A-D7** and the wording of [step1-domain-conditions-evidence.md](../engineering/step1-domain-conditions-evidence.md) section 6. **A-D1 / B5 (D-94):** finals clocks of a finished game are not journaled; `Game::journal_eq` and what it skips; `Pause` from `Paused`; transitions without a fact; no pending termination before the first move (3.11.1, IFP-DOM-2). **A-D2:** a `Clock` fact after the end is ignored; `Ended` is trusted as recorded (3.11.1). **A-D3:** policy notes (a) to (f) incl. T4a `EngineFailed` in `DrawOffered` (3.10, 3.11.5), the independent table as the oracle (UT-DOM-020, UT-DOM-129); **PD-1 to PD-4 and the unconfirmed readings are open questions for the Systems Engineer** (OQ-DOM-010 to OQ-DOM-015). **A-D4:** ECO transposition wording and UT-DOM-070 (3.11.9). **A-D5:** `TreeError::TooDeep` (3.11.10, DD-DOM-016, §5). **A-D6:** same `PlayerId` on both seats (3.11.6, UT-DOM-025). **A-D7:** XC-DOM-A8-5 resolved (3.11.6, 3.11.1, UT-DOM-115, 10.1). **B2 (D-91):** `ROSTER_NAMESPACE` accepted (3.11.8, FIND-DOM-004). **B3 (D-92):** ply base: `Fact::Move.ply` is zero-based and the journal stores it as is; the store applier writes `MOVE.ply = journal ply + 1` (3.11.1). New IDs: UT-DOM-125 to UT-DOM-129, OQ-DOM-010 to OQ-DOM-015, ASM-DOM-009. No ID renumbered, no design decision of this SDD changed except where a section says "1.0.1". **Not done:** the `Code:` lines of section 4 (code paths) are not updated; the SDD still describes the roster pools as editable until release. Review of this text: PENDING (Reviewer and architect desk review). Not approved **Re-check addendum (same day, tracker chess-921; G1 text):** applies [review-step1-recheck.md](../engineering/review-step1-recheck.md) CND-3/RC-02 (`journal_eq` does not compare remaining times of a finished game even when a journaled `Clock` fact precedes `Ended`, but compares the clock spec), RC-12 (late `Clock` is a silent no-op; OQ-DOM-017), and the Systems Engineer's draft wording changes (a), (b3), (e), (f), F-3 and the PD-1/2/4 recommendations as notes and open questions in 3.11.5 (OQ-DOM-016, OQ-DOM-017). The recommendations R-1 (`SelectClock`) and R-2 (Training `WhatIf`) are **not adopted** and stay OQ-DOM-014 and OQ-DOM-015 for Brian. Still no approval claimed |
| 1.0.2 BASELINED (amendment) | 2026-11-09 | **G1 (text, one crate; task chess-bmx, baseline B4; code by the software engineer, task chess-3ey).** Records Brian Prascher's decisions of 2026-11-09 (typed in the session, relayed by the coordinator; architecture Addendum I, **D-98, D-99, D-100**). **3.11.5:** the `SelectClock` row and note (d) replaced (R-1: a clock cannot change after a game has started; `state_not_allowed` in every unfinished state, absent from `allowed_actions`; `check_setup` is the single owner of the clock rules); the `WhatIf` row and a new note (R-2: Training live only in `AwaitingMove` with a human to move; finished games unconditional); the `RespondDraw` row and a new note (PD-2: `state_not_allowed`, no new reason); the SE wording items applied as the architect's reading of SE-CONF-POLICY-1 under the coordinator's instruction (a) last row lists both kinds, (b3) "S, game not finished", (c) `not_human_turn` before `state_not_allowed`, PD-1 Engine `MakeMove`, PD-4 precedence sentence, (e) `SetMoveDelay` including `Suspended`, (f) already T4a, F-3 "unfinished" versus `InProgress`; the SE's R-1 and R-2 are no longer "not adopted" (they are Brian's decisions) and R-3 is applied. **DeniedReason:** `DeniedReason::TrainingUntimed` is no longer produced by `Policy::check` and stays in the enum; retiring it is a protocol change (G2) and is **not decided (FOR BRIAN)**. **Section 7:** UT-DOM-020, 022, 129 notes; new **UT-DOM-130**. **Section 11:** OQ-DOM-010 to OQ-DOM-016 closed or applied (OQ-DOM-017 stays open); new OQ-DOM-018. No public signature or type changed; no journal, protocol or architecture 4.4 table change (the architect's reading, confirmation asked of Brian). Figures cited from [step1-domain-conditions-evidence.md](../engineering/step1-domain-conditions-evidence.md) ("R-1 / R-2 / PD-2"), not re-run for this edit. **Not done:** the SE has not re-confirmed the applied wording (no SE record after SE-CONF-POLICY-1); no Reviewer review; the `Code:` lines of section 4 are untouched. No ID renumbered |
| 1.0.3 | 2026-12-02 | **G2 (GATE-115, CR-54, D-159; Brian Prascher, G2 at `chess-ama`, 2026-12-02, relayed (`chess-a0r.3.125`); applied under `chess-a0r.3.114.2`, baseline B16).** §3.11.5: `RespondDraw` rule and reason cells, note (d4); replay rule rejecting a c-c `DrawOffer`; UT-DOM-131 and UT-DOM-132 (planned) and their trace. IFP-DOM-1 unchanged (signatures, types and reason set). The design delta was independently reviewed (CR54-IR-01); **this applied text was not yet reviewed**. No test was run for it, and the code at `b01458c` does not conform (finding `chess-a0r.3.12.32`) |

---

## 1 Introduction

### 1.1 Purpose

`chess-domain` is the **pure decision core** of the application. It decides what each mode and state allows (`Policy`), what happens to a game when a move, offer, pause, suspend, resignation or flag arrives (`Game`), how clocks run (`Clock`), how ratings change (`EloCalc`), which computer Players exist (`RosterGen`), which opening a game is in (`EcoTable`), how an analysis branch is kept (`VariationTree`), how the board is drawn for a terminal (`BoardGrid`) and how finished games add up (stats aggregation). It does no I/O: time and randomness come in through traits, persistence is somebody else's job, and every function is deterministic. This is architecture principle 2 (functional core, imperative shell) and what makes the unit-test levels of test-strategy feasible `[OBS architecture.md:99, 355]`.

### 1.2 Scope

In scope (architecture §3.3 row `chess-domain`, §4.3, §4.4, §4.6, §7.2 notes) `[OBS architecture.md:355]`: the game state machine; `Policy` as one table; `Clock`; Elo calculator with K 40 to 32, no clamp and the unrated cases; class bands; seeded roster and personality generator; variation tree; stats aggregation; ECO classification of a move sequence; the terminal-independent `BoardGrid` renderer (built by `BoardGrid::from_fen`, TR-1.6); the identity newtypes `GameId` and `PlayerId` (UUID, TR-3); the stored `Personality` (TR-6); the `TimeSource` and `Rng` traits and `error_pick_seed` (TR-12); the counting predicate and arithmetic of statistics (TR-7); the feature-gated wire derives on six value types (TR-11).

Out of scope (owned elsewhere): move legality, SAN, FEN, PGN ([SDD-chess-rules](SDD-chess-rules.md)); the actor, the engine gateway, services and the protocol DTOs ([SDD-chess-app](SDD-chess-app.md)); the journal file format, SQL and transactions ([SDD-chess-store](SDD-chess-store.md)); UCI, `SearchLimits` and the clock-derived search budget ([SDD-chess-engine](SDD-chess-engine.md)); the TUI widgets that map `BoardGrid` to `ratatui` styles and the Elo chart renderers ([SDD-chess-cli](SDD-chess-cli.md)).

### 1.3 Allocation: functions, requirements, decisions

| Kind | IDs | Role of this block |
|---|---|---|
| Functions allocated by name `[OBS functional_decomp.md:90,92,94,133,134,136,138]` | **F-2.2.4** Detect game termination; **F-2.3.1** Decide allowed actions (`Policy`); **F-2.4.1** Run game clocks; **F-4.1** Decide rating eligibility; **F-4.2** Compute Elo update; **F-4.4** Derive computer category label; **F-4.6** Classify opening | Primary |
| Functions supported (allocated to another block, decided or computed here) | F-1.1 (starting ratings from category), F-1.6 (roster generation), F-1.8.3 (view window), F-2.1.1 and F-2.1.2 (setup rules, slot holders), F-2.2.3 (the apply decision), F-2.4.2 (flag result), F-2.4.3 (freeze and restore clocks), F-2.5.1 to F-2.5.5 (takeback, draw offer, resign, pause/step, abort), F-2.6.1, F-2.6.2, F-2.6.4, F-2.6.5, F-2.6.6 (suspend, resume by replay, void, finalise inputs, per-game data), F-3.3 (policy check for the gateway), F-4.5 (aggregation), F-5.2 and F-5.3 (what-if tree), F-7.1.1 and F-7.3.1 (board grid and stats inputs for the CLI) | Supporting |
| Requirements, primary | PLY-5, RULE-2, RULE-3, RULE-4, ELO-1, ELO-2, PLY-4 (category label, roster), ENG-2 (parameter generation), ANA-2 (variation tree, co-primary with `AnalysisService`), CLI-2 (board orientation and labels; rendering by `chess-cli` is the other half), UI-3 (CLI styles) `[OBS architecture.md:1528,1534-1536,1548-1549,1527,1542,1556,1559,1552]` | |
| Requirements, supporting | PLY-1, PLY-2, PLY-7, GAME-1, GAME-2, GAME-3, GAME-4, RULE-1, RULE-5, RULE-8, ENG-4, ENG-5, ANA-1, DAT-3 (time accounting, ECO), UI-2, UI-5, CLI-1, NFR-2, NFR-3 | |
| Decisions | D-13 (actor owns the `Game`), D-14, D-15, D-20, D-26, D-27, D-28, D-30, D-33, D-34, D-35, D-37 (information only); D-38 (`BoardGrid::from_fen`), D-40 (UUID ids), D-41 (journal contract), D-43 (`Personality`), D-44 (statistics), D-46 (roster and pinned range), D-47 (`uuid`), D-50 (wire derives); **Amendment 8:** D-63 (time totals), D-64 (`StartPosition`, custom start), D-65 (terminal re-check on resume), D-67 (voided after ended), D-68 (`Date` rule), D-69, D-70 (SF-15 reason codes, SF-21 `Suspend.cause`, SF-22), D-72 (SAN policy), D-75 (ECO lookup lives in `chess-rules`), D-76 (`proptest`, no fuzzer) | |
| Risks | R-2, R-7, R-15, R-17, R-18, R-20 | |

### 1.4 Definitions

| Term | Meaning |
|---|---|
| Fact | A domain event that is also one journal record kind (section 3.11.1). The `Game` is the fold of its facts |
| `decide` / `evolve` | The two halves of a transition: `decide` checks the command and produces facts; `evolve` applies one fact |
| Stamp | `{ mono: MonoMs, wall: WallMs }`, one reading of the injected `TimeSource` |
| Seat | A Player on one side: `{ player: PlayerId, kind: Human or Computer }`; `PlayerId` is a UUID newtype (TR-3) |
| `GameId`, `PlayerId` | UUID newtypes defined in this crate (TR-3, D-40). Integer row keys of the store never appear here |
| `GameCommand` | The input of `Game::decide` (renamed from `Command`, TR-11), distinct from `protocol::Command` |
| Slot holder | A Player that occupies an `UNFINISHED_SLOT` in a game (D-27) |
| Track | The rating scale of a game: `Strict` or `Training` (D-28) |
| h–h, h–c, c–c | Matchups: human–human, human–computer, computer–computer |

### 1.5 Conventions

Rust edition 2024, `rust-version = "1.99"` `[OBS architecture.md:373]`. Crate attributes: `#![forbid(unsafe_code)]`; compiler and `clippy` warnings are errors; `unwrap`, `expect`, `panic!`, unchecked indexing, arithmetic that can overflow and narrowing `as` casts are denied outside tests unless a written reason is attached (SWE-001 §6, CERT-informed; **no CERT conformance claim**). Time is `u64` milliseconds. Local ID prefixes are written `PREFIX-nnn` (XC-30): `FIND-DOM-nnn`, `OQ-DOM-nnn`, `ASM-DOM-nnn`, `ADR-REQ-DOM-nnn`, `RSK-DOM-nnn`, `FM-DOM-nnn`, `DR-DOM-nnn`. A finding that a ruling settled is marked RESOLVED with the ruling id and is kept, not deleted.

---

## 2 Design overview

### 2.1 Viewpoints included and omitted

| # | Viewpoint | Included | Where |
|---|---|---|---|
| 1 | Context | yes | 3.1 |
| 2 | Composition | yes | 3.2 |
| 3 | Logical | yes | 3.3 (key types only) |
| 4 | Dependency | yes | 3.4 |
| 5 | Information | yes, reduced | 3.5. The crate stores nothing. It defines value shapes that other blocks persist |
| 6 | Patterns use | yes | 3.6 |
| 7 | Interface | yes | 3.7 (cards `IFP-DOM-n`, `IFR-DOM-n`) |
| 8 | Structure | folded into 3.2 and 3.8 | Module layering is short enough to share a section |
| 9 | Interaction | yes | 3.9 |
| 10 | State dynamics | yes | 3.10 (the §4.3 state machine as implemented) |
| 11 | Algorithm | yes | 3.11 |
| 12 | Resource | yes | 3.12 |

### 2.2 Design constraints taken from upstream

| Constraint | Source | Effect |
|---|---|---|
| Pure: data in, data out; `TimeSource` and `Rng` injected | Principle 2; §5.7 row `TimeSource, Rng` `[OBS architecture.md:99,839]` | No `std::time`, `rand`, `std::fs`, `std::env` in the crate. The traits are defined here; implementations are in `chess-app` (TR-12) |
| No edge to or from `chess-engine` | §3.2 as amended, D-43 | The engine receives an `EnginePersonality` (converted in `chess-app`) and a plain `u64` seed; this crate never names an engine type |
| The actor owns the `Game` and applies a command to a **copy**, journals it, then swaps in the new state | §4.8 "Ordering and durability" `[OBS architecture.md:636]` | `Game` methods take `&self` and return a new `Game` plus facts |
| `Policy::check(action, &GameContext) -> Result<(), Denied>` is the single source of truth, table-tested | §4.4 `[OBS architecture.md:561]` | DD-DOM-004 |
| Every `GameSnapshot` carries `allowed_actions` computed from the table | §4.4 `[OBS architecture.md:585]` | `allowed_actions()` and `Game::view` |
| The journal wins; replay must be idempotent | §7.6, R-15 | One reducer for live and replay (DD-DOM-010) |
| Ratings are whole integers; update `R + round(K(S − E))`, half away from zero, `f64` | ELO-1, §7.2 `[OBS requirements.md:664-666]` | DD-DOM-011 |
| Coverage at least 90 % line for rules, Elo, clock, policy and parser modules; mutation testing on Elo and Policy | test-strategy "Quality gates" | Section 7 |

---

## 3 Viewpoint sections

### 3.1 Context viewpoint

**Concern:** who calls this crate and what it needs from outside.

```mermaid
flowchart LR
    session["chess-app<br/>GameSession actor"]
    setupsvc["chess-app<br/>GameSetupService"]
    playersvc["chess-app<br/>PlayerService"]
    gateway["chess-app<br/>EngineGateway"]
    statssvc["chess-app<br/>StatsService"]
    store["chess-store<br/>finalize transaction, journal"]
    cli["chess-cli<br/>TuiApp, PlainRunner"]
    facade["chess-app<br/>curated pub use list"]
    domain["chess-domain<br/>(pure)"]
    rules["chess-rules<br/>(pure)"]
    time["TimeSource<br/>(system or fake)"]
    rng["Rng<br/>(seeded)"]

    session --> domain
    setupsvc --> domain
    playersvc --> domain
    gateway --> domain
    statssvc --> domain
    store --> domain
    cli -. "BoardGrid through the curated re-exports, no edge" .-> facade
    facade --> domain
    domain --> rules
    time -. "injected by the caller" .-> domain
    rng -. "injected by the caller" .-> domain
```

Solid arrows into `chess-domain` are edges of §3.2 as amended (`app -> domain`, `store -> domain`, `domain -> rules`). The CLI renders `BoardGrid` through the curated `pub use` list of `chess-app` (§5.7 row `BoardGrid` renderer, D-38); it has no edge to this crate (FIND-DOM-006 (i) RESOLVED, TR-1). `chess-engine` has no edge to or from this crate.

### 3.2 Composition viewpoint

**Concern:** the parts and what each is for.

| Module | Design entities | Purpose |
|---|---|---|
| `types` | DD-DOM-001 | `GameId`, `PlayerId` (UUID newtypes), `Side`-based enums, `Mode`, `Matchup`, `PlayerKind`, `Category`, `Track`, `GameResult`, `Outcome`, `EndReason`, time newtypes |
| `edge` | DD-DOM-002 | `TimeSource`, `Rng` traits, `SplitMix64`, `error_pick_seed`, fakes (feature `test-support`) |
| `clock` | DD-DOM-003 | `Clock`, `ClockSpec`, `ClockSync` |
| `policy` | DD-DOM-004, 005 | `Policy`, `Action`, `GameContext`, `Denied`, setup validation, slot holders, colour assignment |
| `game` | DD-DOM-006 to 010 | `Game`, `GameState`, `Fact`, `decide`/`evolve`, termination, in-play rules, replay |
| `elo` | DD-DOM-011, 012 | `EloCalc`, `Category` bands, rating eligibility |
| `roster` | DD-DOM-013, 014, 020 | `RosterGen`, `UciEloRange`, `Personality`, name generator |
| `eco` | DD-DOM-015 | `EcoTable` (deepest named position) |
| `variation` | DD-DOM-016 | `VariationTree` |
| `board_grid` | DD-DOM-017 | `BoardGrid::from_fen`, `BoardView`, `BoardStyle`, `Orientation`, text rendering |
| `stats` | DD-DOM-018 | Counting predicate, aggregation, rating series, history check |
| `error` | DD-DOM-019 | `thiserror` enums |

```mermaid
flowchart TB
    subgraph crate["chess-domain"]
        types["types"]
        edge["edge: TimeSource, Rng"]
        clock["clock"]
        policy["policy"]
        game["game: Game, Fact, replay"]
        elo["elo"]
        roster["roster"]
        eco["eco"]
        variation["variation"]
        grid["board_grid"]
        stats["stats"]
    end
    rules["chess-rules"]
    clock --> types
    policy --> types
    game --> clock
    game --> policy
    game --> eco
    game --> types
    elo --> types
    roster --> edge
    roster --> elo
    stats --> elo
    stats --> types
    variation --> rules
    grid --> rules
    game --> rules
    eco --> rules
```

### 3.3 Logical viewpoint

**Concern:** the static types a consumer sees (key types only).

```mermaid
classDiagram
    class Game {
      +setup GameSetup
      +state GameState
      +position Position
      +plies Vec_PlyRecord
      +clock Clock
      +decide(GameCommand, stamp) Step
      +evolve(fact) Game
      +view(stamp) GameView
    }
    class GameSetup {
      +game_id GameId
      +matchup Matchup
      +mode Mode
      +white Seat
      +black Seat
      +start StartPosition
      +clock Option_ClockSpec
    }
    class StartPosition {
      Standard
      Custom_Fen
      +from_fen(Fen) StartPosition
      +is_custom() bool
    }
    class Clock {
      +spec Option_ClockSpec
      +remaining_ms two_sides
      +running Option_Running
      +flag_deadline() Option_Deadline
    }
    class Policy {
      +check(Action, GameContext) Result
      +allowed_actions(GameContext) Vec_ActionKind
      +check_setup(GameSetup) Result
      +slot_holders(GameSetup) Vec_Slot
      +check_player_action(PlayerAction, PlayerContext) Result
    }
    class GameContext
    class Fact
    class Outcome {
      +result GameResult
      +reason EndReason
    }
    class EloCalc {
      +settle(white, black, result) Settlement
    }
    class RosterGen
    class EcoTable
    class VariationTree
    class BoardGrid
    Game --> GameSetup
    GameSetup --> StartPosition
    Game --> Clock
    Game --> Fact
    Game --> Outcome
    Game ..> Policy : every command is checked
    Policy --> GameContext
    Game ..> EcoTable
    Game ..> EloCalc : rating_track only
```

`Settlement`, `PlyRecord`, `Personality`, `PlayerStats` and `BoardStyle` are described in section 4.

### 3.4 Dependency viewpoint

**Concern:** what the crate depends on and who depends on it.

| Direction | Item | Allowed by §3.2 | Note |
|---|---|---|---|
| out | `chess-rules` | yes `[OBS architecture.md:316]` | `Position`, `Move`, `Fen`, `PositionKey`, `PgnNode`, `Termination`. Re-exports nothing (TR-1.3) |
| out | `serde` 1.0.229 (derive) | admitted in §3.4 (D-47, review row D-3) | `GameSetup`, `Fact`, `Outcome`, `Personality`, `ClockSpec` are received in protocol commands. **They are not written to the journal in this form:** the journal uses the store's own DTOs, and `JournalCodec` in `chess-app` converts between `Fact` and the record (TR-4, D-41). Use `deny_unknown_fields` on externally supplied shapes (SWE-001 §6 row SEC/SER) |
| out (optional) | `ts-rs`, feature `ts` (version in the §3.4 baseline), enabled by `chess-app` | D-50 | Derives the TypeScript type for exactly `GameSetup`, `Mode`, `Matchup`, `ClockSpec`, `Category` and `Preferences`. A derive macro adds no I/O, so the crate stays pure. No exposed `i64` or `u64` field can exceed 2^53 (timestamps in milliseconds are fine). `Preferences` has no definition in this SDD yet (OQ-DOM-004: ownership is the domain's by D-50; the field list is open) |
| out | **`uuid` with the `v5` feature** | admitted (D-47, review row D-5); looked up on 2026-11-04: `uuid` 1.29.0 with feature `v5` (`serde` per lookup F8), see [dependency-lookup-step1.md](../engineering/dependency-lookup-step1.md) F8, P1 and architecture §3.4 `[OBS lookup file; the registry result itself is not re-run here]` | `GameId(Uuid)`, `PlayerId(Uuid)` and the UUIDv5 roster identities (D-34, D-46). FIND-DOM-003 RESOLVED |
| out | `thiserror` 2.0.21 | yes, architecture §8; looked up with the step-1 crates (lookup P2) | |
| in | `chess-app` (`GameSession`, `GameSetupService`, `PlayerService`, `EngineGateway`, `StatsService`, `JournalCodec`), `chess-store` (finalize, journal replay) | yes | |
| in (none) | `chess-cli` (`BoardGrid`) | no edge, by rule (TR-1.1) | Reached through the curated `chess-app` re-exports: `BoardGrid`, `BoardStyle`, `BoardView`, `Cell`, `Shade`, `Highlight`, `Orientation` (3.8) |
| none | `chess-engine` | no edge in either direction (D-43, TR-12) | FIND-DOM-005 RESOLVED |

`chess-engine` has no edge to `chess-domain` `[OBS architecture.md:314]`, so it cannot use the `Rng` trait defined here. The error pick receives a plain `u64` seed computed by `error_pick_seed` (3.7, IFP-DOM-10), and the engine keeps its own `SplitMix64` copy with shared test vectors (FF-8). No `tokio`, `rusqlite`, `tracing`, `rand` or clock crate may appear in this crate's dependency tree. A CI `cargo tree -e normal,build -p chess-domain` assertion checks it `[UNV: not written]`. The edge kinds matter: with `proptest` as a dev-dependency, plain `cargo tree` shows `rand` 0.10.3, while `-e normal,build` shows no `rand` `[RAN dependency-lookup-step1.md E11]` (architecture §11.4.10 item F6). `proptest` is a dev-dependency only (D-76).

### 3.5 Information viewpoint

**Concern:** what data shapes this crate defines for others to persist, and how they map to the data model.

The crate owns no table. It defines the in-memory and wire shapes below. Column names are from §7.2 `[OBS architecture.md:1100-1200]`.

| Domain shape | Persisted as | Stable text / encoding defined here |
|---|---|---|
| `GameSetup` | `GAME` header columns (`matchup`, `mode`, `custom_start`, `start_fen` (NULL exactly for `StartPosition::Standard`, D-64), `clock_spec`; the store writes its internal integer row keys for the two Players) and the journal `Start` record, which carries `white_uuid` and `black_uuid`; `GameSetup` converts to it by field copy (TR-3) | `Matchup`: `hh`, `hc`, `cc`; `Mode`: `training`, `strict`; `clock_spec`: `<base>+<inc>` in whole seconds, decimal, no sign, no spaces, no leading zeros (`0` alone is allowed), `null` when untimed (SF-11); `ClockSpec::to_spec_text` and `from_spec_text` are the only converters and reject other forms |
| `GameId`, `PlayerId` | journal, protocol, export | UUID text; the store's integer row keys never cross its API (D-40) |
| `GameStatus` | `GAME.status` | `in_progress`, `completed`, `aborted`, `voided`, `imported` (the last is store-only) |
| `GameResult` | `GAME.result` | `1-0`, `0-1`, `1/2-1/2`; null for aborted and voided |
| `EndReason` | `GAME.termination` | see the table below (SE interpretation Q-SE-5, confirmed; FIND-DOM-007 RESOLVED) |
| `Fact` | exactly one journal record kind each (§7.6, D-41), converted by `JournalCodec` in `chess-app` | Journal framing and CRC belong to the store; the domain fixes the fields and the 1:1 table (3.11.1) |
| `Clock` checkpoint | `GAME.white_clock_ms`, `GAME.black_clock_ms`, journal `Clock` | whole milliseconds, remaining time |
| `PlyRecord` | `MOVE` row | `san`, `uci`, `fen_after`, `think_ms`, clock columns, `played_at` |
| `Rating`, `Track`, `Category` | `PLAYER.strict_elo`, `training_elo`, `*_rated_games`, `RATING_HISTORY` | whole `i32`; `track`: `strict`, `training`; category names Beginner, Novice, Intermediate, Master, Grand Master |
| `Personality` | `COMPUTER_PROFILE` | `error_permille: u16`, stored as `INTEGER`; the UNIQUE index compares integers, never floats (TR-6, D-43; FIND-DOM-012 RESOLVED) |
| `EcoMatch` | `GAME.eco`, `GAME.opening_name` | code and name strings from the table; none while a game has reached no named position, for any start (DAT-3, CR-9.11) |

`EndReason` strings (confirmed as SE interpretation Q-SE-5, CR-9.2; they travel in `games.json` and are part of format version 1, to be frozen before the first release; the upstream names only "voided by reset", "voided: unreadable", "resignation", "aborted" and "draw agreed" `[OBS architecture.md:1115, requirements.md:601,433]`):

| `EndReason` | `GAME.termination` | PGN `Termination` (via `pgn_termination()`) | Journal `GameEnd.reason` code (SF-15) |
|---|---|---|---|
| `Checkmate` | `checkmate` | `normal` | `checkmate` |
| `Stalemate` | `stalemate` | `normal` | `stalemate` |
| `InsufficientMaterial` | `insufficient material` | `normal` | `insufficient_material` |
| `ThreefoldRepetition` | `threefold repetition` | `normal` | `threefold_repetition` |
| `FiftyMoveRule` | `fifty-move rule` | `normal` | `fifty_move_rule` |
| `TimeForfeit` (loss on the clock) | `time forfeit` | `time forfeit` | `time_forfeit` |
| `TimeoutOpponentCannotMate` (draw on the clock) | `time forfeit, opponent cannot mate` | `normal` | `timeout_opponent_cannot_mate` |
| `Resignation` | `resignation` | `normal` | `resignation` |
| `DrawAgreed` | `draw agreed` | `normal` | `draw_agreed` |
| `Aborted` | `aborted` | `abandoned` | not a `GameEnd` reason: the `Abort` record carries none |
| `VoidedByReset` | `voided by reset` | `abandoned` | not a `GameEnd` reason: `Voided.reason` = `reset` (SF-10) |
| `VoidedUnreadable` | `voided: unreadable` | `abandoned` | not a `GameEnd` reason: `Voided.reason` = `unreadable` (SF-10) |
| (unfinished) | null | none | none |

**Journal codes (Amd 8, SF-15; decided by Brian, 2026-11-04).** The codes in the last column are the only spellings in the journal; `EndReason::journal_code()` and `from_journal_code()` map them 1:1 to the variants, an unknown code is an error, and the codec in `chess-app` converts between a code and the unchanged `GAME.termination` string above (Q-SE-5, OQ-18). A journal string is not changed when a display string is reworded. The `VoidReason` journal strings are `reset` and `unreadable` (SF-10); an unknown value is a decode error (`VoidReason::journal_code()`).

### 3.6 Patterns-use viewpoint

| Pattern | Where | Why | Misuse tell |
|---|---|---|---|
| Event sourcing with one reducer | `Game::decide` produces facts, `Game::evolve` applies one fact; live play and journal replay both call `evolve` | RULE-5 and R-15: a replayed game must equal the live game; replay must be idempotent | A second code path that changes `Game` without a fact |
| Decision table | `Policy` | One source of truth for "what is allowed"; table-driven tests over the product (§4.4) | An `if mode == Strict` outside `policy` |
| State pattern as an enum | `GameState` | The set of states is closed and mirrors §4.3 | A boolean flag that duplicates a state |
| Value objects, copy on command | `Game: Clone`, methods take `&self` | §4.8: apply to a copy, journal, then swap | Mutating methods on a shared `Game` |
| Dependency injection of edges | `TimeSource`, `Rng` traits, `Stamp` arguments | Determinism, fake time in tests (test-strategy "Determinism") | `Instant::now()` in a domain function |
| Seeded deterministic stream | `RosterGen` over `SplitMix64` | Same seed, same roster, forever (PLY-4, ENG-2) | `rand::thread_rng()` anywhere |
| Arena with stable ids | `VariationTree` | Cheap branch, delete and navigation without borrow cycles | `Rc<RefCell<..>>` nodes |
| Newtype for validated data | `GameId`, `PlayerId`, `Rating`, `RosterSeed`, `MoveDelay`, `ClockSpec` | Illegal values unrepresentable | A raw `i32` rating passed around |

### 3.7 Interface viewpoint

**Concern:** what the crate provides to its callers, what it needs, parameters, units and errors. Provided cards implement the §5.7 rows `TimeSource, Rng` and `BoardGrid` renderer, and the §4.3/§4.4 behaviour `[OBS architecture.md:839,843]`. Rust signatures are sketches `[UNV]`.

#### IFP-DOM-1 Policy (F-2.3.1, PLY-5)

| Operation | Parameters | Returns | Errors |
|---|---|---|---|
| `Policy::check(Action, &GameContext)` | an action with payload (`Resign{side}`, `OfferDraw{by}`, `MakeMove{by, actor}`, ...), the context | `Result<(), Denied>` | `Denied { reason: DeniedReason }` |
| `Policy::allowed_actions(&GameContext)` | context | `Vec<ActionKind>` in fixed declaration order (stable snapshots) | none |
| `Policy::check_setup(&GameSetup)` | setup | `Result<(), SetupError>` | `SetupError { field, reason }` |
| `Policy::slot_holders(&GameSetup)` | setup | `Vec<(PlayerId, Mode)>` per D-27 | none |
| `Policy::check_player_action(PlayerAction, &PlayerContext)` | `Rename`, `Archive`, `Reset`, `UseAsSide`; kind, active flag, archived flag | `Result<(), Denied>` | `computer_player`, `active_player`, `archived_player` (FIND-DOM-008 RESOLVED) |
| `assign_colors(ColorChoice, &mut dyn Rng)` | White, Black or Random | which seat plays White | none |

`DeniedReason` strings (snake case, additive per §5.5 "new codes may be added"): `strict_mode`, `training_untimed`, `not_human_turn`, `state_not_allowed`, `game_over`, `voided`, `draw_not_own_turn`, `draw_engine_busy`, `draw_offer_pending`, `draw_repeat_blocked`, `draw_not_available`, `computer_player`, `active_player`, `archived_player`. The five `draw_*`, `computer_player`, `active_player`, `archived_player` (additive, architecture §4.4 and §5.5, AMD-14) and `voided` come from the catalogue; the others are internal. *1.0.2 (D-98):* `training_untimed` as a **`DeniedReason`** is no longer produced by `Policy::check` (a clock is checked only by `check_setup`, whose `SetupReason::TrainingUntimed` is unchanged); the enum variant stays, and retiring it is a protocol change (G2) left for Brian. The triage proposal `game_open` is **not** added: archiving a Player with an unfinished game already has its own code, `PlayerHasUnfinishedGames`, raised by the app from the store.

**Ownership (XC-17, AMD-14, Q-SE-3).** `Policy::slot_holders` and `Policy::check_player_action` are the only implementations; `chess-app` calls them and maps the result, and keeps no second slot table. The app's gateway actions `ComputerMove` and `ComputerDrawDecision` are not domain actions: they map to `MakeMove{actor: Engine}` and `RespondDraw{by, actor: Engine}`. The `WhatIf` precondition is the domain's (3.11.5): Training in progress **with a human to move**, or any finished game. `GameSetupService` calls `check_player_action(UseAsSide)` for each seat, because another front-end can archive a Player between listing and starting.

#### IFP-DOM-2 Game

| Operation | Parameters | Returns | Errors |
|---|---|---|---|
| `Game::new(GameSetup, Stamp)` | validated at the call | `Step` (state `AwaitingMove`, fact `Start`) | `SetupError` |
| `Game::decide(GameCommand, Stamp)` | one of `Move{mv, expected_ply, actor}`, `Takeback`, `OfferDraw{by}`, `RespondDraw{accept}`, `DropDrawOffer`, `Resign{side}`, `Flag`, `Pause`, `PlayResume`, `Step`, `Suspend{cause}` (`cause: SuspendCause` = `Detach`, `Shutdown` or `Recovered`; SF-21), `SuspendResume`, `Abort`, `Void{reason, reset_player}` *(1.0.1: as built; the reset Player is carried into `Fact::Voided`)*, `ResolveTerminal` (D-65: emits the `Ended` fact for a replayed position that is already terminal; rejected with `state_not_allowed` if the position is not terminal), `EngineStarted`, `EngineFailed`, `EngineRetry`, `Checkpoint`, `MarkFinalized` | `Step { game: Game, facts: Vec<Fact>, ended: Option<Outcome> }` | `GameError` (section 5) |
| `Game::evolve(Fact)` | one fact | `Result<Game, ReplayError>` | `ReplayError` |
| `Game::replay(impl IntoIterator<Item = ReplayItem>)` | `ReplayItem { fact: Fact, check: Option<MoveCheck> }` in journal order; `MoveCheck { san, fen_after }` is the record's `san` and `fen_after`, supplied by the codec for a `Move` only (D-79: `ReplayItem` and `MoveCheck { san: String, fen_after: String }` are public types of this crate; `check` is `Some` only for a `Move` item built from a journal record by `JournalCodec::record_to_replay_item` and `None` for every other fact and for items built by tests or imports; `Fact` is unchanged; the comparison serves D-72) | `ReplayOutcome { game: Option<Game>, applied: usize, interrupted: bool, terminal: Option<Outcome>, warnings: Vec<ReplayWarning>, error: Option<ReplayError> }`; `interrupted` is true when the facts end in a non-terminal state that is not `Suspended` (a crash or kill, 3.9.2) **and the replayed position is not terminal**; `terminal` is `Some(outcome)` when the last position is checkmate, stalemate, a dead position, threefold or the fifty-move draw but no `Ended` fact followed (D-65, 3.11.1); `warnings` holds `ReplayWarning::SanMismatch { ply, recorded, computed }` and `ReplayWarning::DrawDroppedBy { recorded, pending }` (D-72, SF-22) | never panics |
| `Game::view(Stamp)` | | `GameView { state, ply, turn, plies, clocks: ClockSync, allowed_actions, outcome, eco }` | none |
| `Game::journal_eq(&Game)` *(1.0.1)* | another `Game` | `bool`: equality in every journaled field (3.11.1). Used by the replay property tests; `chess-app` does not need it | none |

`GameCommand` is the renamed `Command` (TR-11, D-50): `protocol::Command` in `chess-app` is a different type. `Fact` and `Outcome` (domain), `Event` (protocol) and `JournalRecord` (store) are four distinct vocabularies.

Units: milliseconds (`u64`), plies (`u32`). `ClockSync = { white_ms, black_ms, running_side: Option<Side>, as_of: WallMs }` `[OBS architecture.md:602]` (section 4.3; the earlier cite of line 477 was a dependency-table row, FND-RR2-03).

#### IFP-DOM-3 Clock

`Clock::new(Option<ClockSpec>)`, `start(side, now)`, `stop(now)`, `after_move(mover, now) -> MoveTiming { think_ms, remaining_after }`, `remaining(side, now)`, `flag_deadline(now) -> Option<(Side, MonoMs)>`, `sync(now, wall) -> ClockSync`, `checkpoint(now) -> ClockValues`, `restore(ClockValues)`. All arithmetic saturates at zero; no operation panics. `ClockSpec::from_minutes_plus_seconds(minutes, seconds)` builds a spec from the preset and CLI shorthand (`5+0` is five minutes plus zero seconds of increment, SE answer Q-SE-25, confirmed); `ClockSpec::from_seconds(base, increment)` builds it from a PGN `TimeControl` value (seconds). Both validate against the limits of 3.11.6. The app uses this `Clock` and its flag-on-zero rule and keeps no clock struct of its own (XC-23). The GUI and TUI custom clock ask for minutes and seconds explicitly rather than reuse the `+` shorthand.

#### IFP-DOM-4 EloCalc (F-4.1, F-4.2, F-4.4)

| Operation | Parameters | Returns | Errors |
|---|---|---|---|
| `expected_score(ra: i32, rb: i32)` | integer ratings | `f64` in (0, 1) | none |
| `k_factor(rated_games_on_track_before: u32)` | counter before this game | `i32`: 40 if fewer than 30, else 32 | none |
| `settle(white: RatedSide, black: RatedSide, result: GameResult)` | rating and counter of each side on the game's track | `Settlement { white: SideUpdate, black: SideUpdate }` with `before`, `after`, `delta`, `k`, `counter_after` | `EloError::RatingOverflow` |
| `rating_track(&GameFacts)` | status, mode, self-play, custom start | `Rated(Track)` or `Unrated(reason)` | none |
| `Category::from_rating(i32)`, `Category::baseline()` | | band, or baseline 400, 600, 1200, 2200, 2500 | none |

Called by the finalize transaction on the store thread (architecture §5.4: `DB->>P: EloCalc(current ratings, K, rated flag)` `[OBS architecture.md:770]`), which is why `chess-store` depends on `chess-domain`.

#### IFP-DOM-5 RosterGen (PLY-4, ENG-2)

| Operation | Parameters | Returns | Errors |
|---|---|---|---|
| `RosterGen::new(RosterSeed, UciEloRange)` | seed; the pinned `UCI_Elo` range as a plain value `UciEloRange { min, max }`, passed by `chess-app` from `chess_engine::PINNED_UCI_ELO_RANGE` | generator | none |
| `default_roster()` | | 25 `ComputerPlayerSpec`, 5 per category, indices 0 to 24 | `RosterError` |
| `generate(category, first_k: u32, count: u8, taken: &dyn Fn(&str) -> bool)` | count 1 to 25; `first_k` from `first_k_after` over the stored indexes (3.11.8) | `Vec<ComputerPlayerSpec>` | `CountOutOfRange`, `ParameterSpaceExhausted` |
| `first_k_after(category, stored: &[u32])` | every stored `roster_index` of every class, as the store returns them (`StoreApi::roster_indexes() -> Vec<u32>`, architecture §4.6, D-46) | `u32`, the first free *k* of the category: 0 when no stored index belongs to the category, otherwise one more than the largest *k* among the stored indices of the category (`5*k + c` belongs to class ordinal `c`) | none |

`ComputerPlayerSpec { uuid, roster_seed, roster_index, category, name, personality, strict_elo_start, training_elo_start }`. The range is passed as data. This crate does not read the engine and does not name the engine constant; the roster is therefore independent of the binary found at run time (TR-9, D-46). **No numeric range is written in this document**: it is unknown until the Stockfish 19 build is run (ASM-3) `[UNV]`.

#### IFP-DOM-6 EcoTable (F-4.6, DAT-3)

`EcoTable::observe(current: Option<EcoMatch>, key: &PositionKey, ply: u32) -> Option<EcoMatch>`; `EcoTable::classify(keys: &[PositionKey]) -> Option<EcoMatch>` (full recompute; **`keys[0]` is the start position, ply 0**, so the start of a custom start is looked up too, 3.11.9); `normalize_eco_tag(tag: &str) -> Option<EcoCode>`; `classify_import(tag: Option<&str>, classified: Option<EcoMatch>) -> EcoImportOutcome`; `resolve(&EcoImportOutcome, Option<EcoChoice>) -> Result<EcoFields, EcoUnanswered>` with `EcoChoice` = `KeepPgn | KeepTable` and `EcoFields { code: Option<String>, name: Option<String> }`. These are the only ECO import names; the earlier `eco_for_import` is retired (FIND-JR3-007).

**Timing (XC-14).** `Game` observes the ECO match at ply 0 (`Game::new`) and after every move of **every** game, whatever its start, and recomputes after a takeback (the recompute includes ply 0); the app reads `Game::view().eco` at finalize and does not classify again. *CR-9.11 (user ruling 2026-10-31):* the earlier "standard start only" restriction is removed. A custom start that is itself a named position, or later reaches one, is classified by it (code and name from the table; user ruling 2026-11-01 on ply 0), and a FEN equal to the standard start position is a standard start for ECO. ECO classification therefore does not read `custom_start`. (The `custom_start` flag still decides rating and statistics eligibility; this edit does not change that.) A custom start that is not and never reaches a named position has no code and no name. **Import classification (CR-9.8, CR-9.11, CR-9.12, CR-9.13; architecture §5.8, D-59 ACCEPTED).** `normalize_eco_tag`, `classify_import` and `resolve` (signatures in the line above; there is no `custom_start` parameter: classification is by position for every start) are pure. `classified` is `EcoTable::classify` over the keys of the imported game, and `EcoImportOutcome` is one of:

| Variant | Meaning | Stored by `resolve` (no choice needed unless stated) |
|---|---|---|
| `Agree{code, name}` | the normalised tag equals the table's code | the code (equal in both) and the table's name |
| `Mismatch{tag_code, table: EcoMatch}` | both exist and the codes differ (`tag_code` is the normalised code) | **needs a choice** (below) |
| `TagOnly{tag_code}` | a well-formed tag, and the table finds nothing for the game | the normalised code, empty name (CR-9.8, DAT-3) |
| `TableOnly{table: EcoMatch}` | no tag **or a malformed tag**, the table finds a match | code and name from the table |
| `Neither` | no tag or a malformed tag, and no match | no code, no name |

`resolve(outcome: &EcoImportOutcome, choice: Option<EcoChoice>) -> Result<EcoFields, EcoUnanswered>` with `EcoChoice` = `KeepPgn` or `KeepTable`. For `Mismatch`: `KeepPgn` gives the normalised tag code and an **empty name** (OQ-ECO-2, decided in D-59 and CR-9.13); `KeepTable` gives the table's code and name and discards the file's code; `None` returns `EcoUnanswered` (the caller must ask; this crate asks nothing and writes nothing). For every other variant `choice` is ignored. `EcoFields { code: Option<String>, name: Option<String> }`. **Tag normalisation (user ruling 2026-11-01; closes OQ-DOM-009 (a) and (b)).** `normalize_eco_tag` trims ASCII whitespace and upper-cases ASCII letters; the result is a code only if it matches `^[A-E][0-9]{2}$` (A00 to E99). **A malformed tag counts as no tag** (so the game is `TableOnly` or `Neither`). The comparison with the table, the `Agree` / `Mismatch` decision and the stored code all use the normalised code, so `c60` and ` C60 ` store `C60`. The domain needs no tag name: `Mismatch` carries codes only (any tag name shown to the player is not a domain concern). The domain never remembers a choice (not remembered in v1, OQ-ECO-3), and the answer never changes the duplicate hash (D-42). `chess-app` builds the interactive flow, the `ImportConflicts` entries and `ResolveImport`; none of that is here.

#### IFP-DOM-7 VariationTree (ANA-2, F-5.2, F-5.3)

`new(root: Position, root_ply: u32)`, `play(at: NodeId, mv: Move) -> Result<NodeId, TreeError>`, `parent`, `first_child`, `children`, `position(node)`, `line_to(node) -> Vec<Move>`, `delete(node)`, `to_pgn_nodes() -> Vec<PgnNode>`, `to_pgn_text() -> String`, `from_pgn_text(root, root_ply, text)`, `saved_line(node, game_plies: u32) -> Result<SavedLine { anchor_ply, text }, TreeError>`.

**Consumer (XC-24).** The tree is kept for the PGN mapping: `ImportExportService` and `AnalysisService` use `to_pgn_nodes`, `to_pgn_text`, `from_pgn_text` and `saved_line` to write saved variations (RULE-6 export, IF-1) and read imported ones (IF-2). The client holds the live tree for the UI (D-11). **One saved line is one stored variation with its anchor ply and the store's `created_at`; no Player is recorded (Q-SE-9, decision 13).** `saved_line` returns `TreeError::AtFinalPosition` when the branch starts after the last ply of the game, because it is then a variation of no move (CR-9.4); the app turns that into a refusal message (NFR-9).

#### IFP-DOM-8 BoardGrid (CLI-1, CLI-2, UI-3) `[OBS architecture.md:843]`

`BoardGrid::from_fen(fen: &str, view: &BoardView, style: BoardStyle, orientation: Orientation) -> Result<BoardGrid, BoardError>` (TR-1.6, D-38) where `BoardView { last_move: Option<String>, rewound: bool }` and `last_move` is **UCI text** (`e2e4`); `Orientation` is `White` or `Black` (the side drawn at the bottom); `BoardStyle` is `Plain`, `Unicode`, `Ansi`, `NoColor`. `from_fen` validates the FEN with `chess_rules::Fen::parse` and the move text with `Move::from_uci`, so **no front-end needs a `Position` or a rules type** (XC-12). `BoardGrid { rows: [[Cell; 8]; 8], top_labels, bottom_labels, left_labels, right_labels }` with `Cell { glyph: char, shade: Shade, highlight: Highlight }`; `render_text(&BoardGrid, &BoardStyle) -> Vec<String>`. The position-based `render(&Position, ...)` stays crate-internal. `Orientation` replaces the rules `Side` in the public signature so that the CLI needs no rules type (OQ-DOM-008).

#### IFP-DOM-9 Stats (UI-2, UI-5, F-4.5)

`aggregate(rows: &[StatsRow], window: Option<WallMs>) -> PlayerStats`; `rating_series(points: &[RatingPoint], track, window) -> Vec<RatingPoint>`; `check_history(points, track) -> Result<(), HistoryError>`; `counts_in_aggregates(&StatsRow) -> bool`. This crate owns the **predicate** (completed, not self-play, not a custom start, inside the reset window) and the **empty-state rule** (CR-4.15). The store returns rows filtered only by structural keys; `aggregate` applies the predicate itself (TR-7, D-44; FIND-DOM-002 RESOLVED). The Elo chart renderer is not here: the domain exports series data only, and the character-cell chart and sparkline belong to `chess-cli` (UR-25, Q-SE-23; FIND-DOM-011 RESOLVED).

#### IFP-DOM-10 Edge traits (§5.7 row `TimeSource, Rng`)

`trait TimeSource: Send + Sync { fn mono(&self) -> MonoMs; fn wall(&self) -> WallMs }` (monotonic for clocks, wall only for timestamps `[OBS architecture.md:839]`); `trait Rng { fn next_u64(&mut self) -> u64; fn below(&mut self, n: u64) -> u64 }`; `SplitMix64` implements `Rng`. The **traits live here and the implementations (system clock, OS random source) live in `chess-app`** (TR-12; architecture §5.7 "edges"). `FakeTimeSource` and `ScriptedRng` live behind feature `test-support`.

`error_pick_seed(game_id: GameId, ply: u32) -> u64` is **one function in this crate** (it owns `SplitMix64` and `GameId`). `chess-app` calls it and passes the value to the engine as `SearchRequest.seed`; `ComputerMove{game, player}` carries no seed: the app builds it at the gateway step and puts it in `SearchRequest.seed` (architecture §4.6, §5.7; FIND-JR-010). `SplitMix64` is also implemented in `chess-engine` (about ten lines, no `engine -> domain` edge). Both copies use the same published constants and the same test-vector file, kept identical in each crate's `tests/` and compared by a CI diff (FF-8). No vector value is written in this document.

#### Required interfaces

| ID | Provider | Used for | Failure handling |
|---|---|---|---|
| IFR-DOM-1 | `chess-rules` ([IFP-RUL-1 to 6](SDD-chess-rules.md)) | positions, SAN, keys, PGN nodes, ECO lookup | `IllegalMove` becomes `GameError::IllegalMove`; a rules error during replay becomes `ReplayError::Illegal` |
| IFR-DOM-2 | the caller's `TimeSource` | `Stamp` values | Not applicable (infallible). A non-monotonic reading is treated as zero elapsed time (saturating subtraction) |
| IFR-DOM-3 | the caller's `Rng` | colour draw, roster stream | Not applicable |

### 3.8 Structure viewpoint (module layering)

Lowest layer first: `types` and `edge`; then `clock`, `elo`; then `policy`; then `eco`, `variation`, `board_grid`; then `game` (uses `clock`, `policy`, `eco`, `rules`); then `roster` (uses `edge`, `elo`) and `stats` (uses `elo`, `types`). No module imports one above it. `lib.rs` is the only place with `pub use`, and it re-exports nothing from `chess-rules` (TR-1.3). The items that front-ends reach through the curated `chess-app` list are `BoardGrid`, `BoardStyle`, `BoardView`, `Cell`, `Shade`, `Highlight` and `Orientation` (TR-1.4); the app SDD owns the list and FF-1 checks it. Nothing in `elo`, `roster`, `stats`, `board_grid` or `variation` imports `game`, so they can be tested and used (by `chess-store` for `elo`) without it.

### 3.9 Interaction viewpoint

#### 3.9.1 Apply a move, including termination, the flag and rejections (F-2.2.3, F-2.2.4, RULE-4)

**Question:** what does `Game` decide for one move command, in which order, and what do the failure paths return?

```mermaid
sequenceDiagram
    autonumber
    participant S as GameSession actor
    participant G as Game (copy)
    participant P as Policy
    participant K as Clock
    participant R as chess-rules Position
    S->>G: decide(Move mv, expected_ply, stamp)
    G->>P: check(MakeMove, context)
    alt denied
        P-->>S: Denied reason
    else allowed
        alt expected_ply differs from live ply
            G-->>S: Err StalePosition with live ply
        else ply current
            G->>K: remaining(mover, now)
            alt timed and remaining is zero
                G-->>S: Step with fact Ended TimeForfeit or draw, move not applied
            else time left
                G->>R: play(mv)
                alt illegal
                    R-->>G: IllegalMove reason
                    G-->>S: Err IllegalMove
                else legal
                    R-->>G: new Position
                    G->>K: after_move(mover, now)
                    K-->>G: think_ms, remaining after, increment added
                    G->>G: termination check in fixed order
                    G-->>S: Step with fact Move, plus fact Ended when terminal
                end
            end
        end
    end
    Note over S,G: The actor journals the facts, then swaps in step.game, then broadcasts
```

#### 3.9.2 Resume by replay (RULE-5, NFR-2, F-2.6.2)

**Question:** how is a game rebuilt from its journal, and what is reported when the journal stops making sense?

```mermaid
sequenceDiagram
    autonumber
    participant SR as SessionRegistry
    participant J as MoveJournal (chess-store)
    participant G as Game
    SR->>J: read records after flock
    J-->>SR: facts in order (torn tail already dropped)
    SR->>G: replay(facts)
    loop each fact
        G->>G: evolve(fact)
        alt fact does not fit the state or the move is illegal
            G-->>SR: ReplayOutcome with applied count and error
        end
    end
    G-->>SR: ReplayOutcome with game, applied equals total, interrupted flag, terminal outcome
    alt terminal position and no Ended fact (D-65)
        SR->>G: decide(ResolveTerminal, stamp)
        G-->>SR: Step with fact Ended, game is finalized, never resumed
    else position not terminal
        opt interrupted: no Suspend record (crash or kill)
            SR->>G: decide(Suspend with cause recovered, stamp)
            G-->>SR: Step with facts Suspend and Clock, DrawDropped first when an offer to a computer was pending
        end
        SR->>G: decide(SuspendResume, stamp)
        G-->>SR: Step with fact SuspendResume, clocks restarted for the side to move
    end
    Note over SR,G: When error is present the registry compares applied moves with the store and raises JournalUnreadable with recovered_moves
```

#### 3.9.3 Finalize ratings on the store thread (F-2.6.5, F-4.1, F-4.2)

**Question:** which domain calls does the finalize transaction make, and who owns the data?

```mermaid
sequenceDiagram
    autonumber
    participant ST as Store thread (chess-store)
    participant D as chess-domain
    ST->>ST: BEGIN IMMEDIATE, re-read both Players ratings and counters
    ST->>D: rating_track(GameFacts)
    alt unrated: self-play, custom start, aborted, voided, imported
        D-->>ST: Unrated with reason
        ST->>ST: write result and times only
    else rated
        D-->>ST: Rated(track)
        ST->>D: settle(white RatedSide, black RatedSide, result)
        D-->>ST: Settlement with before, after, delta, k, counter_after per side
        ST->>ST: write ratings, counters, two RATING_HISTORY rows
    end
    ST->>ST: COMMIT, then return elo_changes to the session
```

### 3.10 State-dynamics viewpoint

**Concern:** behaviour by state: the §4.3 machine as implemented by `GameState`.

```mermaid
stateDiagram-v2
    [*] --> Setup
    Setup --> InProgress: StartGame, Policy.check_setup passed
    state InProgress {
        [*] --> AwaitingMove
        AwaitingMove --> EngineThinking: EngineStarted, side to move is a computer
        EngineThinking --> AwaitingMove: engine move applied
        EngineThinking --> EngineError: EngineFailed
        EngineError --> EngineThinking: EngineRetry
        AwaitingMove --> AwaitingMove: human move applied
        AwaitingMove --> AwaitingMove: Takeback, Training
        EngineThinking --> AwaitingMove: Takeback, Training
        AwaitingMove --> DrawOffered: OfferDraw
        DrawOffered --> AwaitingMove: declined or offer dropped
        AwaitingMove --> Paused: Pause, c-c
        EngineThinking --> Paused: Pause, c-c
        Paused --> EngineThinking: Step
        Paused --> AwaitingMove: PlayResume
    }
    InProgress --> Suspended: Suspend
    Suspended --> InProgress: SuspendResume
    InProgress --> Completed: mate, draw rules, flag, draw agreed, resign
    Suspended --> Completed: Resign
    InProgress --> Aborted: Abort, c-c
    Suspended --> Aborted: Abort, c-c
    InProgress --> Voided: Void
    Suspended --> Voided: Void
    Completed --> Finalized: MarkFinalized after the store commit
    Finalized --> [*]
    Aborted --> [*]
    Voided --> [*]
```

Transition table (every row traces to §4.3 `[OBS architecture.md:481-557]`, §4.4 and D-33):

| # | From | Command (fact) | Guard (Policy reason on failure) | To | Clock effect |
|---|---|---|---|---|---|
| T1 | Setup | `Game::new` (`Start`) | `check_setup` ok, start position not terminal (FIND-DOM-009) | AwaitingMove | If timed, White's clock starts (ASM-DOM-001) |
| T2 | AwaitingMove | `EngineStarted` (none, transient) | side to move is a computer | EngineThinking | running |
| T3 | EngineThinking | `Move` by `Actor::Engine` | ply current, legal | AwaitingMove, or Paused when `stepping` | switch, add increment |
| T4 | EngineThinking | `EngineFailed` (none) | | EngineError | **keeps running** (D-15, ENG-4) |
| T4a | DrawOffered | `EngineFailed` (`DrawDropped`, `cause = EngineFailure`) | *1.0.1:* the offer is to a computer (ENG-4, RULE-2: "an engine failure drops the offer"); in an h–h `DrawOffered` the command is refused and the offer stays | AwaitingMove | restart; no `offer_blocked_for`. The app raises `EngineUnavailable` so the ENG-4 message appears `[INF step1-domain-conditions-evidence.md section 4; SE-CONF-POLICY-1 F-5, draft]`. The diagram above already has the edge `DrawOffered --> AwaitingMove` ("offer dropped") |
| T5 | EngineError | `EngineRetry` (none) | | EngineThinking | running |
| T6 | AwaitingMove | `Move` by `Actor::Human` | human to move, ply current, legal | AwaitingMove | switch, add increment |
| T7 | AwaitingMove or EngineThinking or EngineError | `Takeback` | Training, h–c (`strict_mode`); something to undo (`NothingToTakeBack`) | AwaitingMove | none (Training is untimed) |
| T8 | AwaitingMove | `OfferDraw` (`DrawOffer`, then `Clock`) | the five draw rules (3.11.4) | DrawOffered | **all stop** |
| T9 | DrawOffered | `RespondDraw{accept=false}` (`DrawDeclined`), or `DropDrawOffer` (`DrawDropped`) | | AwaitingMove | restart, same side to move; `offer_blocked_for = offerer` on decline |
| T10 | DrawOffered | `RespondDraw{accept=true}` (`Ended DrawAgreed`) | | Completed | stop |
| T11 | AwaitingMove or EngineThinking | `Pause` (`Pause`, `Clock`) | c–c only (`state_not_allowed`) | Paused | all stop; a search in progress is cancelled by the session |
| T12 | Paused | `Step` | c–c | EngineThinking with `stepping = true` | runs for the one move (ASM-DOM-002) |
| T13 | Paused | `PlayResume` (`PlayResume`) | | AwaitingMove | restart |
| T14 | InProgress | `Suspend{cause}` (`DrawDropped` first when an offer to a computer is pending, then `Suspend{cause}`, `Clock`; SF-21) | `cause` is `Detach` (D-14 detach), `Shutdown` (server stop) or `Recovered` (D-58 crash recovery) | Suspended | stop; resume target recorded when the fact is applied (3.11.4) |
| T15 | Suspended | `SuspendResume` (`SuspendResume`) | state is `Suspended` (no implicit resume, 3.11.1) | the recorded sub-state | restart if it runs |
| T16 | InProgress, Suspended | terminal move, `Flag`, `Resign` (`Ended`) | Resign: human side, not c–c | Completed | stop |
| T17 | InProgress, Suspended | `Abort` (`Aborted`) | c–c only | Aborted | stop |
| T18 | InProgress, Suspended, **and Completed (replay only)** | `Void` (`Voided`) | reason `Reset` needs h–h or h–c; `Unreadable` any. *Amd 8 (D-67 (v), D-69):* a journal can hold `Ended` followed by `Voided` (a `GameEnd` appended in the window before the session saw the committed reset, or a repair); `evolve(Voided)` is accepted from `Completed` when the state is not yet `Finalized`, and the void supersedes the `Ended`. `decide(Void)` is not offered from `Completed`; only replay reaches this row (finding XC-DOM-A8-3) | Voided | stop |
| T19 | Completed | `MarkFinalized` | the store transaction committed | Finalized | none |

`Finalized` is entered only after the store commit (§4.3: "one transaction: result + times + W/L/D, Elo ..."), so the pure crate offers the transition but does not perform the finalisation.

### 3.11 Algorithm viewpoint

#### 3.11.1 Facts, the single reducer, and replay (DD-DOM-010)

`Fact` is the vocabulary of state changes, owned by this crate. **One `Fact` maps to exactly one journal record kind** (architecture §7.6, D-41, TR-4). The format belongs to `chess-store`; the conversion is `JournalCodec` in `chess-app` (`fact_to_record`, `record_to_fact`, the `Start` assembler, and the `GameEnd`, `Abort` and `Voided` assemblers). `fen_after` and `wall_ms` of a journal `Move` come from the post-state and the `Stamp` that `Game::decide` returns, so the domain `Fact::Move` does not change.

**The table below follows architecture §7.6 (addendum A, rulings 1 and 2), which is authoritative over this table (FIND-JR-003, FIND-JR-004, CR-9.10).** Column 3 lists the `Fact` fields; each is written into the record, so no record field that `record_to_fact` needs is missing from the `Fact`. Column 4 lists the payload fields that the codec adds from the `RecordCtx` or an assembler; `record_to_fact` ignores them, and the domain neither knows nor produces them. Variant names are the domain's (`Ended`, `Aborted`); the journal kinds are `GameEnd` and `Abort`. `Outcome` is also a domain type: `Ended` holds one, and the table says `Ended{outcome}` to keep the two apart.

| `Fact` | Journal record | Fields in the domain (written to the record) | Added by the codec (not in the `Fact`) |
|---|---|---|---|
| `Start{setup, started_at}` | `Start` | `setup: GameSetup`, from which the record takes `game` (= `setup.game_id`), `white`, `black` (the two `Seat` players), `white_kind`, `black_kind` (`human` or `computer`), `matchup`, `mode`, `custom_start` (bool; `setup.start.is_custom()`, D-64), `start_fen` (null exactly for `StartPosition::Standard`; SF-02, SF-13), `clock_spec` (null when untimed). The `Fact` also holds `started_at: WallMs` (**the one start stamp: it is also `GAME.started_at`, D-84, architecture §7.6**), but it is **not a payload field** (SF-16, decided by Brian, 2026-11-04): the codec takes it from, and replay gives it back as, the record's `wall_ms` | `rated`, `self_play` (the `Start` assembler; frozen history, authoritative for a restored `GAME` row, never recomputed; D-64) |
| `Move{ply, mv, think_ms, clocks_after, played_at}` | `Move` | `ply`, `mv` (written as `uci`), `think_ms`, `clocks_after: Option<ClockValues>` (written as `white_ms`, `black_ms`, both null when untimed). `played_at` is the record's `wall_ms` | `san`, `fen_after` (from the `RecordCtx`; replay recomputes the SAN and compares it, so SAN is never trusted) |
| `Takeback{to_ply}` | `Takeback` | `to_ply`. The protocol `Takeback{ply}` is only a stale-command guard (Q-SE-2); the core derives the target (3.11.4) | none |
| `Clock{clocks, running}` | `Clock` | `clocks: Option<ClockValues>` (written as `white_ms`, `black_ms`), `running: Option<Side>` (written as `running_side`; null when stopped). Both are none for an untimed game | none |
| `DrawOffer{by}`, `DrawDeclined{by}` | `DrawOffer`, `DrawDeclined` | `by: Side` | none |
| `DrawDropped{by, cause}` | `DrawDropped` | `by: Side` (the side whose offer was dropped) and `cause: DropCause`, which is `EngineFailure` or `Suspend` (written as `engine_failure`, `suspend`) | none |
| `Suspend{cause}` | `Suspend` | `cause: SuspendCause` (`Detach`, `Shutdown`, `Recovered`), written as `detach`, `shutdown`, `recovered` (SF-21, decided by Brian, 2026-11-04; G2 for this crate and `chess-app`, approved). `decide(Suspend{cause})` carries it into the fact; replay does not use it to choose the resume target | none |
| `Pause`, `PlayResume`, `SuspendResume` | `Pause`, `Resume`, `SuspendResume` | none: the payload is `{}`. The clocks at that instant are in the `Clock` fact that follows (T11, T14); the change time is the record's `wall_ms`. `PlayResume` keeps the store's name `Resume` | none |
| `Ended{outcome}` | `GameEnd` | `outcome: Outcome{result, reason}`, written as `result` and the snake_case reason code of 3.5 (SF-15). Resignation is not a separate field: the resigning side is the loser of `result` when `reason` is resignation | `ended_at`, `eco`, `opening_name`, `analysis_used`, `content_hash` and, *Amd 8 (D-63, SF-01)*, `white_time_used_ms`, `black_time_used_ms`, `total_active_ms` (the `FinalizeInputs` from `assemble_game_end`; `content_hash` is `"sha256:v1:"` + hex, computed by the app, D-42, D-68; the three totals are measured by the session with the rule of 3.11.13, and the domain neither produces nor reads them in a `Fact`) |
| `Aborted` | `Abort` | none | `ended_at`, `content_hash` |
| `Voided{reason, reset_player}` | `Voided` | `reason: VoidReason` (written `reset` or `unreadable`, SF-10), `reset_player: Option<PlayerId>` (a UUID, or null) | `content_hash` (advisory, D-67) and, *Amd 8 (D-69, SF-05)*, `ended_at` |

`DropCause` is a new domain enum (`EngineFailure`, `Suspend`); the cause is carried for the audit trail and the engine-unavailable message and has no replay consumer, so replay checks `by` against the pending offerer and does not trust it (architecture §7.6 flag 3). The `content_hash` of the three terminal records is computed by `chess-app` before the store transaction because neither the store nor this crate has the canonical form (D-42); this crate never sees it. The same holds for the three time totals and for `Voided.ended_at`: assembler fields, outside the `Fact` (D-63, D-69). A domain-side test asserts that the variant list equals this table and that each variant's field names equal column 3; the round-trip property `record_to_fact(fact_to_record(f)) == f` for every variant lives in `chess-app` (FF-3).

**Replay has one interpretation; there are no implicit rules (TR-4).** The v0.1 fallback "any non-terminal fact after `Suspend` resumes the game" is **removed**.
- After `Suspend`, the only accepted facts are `SuspendResume`, `Clock` (a checkpoint, which never changes the state), and the terminal facts `Ended`, `Aborted`, `Voided` that T16 to T18 allow from `Suspended`. Any other fact is `ReplayError::NotResumed`.
- A `Move` in `Paused` is a stepped move (c–c Step, T12 then T3). It is stated here once; there is no `Step` kind.
- The drop of a draw offer to a computer is always an explicit `DrawDropped` fact. **`Game::decide` is the only emitter of `DrawDropped`** (D-58): it emits it for an engine failure (`cause = EngineFailure`) and before `Suspend` when `decide(Suspend)` finds an offer to a computer pending (`cause = Suspend`). Neither the app nor replay creates or infers one; the app only journals the facts that `decide` returns.
- **Terminal re-check (Amd 8, D-65 part 1; G2, approved).** A `Move` record and the `Ended` record of the same mating, stalemating or drawing move are two records, so a crash can leave the first without the second. After the last fact, `replay` evaluates the termination order of 3.11.2 on the replayed position with its repetition keys and halfmove clock (the pure function `Game::pending_termination() -> Option<Outcome>`). If the position is terminal and no `Ended` fact followed, `ReplayOutcome.terminal = Some(outcome)` and `interrupted = false`. The session then issues `decide(ResolveTerminal)`, which emits the missing `Ended` fact; the game is ended and finalized, **never resumed**: no `Suspend`, `SuspendResume` or clock restart. The check applies to every resume, whatever the cause of the missing `Ended`. A flag fall is not re-derived (it needs the clock); a game whose last clock record shows zero is not terminal here. **`ended_at` (D-85, Addendum E, desk review F-08):** the `Ended` fact carries no time; the app's `GameEnd` assembler takes `ended_at` from the `played_at` (the record's `wall_ms`) of the last ply, not from the `Stamp` that `decide(ResolveTerminal)` receives (the resume time), so restore and startup finalize order the game by when it ended. The domain exposes the last ply's `played_at` through `PlyRecord`; no domain change is needed.
- **SAN policy (Amd 8, D-72, BP-013; G2, approved).** When a `Move` item carries a `MoveCheck`, replay trusts the `uci` of the fact if it is legal in the replayed position, recomputes the SAN and the `fen_after`, and compares. **One reading (D-79, ruled under Brian's delegation, 2026-11-04):** (1) a `uci` that is illegal in the replayed position is `ReplayError::Illegal` and replay stops. (2) For a legal `uci`, replay computes the SAN and the position after the move itself and never takes either from the record. (3) With a `MoveCheck`, a `fen_after` that differs from the computed position is `ReplayError::FenMismatch { ply }` and replay stops, **whatever the SAN comparison says**: a SAN is only a rendering of the move and cannot explain a different position. (4) With equal positions and a different SAN, replay yields `ReplayWarning::SanMismatch { ply, recorded, computed }` (the app logs it) and continues with the computed values. (5) Without a `MoveCheck` nothing is compared. The two FENs are compared as parsed six-field values with the same normalisation as the standard-start test of SF-02, so a difference of text only (for example how an unusable en passant square is written) is not an error; an unparseable recorded `fen_after` counts as a mismatch. *1.0.1 (A-D7, XC-DOM-A8-5 resolved):* the check compares **positions** (`same_position`: the repetition key and both counters), so a spelling difference alone is not a `FenMismatch`, while a usable en passant square against `-` is (UT-DOM-118 fixtures (a) and (b)) `[OBS desk-review-G1-step1.md D20]`.
- **`DrawDropped.by` (Amd 8, SF-22).** Replay checks `by` against the pending offer. A mismatch is a `ReplayWarning::DrawDroppedBy { recorded, pending }`, replay continues with the pending offer's side, and it is never an error.
- **`Voided` after `Ended` (D-67 (v), D-69).** `evolve(Voided)` is accepted in `Completed` (T18) and the game ends as `Voided`.
- A journal that ends in a non-terminal state other than `Suspended` and in a non-terminal position is an interrupted game (crash or kill). `replay` reports `interrupted = true` and does nothing else. **Crash recovery (D-58, OQ-DOM-007 CLOSED):** on resume the session issues `decide(Suspend)` and then `decide(SuspendResume)` and journals the facts each returns (3.9.2), so the journal records the interruption explicitly. The `cause` of that `Suspend` is `Recovered` (SF-21). The startup scan applies records and never appends, because no `Game` exists there to call `decide`; only a `GameSession` or `SessionRegistry` that holds the journal's lock and a `Game` appends (architecture §7.6 as amended by D-72, BP-011). The app SDD follows this (FIND-JR-002).

**Single reducer.** `decide(cmd, stamp)` does all checks (Policy, ply, legality, clocks) and returns `Vec<Fact>`. `evolve(fact)` is the only code that changes `Game`, and it never reads a clock: facts carry `think_ms`, `clocks_after` and wall times, so live play and replay run the same code. `decide` then applies its facts with `evolve` to build the returned `step.game`. Property: for any command script, `replay(facts_of(script))` equals the live `Game` in **every journaled field** (`Game::journal_eq`, below), and `replay` of the same facts twice equals itself (idempotent, R-15). *1.0.1 (A-D1): the earlier wording "field by field" cannot hold literally, because some live state is not journaled.*

**As built (1.0.1; A-D1, A-D2, B3, B5).**
- **`Game::journal_eq(&self, &Game) -> bool`** compares setup, persistent state, resume target, every ply record, repetition keys, the position, pending and blocked draw offers, outcome, ECO match, and the clock (spec and remaining times) while the game is not finished. It does **not** compare, because none of it is journaled: (i) the remaining times of a **finished** game, **even if a journaled `Clock` fact precedes `Ended`** (re-check RC-02, CND-3: the checkpoint is applied on replay, so the replayed remaining times and running side may differ from the live ones, and altering or dropping that fact does not change the result of `journal_eq`); the clock **spec** (timed or not, base and increment) of a finished game is still compared, and so is every other listed field; (ii) the transient states `EngineThinking` and `EngineError` and a step in progress (`stepping`), which compare as their journaled state (`AwaitingMove` or `Paused`); (iii) `Finalized`, a store event, which compares as `Completed`; (iv) the running interval of a clock (which side runs since when).
- **Finals clocks of a finished game are not journaled (B5, D-94; decided by Brian Prascher, 2026-11-09; rejected: option (a), a `Clock` fact before `Ended`, which would add a record and a sync to every ending step and change the step-fact lists of the app SDD, G2).** `Ended` carries no clocks and no `Clock` fact precedes it, so a replayed finished game shows the clocks of its last journaled `Move` or `Clock` fact, not the final ones. Example `[RAN step1-domain-conditions-evidence.md section 2]`: a 10 s base clock and a flag at 11 s gives live White 0 ms, replay 10 000 ms, and `journal_eq` is true; a resignation at 201 s on a 5+0 clock differs the same way. The time totals of a finished game come from `GameEnd` (D-63, SF-01) and `GAME.white_clock_ms` and `black_clock_ms` are the resume checkpoint of an unfinished game (architecture §7.2); **no consumer may read the remaining time of a finished game from a replay** (ASM-DOM-009). If final clocks must ever be durable, that is a journal change (G2).
- **A `Clock` fact after a finished state is ignored** (`Completed`, `Finalized`, `Aborted`, `Voided`): `evolve` and `replay` return `Ok` and change nothing, and the clock is not restored. It was `ReplayError::WrongState` in the first build; refusing would have turned a harmless record into `JournalUnreadable`, a worse failure than the one it reveals (desk review D2 (ii)). In a live state a `Clock` fact still restores the checkpoint. `Clock` "never changes the state" and is ignored after the end. **The no-op is silent (RC-12):** no `ReplayWarning` is produced and `applied` counts the fact. It cannot change any state, so it cannot hide a state divergence; it can hide a writer-order bug in the app (a checkpoint timer not stopped at game end), which a warning would make visible (OQ-DOM-017). A `Move` after such a `Clock` is still refused (`WrongState`).
- **A `DrawOffer` fact in a c-c game is rejected** (*1.0.3, D-159*): after the state gate and before any change, `ReplayError::WrongState { state }`. The valid prefix is kept.
- **`Ended` is trusted as recorded** and is not re-derived from the position: the journal's CRC and the store reconciliation (architecture §7.6) are the integrity check (desk review D2 (i)).
- **`Pause` is accepted on replay when the game is already `Paused`**: `Step` has no fact, so a journal can show `Pause` while the replayed game is already paused.
- **Ply base (B3, D-92; decided by Brian Prascher, 2026-11-09).** `Fact::Move.ply` is the number of plies already played before the move (zero-based: the first move has ply 0; it equals `expected_ply`), `Takeback.to_ply` is the number of plies kept, and `think_ms` is `Option<u64>` (a `Move` without it adds 0 to the time totals, 3.11.13). **The journal record `Move.ply` stores this domain value as is; `JournalCodec` adds nothing.** The store applier writes `MOVE.ply = journal ply + 1`, so the `move` table's `CHECK (ply >= 1)` holds and a `Takeback{to_ply}` keeps the rows with `MOVE.ply <= to_ply`. The `+ 1` lives in one place, the store applier (store SDD 3.11.3 and DDL note, app SDD DD-APP-18 note).
- **Transitions without a fact.** `Finalized` (T19), `EngineStarted`, `EngineFailed` (T4, T5), `EngineRetry` and `Step` change the state in `decide` without a fact; they are the no-fact transitions of the 1:1 fact table (D-41, FIND-DOM-013). "`evolve` is the only mutator" holds for every journaled change. New journal kinds for them would be G3 and were not taken.
- **A game with no move played has no pending termination** (`pending_termination()` is `None`), so a custom start that is already dead by material is not terminal at replay and `ResolveTerminal` is refused; mate and stalemate starts are refused at setup. `GameCommand::Void` carries the reset Player (`Void{reason, reset_player}`, matching `Fact::Voided`); `RespondDraw{accept}` has no actor, and `Game` derives the answerer from the seat kind of the offeree, so the app keeps the engine path and the human path as separate commands. `ClockSync` has `Option` remaining times (an untimed game has none) and `ClockSpec` serialises as its `<base>+<increment>` text (3.5).

**Replay errors.** `replay` stops at the first fact that does not fit (wrong state, wrong ply, illegal move, SAN mismatch, a second `Start`, a fact after `Suspend` that is not `SuspendResume`) and returns the game built so far, the number of facts applied and the error (a SAN mismatch with a legal `uci` and a `DrawDropped.by` mismatch are warnings, not errors; see the rules above). The caller turns that into `JournalUnreadable{recovered_moves}` (§5.5). The clock after replay is restored from the last `Move.clocks_after` or `Clock` fact; the running side is `None` until `SuspendResume` (or `PlayResume`) restarts it.

#### 3.11.2 Termination after a move (F-2.2.4, RULE-1, RULE-2)

After `play`, with `pos'` the new position and `keys` the repetition keys of all positions since the start (take back removes the last entries):

```mermaid
flowchart TD
    a["Move applied, pos prime"] --> b{"is_checkmate?"}
    b -- "yes" --> c["Ended: mover wins, Checkmate"]
    b -- "no" --> d{"is_stalemate?"}
    d -- "yes" --> e["Ended: draw, Stalemate"]
    d -- "no" --> f{"dead by material?"}
    f -- "yes" --> g["Ended: draw, InsufficientMaterial"]
    f -- "no" --> h{"key occurs 3 times in keys?"}
    h -- "yes" --> i["Ended: draw, ThreefoldRepetition"]
    h -- "no" --> j{"halfmove clock at least 100?"}
    j -- "yes" --> k["Ended: draw, FiftyMoveRule"]
    j -- "no" --> l["Game continues"]
```

The same order is exposed as the pure function `Game::pending_termination()`, used after `replay` for the terminal re-check (D-65, 3.11.1); it takes no clock and no flag. The order is: checkmate, stalemate, dead position, threefold, fifty-move. Only the first (checkmate over the fifty-move count) is stated upstream (RULE-1 interpretation `[OBS requirements.md:413]`: the checkmate stands); the rest is a design choice for when several conditions hold on the same move (FIND-DOM-006). The fifty-move rule counts plies: 100 halfmoves. Threefold counts occurrences of one `PositionKey` including the start position. These are the automatic draws that deviate from FIDE Art. 9.2 and 9.3 on purpose (RULE-1 (b)).

**Flag.** `Flag` is accepted only if `Clock::remaining(running_side, now) == 0`. The loser is the flagged side unless `!position.can_side_checkmate(opponent)`, then the game is drawn (`TimeoutOpponentCannotMate`, RULE-4). A `Move` command that arrives when the mover's remaining time is already zero does **not** apply the move: it produces the flag result instead. This makes the result independent of whether the flag timer or the move message reached the actor first (§4.2 says commands are handled one at a time, the timer is one more message).

#### 3.11.3 Clock arithmetic (DD-DOM-003)

State: `remaining_ms[White, Black]` (only when timed), `turn_elapsed_ms` (time charged to the side to move in this turn so far, summed over running intervals), `running: Option<{side, since: MonoMs}>`.

- `stop(now)`: `delta = now.saturating_sub(since)`; `turn_elapsed += delta`; if timed, `remaining[side] = remaining[side].saturating_sub(delta)`; `running = None`.
- `start(side, now)`: `running = Some({side, since: now})`.
- `remaining(side, now)`: the stored value minus the running delta if `side` is the running side.
- `after_move(mover, now)`: `stop(now)`; `think_ms = turn_elapsed`; if timed, `remaining[mover] += increment` (Fischer: added after the move is completed, FIDE Art. 6.4 `[UNV: not re-read]`, ASM-DOM-003); `turn_elapsed = 0`; `start(opponent, now)`.
- Flag check **before** the increment: time is expired when `think_ms >= remaining_before_move`.
- `flag_deadline(now)`: `(running side, now + remaining)` for the one timer the actor arms (§4.2).
- `pause` (pause, draw offer, suspend) calls `stop(now)`, which keeps `turn_elapsed`, so a pause never charges time and the next `think_ms` includes only running time (DAT-3: "excludes time the app was closed/paused").
- `restore(ClockValues)` after a crash or resume sets `remaining` from the checkpoint; for a timed game `turn_elapsed` is rebuilt as `remaining_at_start_of_turn − checkpoint_remaining`, where the start-of-turn value is `clocks_after` of the previous move plus nothing (the increment is already in it). At most one checkpoint interval (1 s) of thinking is lost (RULE-5, Q54).
- Untimed games (`spec = None`) keep `turn_elapsed` only, so `think_ms` exists for DAT-3 without any limit.

Invariant: for a timed game, `remaining_at_turn_start − turn_elapsed = remaining_now` at every stop. Property-tested.

#### 3.11.4 In-play rules (D-33, §4.4)

- **Takeback.** `floor` = index of the human's first turn: 0 if the human is to move in the start position, else 1. In `AwaitingMove` (the human to move at index *n*): target = *n − 2*; in `EngineThinking` or `EngineError` (computer to move at index *n*, human's move at *n − 1*): target = *n − 1*. If `target < floor` the command fails with `NothingToTakeBack`. Otherwise plies, keys and the ECO state are truncated to `target`, the fact `Takeback{to_ply: target}` is produced, and the state is `AwaitingMove`. The game stays rated (Training); `offer_blocked_for` is cleared. A takeback in `EngineError` is not shown in §4.3 and is treated like `EngineThinking` (FIND-DOM-006).
- **Draw offer.** Order of checks, each with its reason: (1) c–c or the offerer is a computer: `draw_not_available`; (2) state `DrawOffered`: `draw_offer_pending`; (3) state `EngineThinking` or `EngineError`: `draw_engine_busy`; (4) any other state but `AwaitingMove`: `state_not_allowed`; (5) offerer is not the side to move: `draw_not_own_turn`; (6) `offer_blocked_for == Some(offerer)`: `draw_repeat_blocked`. On accept: `Ended { DrawAgreed }`. On decline: `offer_blocked_for = Some(offerer)`, cleared when that side completes a move. An engine failure, or a suspend while the offer is to a computer, drops it: `decide` emits an explicit `DrawDropped` fact (before `Suspend`); an offer to a human survives a suspend.
- **Pause, step, delay** (c–c, Strict). `MoveDelay` is a newtype 0 to 10 000 ms in 500 ms steps, default 1000 ms (TBD-5, ESTIMATE) validated here; the delay itself is session state.
- **Resign.** Allowed in every `InProgress` sub-state and in `Suspended`, for a human side, not c–c. The resigning side loses (`Resignation`). A self-play resignation ends the game; `rating_track` makes it unrated.
- **Abort and void.** `Abort`: c–c only. `Void(Reset)`: h–h or h–c only (only humans are reset). `Void(Unreadable)`: any matchup. Neither produces a result.
- **Suspend target.** Applying the `Suspend` fact records the sub-state to return to (replay derives it from the state the fact finds, so no extra field is needed): `AwaitingMove` (also from `EngineThinking` and `EngineError`: the search is lost, the session asks the engine again), `Paused`, `DrawOffered` when the offer is to a human, `AwaitingMove` when the offer was to a computer (offer dropped, clocks restart).
- **Rewind** is client view state and never reaches `Game` (§4.2). `Policy` lists `Rewind` as allowed for h–c and h–h games in progress so that `allowed_actions` is complete.

#### 3.11.5 Policy decision table (DD-DOM-004)

Verdicts for the context fields `mode` (T = Training, S = Strict), `matchup`, `state` and the side kinds. "✓" allowed; otherwise the `DeniedReason`. `[OBS architecture.md:563-577]`.

| Action | Rule | Reason on failure |
|---|---|---|
| `Takeback` | T, h–c, state AwaitingMove, EngineThinking or EngineError | `strict_mode` (S); `state_not_allowed` otherwise |
| `LiveAnalysis` | T, state AwaitingMove, human to move (test-strategy: "human's turn only") | `strict_mode` (S, game not finished); `state_not_allowed` |
| `WhatIf` | *1.0.2 (R-2, D-99):* T, unfinished game: only in state AwaitingMove with a human to move (the "human to move" part is the domain's precondition, XC-17); or any game that is Completed, Finalized, Aborted or Voided, in either mode, unconditionally (ANA-4) | `strict_mode` (S, game not finished); `state_not_allowed` (T, any other unfinished state, `DrawOffered`, `EngineThinking`, `EngineError`, `Paused` and `Suspended` included) |
| `PostGameAnalysis` | Completed, Finalized, Aborted, Voided | `state_not_allowed` while in progress |
| `Rewind` | h–h or h–c, InProgress | `state_not_allowed` for c–c |
| `SelectClock` | *1.0.2 (R-1, D-98):* never allowed in a game. It is not an in-game action: the clock is chosen at setup and fixed when the game starts (GAME-1, RULE-4). `check_setup` alone enforces the clock rules | `state_not_allowed` in every unfinished state and mode (`voided` or `game_over` first for a finished game) |
| `OfferDraw{by}` | 3.11.4 rules; T: to the computer; S: h–h and h–c | the five `draw_*` reasons |
| `RespondDraw{by, actor}` | not c-c; state DrawOffered; the offeree answers (a human by command, a computer by the engine path) | `state_not_allowed` (*1.0.2, PD-2, D-100:* also for the offerer, or an actor kind that does not match the answering seat; no response-specific reason exists) (*1.0.3, D-159:* also every c-c case) |
| `Pause`, `PlayResume`, `Step`, `SetMoveDelay` | c–c only; Pause in AwaitingMove or EngineThinking; PlayResume and Step in Paused | `state_not_allowed` |
| `Resign{side}` | not c–c; `side` is human; InProgress (any sub-state) or Suspended | `state_not_allowed` |
| `Abort` | c–c only; InProgress or Suspended | `state_not_allowed` |
| `CancelEngine` | h–c, state EngineThinking, either mode | `state_not_allowed` |
| `RetryEngine` | state EngineError | `state_not_allowed` |
| `MakeMove{by, actor}` | Human: AwaitingMove, `by` is the human side to move. Engine: EngineThinking, `by` is the side to move and that side is a computer (*1.0.2, PD-1:* otherwise `state_not_allowed`) | `not_human_turn` (human actor, before `state_not_allowed`), `state_not_allowed` |
| Any action on a Voided game | except `PostGameAnalysis` and `WhatIf` | `voided` |
| `check_player_action`: `Rename`, `Archive`, `Reset` of a computer | refused (PLY-4) | `computer_player` |
| `check_player_action`: `Archive` of the Player this front-end session has selected | refused (PLY-4) | `active_player` |
| `check_player_action`: `UseAsSide` for an archived Player | refused; the core validates it although lists hide archived Players (race between front-ends) | `archived_player` |
| Any action on a Completed, Finalized or Aborted game | except `PostGameAnalysis` and `WhatIf` (*1.0.2:* the same two kinds as the Voided row; `LiveAnalysis` is `game_over`) | `game_over` |

**Notes as built (1.0.1; A-D3, desk review D3 (a) to (f); evidence [step1-domain-conditions-evidence.md](../engineering/step1-domain-conditions-evidence.md) section 4) and decisions of 1.0.2 (R-1, R-2, PD-2).** These are the architect's readings of the table above, implemented and pinned by an independent table (UT-DOM-129, UT-DOM-130). The Systems Engineer's draft [se-confirmation-policy-readings.md](../engineering/se-confirmation-policy-readings.md) (SE-CONF-POLICY-1, 2026-11-09, "draft for Brian Prascher") confirms (b) and (c), confirms (a), (e) and (f) with wording changes, and did not confirm the 1.0.1 reading (d). **1.0.2:** Brian Prascher decided R-1 (reading (d) is replaced), R-2 and PD-2 on 2026-11-09 (architecture D-98 to D-100); the other wording items of the draft are applied in the table and notes by the architect's reading, as recommended in the draft. **The Systems Engineer has not recorded a confirmation of that wording** (`[UNV]`, OQ-DOM-018).

- (a) The exemption from `game_over` and `voided` is exactly `PostGameAnalysis` and `WhatIf`. The last row's "except analysis" means these two kinds; `LiveAnalysis` on a finished game is `game_over` (`voided` for a Voided game).
- (b) `Suspended` is not `InProgress` (as in the diagram of 3.10): `Rewind`, `LiveAnalysis` and a Training `WhatIf` are `state_not_allowed` there; in Strict mode `Takeback`, `LiveAnalysis` and `WhatIf` report `strict_mode` first (PD-3).
- (c) A human `MakeMove` reports `not_human_turn` before `state_not_allowed` (the order of the `MakeMove` row): the more specific cause (the wrong side, or the computer's side) is named first; a move by the right human in a wrong state gets `state_not_allowed`. *PD-1 (1.0.2):* an Engine `MakeMove` needs `by` = the side to move, a computer, in `EngineThinking`; anything else is `state_not_allowed` (an internal fault, never user-visible; resolves the 252 contexts that UT-DOM-129 did not compare, OQ-DOM-010).
- (d) *1.0.2 (R-1, D-98; replaces the 1.0.1 reading "allowed in every non-finished Strict game", which the SE did not confirm).* `SelectClock` is not an in-game action. A clock may not be changed after a game has started; it is chosen at setup and fixed from `Game::new` (GAME-1, RULE-4, T1). In every unfinished state and either mode the answer is `state_not_allowed`, `allowed_actions` never lists it, and a finished game answers `voided` or `game_over` first. `check_setup` alone enforces the clock rules (`training_untimed`, Strict timed or untimed). `DeniedReason::TrainingUntimed` is no longer produced by `Policy::check` and stays in the enum (see the `DeniedReason` list in IFP-DOM-1; retiring it is a G2 protocol change for Brian). *History:* the 1.0.1 reading and its "S only" row cell.
- (d2) *1.0.2 (R-2, D-99).* Training `WhatIf` on an unfinished game is allowed only in `AwaitingMove` with a human to move, like `LiveAnalysis`; `DrawOffered` (the human is the side to move while the computer decides), `EngineThinking`, `EngineError`, `Paused` and `Suspended` give `state_not_allowed` (no other reason fits; the `draw_*` reasons name offers only). Strict gives `strict_mode`, `Suspended` included. A finished game allows `WhatIf` unconditionally in both modes, `Voided` included (ANA-4). Reason of the decision: an analysis search must not compete with the computer's own search (ANA-1).
- (d3) *1.0.2 (PD-2, D-100).* `RespondDraw` by the offerer, or by an actor kind that does not match the answering seat (a human for a computer offeree, the engine for a human offeree), is `state_not_allowed`. No response-specific reason is added; a new reason would change the protocol (G2).
- (d4) *1.0.3 (D-159).* In c-c, `RespondDraw` is `state_not_allowed` in every unfinished state, a supplied `DrawOffered` context included; global rows take precedence; `draw_not_available` is not used for a reply.
- (e) `SetMoveDelay` is allowed in any non-finished c–c state, `Suspended` included; the app refuses it when no session is attached, because the delay is session state routed through the `GameSession` (SE (e); wording applied 1.0.2).
- (f) `EngineFailed` is accepted in `DrawOffered` when the offer is to a computer: the offer is dropped (`DrawDropped`, ENG-4); T4a. In an h–h `DrawOffered` it is refused and the offer stays. *1.0.2 (SE (f), F-5):* the app emits `EngineUnavailable` so that the ENG-4 message appears; re-offering a draw is the "retry" (a dropped offer is not a decline, so `offer_blocked_for` is not set); the UI owner has not confirmed `[UNV]`.
- Precedence (PD-4; stated 1.0.2): the global rows are tested first (`voided` for a Voided game, `game_over` for Completed, Finalized or Aborted, except `PostGameAnalysis` and `WhatIf`), then the per-action rules in table order. So a Strict `Takeback` on a Completed game gives `game_over`.
- **Wording items of SE-CONF-POLICY-1 (R-3), applied 1.0.2.** (a) the last row lists the same two kinds as the Voided row; (b3) the cells read "strict_mode (S, game not finished)" (`Suspended` is unfinished, so Strict reports `strict_mode` there); (e) `SetMoveDelay` includes `Suspended` and the app refuses it without a session; (f) T4a is in 3.10 and the app emits `EngineUnavailable`. These are recommendations of the SE adopted as text by the architect's reading; see OQ-DOM-018.
- **"Unfinished" versus `InProgress` (SE F-3; OQ-DOM-016; applied 1.0.2 in this SDD).** In this SDD **unfinished** = `AwaitingMove`, `EngineThinking`, `EngineError`, `DrawOffered`, `Paused`, `Suspended`; `InProgress` = the super-state of 3.10 that excludes `Suspended`. Reading (b) needs `Suspended` to be unfinished but not `InProgress`. Architecture 4.4 and 4.5 use "in progress" for three different sets; they are **not rewritten**; architecture Addendum I (4.4 and 4.5 notes) says how to read them.

`allowed_actions` is the list of `ActionKind` for which `check` succeeds for at least one actor, in the fixed declaration order. A test asserts `allowed_actions` and `check` can never disagree.

#### 3.11.6 Slot holders (D-27) and setup validation (GAME-1, PLY-5)

`slot_holders(setup)`: h–h: each human, or one slot for self-play; h–c: the human only (the computer's slot is neither used nor checked); c–c: each computer, or one for self-play; the slot's mode is `setup.mode` `[OBS architecture.md:573,1210-1213]`.

`check_setup(setup)` fails with `SetupError{field, reason}` for: Training and not h–c (`mode`, `training_requires_human_vs_computer`); a clock with Training (`clock`, `training_untimed`); seat kinds that do not match the matchup (`players`, `players_wrong_kind`); *1.0.1 (A-D6, desk review D10):* the same `PlayerId` on both seats with different kinds (a Player is human or computer, never both) is refused with the same field and reason (`players`, `players_wrong_kind`), and self-play with one kind and a normal h–c game stay allowed; an invalid custom clock (`clock`, `clock_invalid`; *as built there is no `clock_invalid` at setup: a `ClockSpec` is validated when it is built, so an invalid spec cannot reach `check_setup`*); a start FEN that is already checkmate or stalemate (`start_fen`, `start_position_terminal`; rejected for a new game, accepted for opening an analysis, Q-SE-5 confirmed; FIND-DOM-009 RESOLVED). Self-play is derived, not chosen. Whether a chosen Player already holds a slot is **not** decided here (it needs the store); `slot_holders` only names the slots, and the app asks the store.

**`StartPosition` (Amd 8, D-64, SF-02, SF-13; defined once).** `StartPosition = Standard | Custom(Fen)`. `StartPosition::from_fen(fen)` is the only constructor from a FEN and it **normalises**: it parses the FEN with `chess-rules`, and if all **six FEN fields** (piece placement, side to move, castling, en passant, halfmove clock, fullmove number) equal the standard start's (`rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1`) it returns `Standard`, otherwise `Custom(fen)`. A different move counter or clock is therefore a custom start (it changes move numbering and the fifty-move count; Brian's choice (A), 2026-11-04; the alternative (B) that ignores the counters was not chosen). `Standard` has no FEN: `start_fen` is null, `custom_start` is false. `Custom` has `custom_start` true, `start_fen` the FEN, and `rated = 0` (RULE-8). `GameSetup.start` is a `StartPosition`; `GameSetup` has no separate `start_fen` or `custom` flag. `check_setup` rejects a start FEN that is already checkmate or stalemate as above. An imported game applies the same rule to its `FEN` tag (`custom_start` follows the same comparison). *OQ-27 (Brian, G3, option A, 2026-11-04):* the same fact decides the hash: `canonical_form` (a `chess-rules` function, DD-RUL-016) omits `SetUp` and `FEN` when the `FEN` equals the standard start in all six fields, so a game imported with the standard `FEN` tag, which is a standard start here, has the same `content_hash` as its export. This crate does not compute the canonical form; UT-DOM-115 row 4 covers the classification only, and the omission is tested by UT-RUL-031. The two six-field comparisons (here and in `chess-rules`) share the inputs of one drift-guard table, defined once in UT-RUL-031 row (5) (seven rows: the standard FEN and six one-field variants; one source file named there) and used by UT-DOM-115, so they cannot drift. **XC-DOM-A8-5 is RESOLVED by the step-1 code (1.0.1, A-D7):** the `chess-rules` `Fen` compares its normalised six-field text and keeps the en passant square as given, so `... e3 ...` and `... - ...` are two different `Fen` values with equal `PositionKey` (`ut_rul_027`). `StartPosition::from_fen` compares the normalised text with the standard FEN. On the standard placement no en passant square parses (it is rejected as an illegal position), so **the en passant row of the drift-guard table has the expected result `parse_error`, neither `Standard` nor `Custom`**. A leading-zero counter (`00 01`) is normalised and counts as `Standard`; the stored `start_fen` is the normalised text `[OBS step1-domain-A-evidence.md F-D13]`. `rating_track` and `StatsRow.custom_start` read this one definition.

`ClockSpec`: presets `1+0`, `3+2`, `5+0`, `10+5`, `15+10`, `30+0` (minutes plus seconds, RULE-4) and a custom pair of whole seconds; the whole-second restriction keeps `TimeControl` representable in PGN `seconds+increment`. The custom limits are the engineering estimate TBD-34 (CR-9.2, Q-SE-4): base 1 s to 24 h, increment 0 to 1 h, whole seconds. Not measured; a limit-check test confirms the edges. Units: a preset or `--clock` value `m+s` is minutes plus seconds of increment (Q-SE-25); `ClockSpec::from_minutes_plus_seconds` does the conversion, and PGN `TimeControl` seconds map directly through `ClockSpec::from_seconds` (XC-23).

#### 3.11.7 Elo (DD-DOM-011)

For each side independently, using the ratings from **before** the game:

```
E_A = 1 / (1 + 10^((R_B - R_A) / 400))        (f64)
S   = 1.0 win, 0.5 draw, 0.0 loss               (a resignation is a loss)
K   = 40 if rated_games_on_track_before < 30 else 32
delta_A = round_half_away_from_zero(K * (S_A - E_A))     (f64::round)
after_A = checked_add(R_A, delta_A)
counter_after_A = counter_before_A + 1  (saturating)
```
`[OBS requirements.md:664-668]`. Game 30 uses K = 40 (29 rated games before it) and game 31 uses K = 32. Each track has its own counter; the other track is never read or changed. There is no clamp. `|delta| <= K` because `S − E` lies in [−1, 1], so the narrowing cast to `i32` is range-checked first and carries a written suppression reason. Where both Ks are equal the two deltas are exactly opposite: a tie `K(S−E) = n + ½` would need `E` rational with a denominator dividing `2K`, which happens only at equal ratings with an even `K`, where `K(S−E)` is an integer `[INF]`; the property test checks it.

`rating_track(facts)`: `Unrated` if self-play, custom start (`GameFacts.custom_start`, from `StartPosition::is_custom()` for a live game, from `GAME.custom_start` for a stored row; D-64), status Imported, Aborted or Voided, or not Completed; otherwise `Rated(Track::from(mode))`. Takeback does not change it.

Bands (ELO-1) `[OBS requirements.md:677]`: below 600 Beginner; 600 to 1199 Novice; 1200 to 2199 Intermediate; 2200 to 2499 Master; 2500 and above Grand Master. A computer's label is `Category::from_rating(strict_elo)`; its Training rating never reaches this function (F-4.4, Q79).

Numerical risk: `f64::powf` may differ in the last bit between platforms; that moves the result only if `K(S−E)` is within about 1e-12 of a half-integer, which the argument above excludes. Exact-integer known-value tests (ELO-1 table) pin the behaviour on every platform that is run.

#### 3.11.8 RosterGen (DD-DOM-013, DD-DOM-014)

- **Index space.** `roster_index = 5·k + class_ordinal` (Beginner 0, Novice 1, Intermediate 2, Master 3, Grand Master 4), where *k* counts Players of that class in the seed's sequence. The default roster is *k* = 0 to 4 for each class, which is indices 0 to 24 (five per class, PLY-4). A "generate more" request for a class takes the next *k* values. **The store knows nothing of the interleaving** (architecture §4.6, D-46, addendum A ruling 3, Brian's option C): `StoreApi::roster_indexes() -> Vec<u32>` returns every stored `roster_index`, `PlayerService` passes the whole list to `first_k_after(category, &stored)`, which returns 0 when no stored index belongs to the class and otherwise one more than the largest *k* among the stored indices of the class (an index `5*k + c` belongs to class ordinal `c`, so *k* = `(index − c) / 5`), and then calls `generate(category, first_k, count, taken)`. The read and the insert are two store calls; `UNIQUE(roster_seed, roster_index)` is the arbiter and the app repeats the sequence once on `RosterIndexTaken` (TR-9, UR-49). The name `next_roster_index` is dropped (OQ-DOM-006 CLOSED). The earlier reading "highest stored index plus one" is not used. A change to the interleaving touches this crate only. This makes `roster_index` identify the class as well, so two installs that generated different classes cannot give the same `(seed, index)` to different Players (FIND-DOM-004).
- **Stream.** `SplitMix64` seeded by a fixed mixing of `(roster_seed, roster_index, attempt)`. All draws use one fixed order: skill level, depth limit, movetime, `uci_elo`, error rate, error MultiPV. A bounded draw uses the multiply-shift method on 128-bit arithmetic (no modulo bias to reason about). The first outputs for seed 0 are pinned by a golden test, because any change after release changes every future roster. `SplitMix64` is duplicated in `chess-engine` (error pick) with the same constants and a shared test-vector file (FF-8).
- **Class bounds** are a data table `ClassBounds` (min and max of each parameter per class). **The numbers are not specified upstream and come from calibration** (ENG-2, R-2, `chess calibrate`); this SDD gives the rules only: bounds are data, not code; for each class `min <= max`; baselines increase strictly (400 < 600 < 1200 < 2200 < 2500). Until calibration, the table holds `ESTIMATE` placeholders marked as such.
- **`uci_elo`.** `Some(v)` only if the class baseline lies inside the `UciEloRange` given to `RosterGen::new`; then `v` is drawn inside the class band intersected with that range. Otherwise `None`, and the class uses the low-skill method (ENG-2, CR-3 amendment). A range that contains no class baseline makes every `uci_elo` `None`. The range is the **pinned constant of the bundled engine** (`chess_engine::PINNED_UCI_ELO_RANGE`, set from the engine build step and checked against the real binary by EI-EN-002, FF-7); `chess-app` passes it as a plain value. The roster never depends on the binary found at run time, so two machines (or an engine bump) generate the same Players from the same seed and index (D-34, D-46), and the first-launch roster does not wait for the engine. **The value is not written in this document.**
- **Uniqueness (ENG-2: no two computer Players share a parameter set).** `personality_at(seed, index)` draws attempt 0, 1, 2, ... until the set differs from the sets of **all lower indices** (recomputed from the seed, not read from the store). More than 64 attempts for one index -> `ParameterSpaceExhausted`. Equality is integer equality on `error_permille`, never a float comparison (TR-6). Because the rule uses only indices below, the personality at an index depends on `(seed, index, range)` alone, not on what the store holds, so two installs agree. A defensive check against the sets already in the store returns an error if a stored set is repeated (only possible after a generator change).
- **Identity.** `uuid = UUIDv5(ROSTER_NAMESPACE, "chess-roster/v1/{seed}/{index}")`, with decimal ASCII numbers (scheme accepted in principle, D-46; pools, bounds and the default seed stay editable until the first release and are permanent afterwards). `ROSTER_NAMESPACE` is one fixed UUID. **Accepted by Brian Prascher, 2026-11-09 (B2, D-91): `aa98d4a0-fa10-585f-a6a6-268551d362c9`**, which is `UUIDv5(DNS namespace, "chess-roster.v1")` and carries no information; the desk review re-derived it with an independent oracle (Python 3 `uuid.uuid5(NAMESPACE_DNS, "chess-roster.v1")`) and `roster_uuid(1, 0)` = `e150175c-fc0c-5fb5-8ee4-cab604e95634`, both equal to the constant and to the golden row of the tests `[RAN desk-review-G1-step1.md D5]`. It is `pub const ROSTER_NAMESPACE` in `crates/chess-domain/src/roster.rs`. **After the first release this derivation cannot change without a migration (D-34); pools, bounds and the default seed stay editable until the first release and are permanent afterwards.** *As-built public names (desk review N-05, additive, no edge):* `MAX_ROSTER_INDEX`, `CLASS_BOUNDS`, `FAMILY_NAMES`, `GIVEN_NAMES`, `Span`, `RatingTrack`, `UnratedReason` and the re-export `pub use uuid::Uuid` exist in the crate and were not listed in this SDD before 1.0.1; they own no new behaviour (ASM-DB1 owns the bounds).
- **Names.** For an index, the candidate sequence is: eight pseudo-random "given name + family name" pairs from two fixed ASCII pools (duplicates removed), then, without end, the first candidate with an ordinal suffix (`II`, `III`, `IV`, ... then decimal). The chosen name is the first candidate for which `taken(name)` is false, where `taken` is case-sensitive and covers every Player, active or archived (PLY-6, PLY-4). The sequence is infinite, so a request cannot fail on a name. Pool content is original project text (no licence question for NFR-6); a unit test checks every pool entry satisfies the PLY-6 rules (non-empty, at most 128 grapheme clusters, NFC, no control character).
- **Counts.** `count` outside 1 to 25 -> `CountOutOfRange` (TBD-31).
- **Starting ratings.** Both `strict_elo_start` and `training_elo_start` equal `Category::baseline()` (ELO-1, Q41).

#### 3.11.9 ECO classification (DD-DOM-015)

*Placement confirmed by D-75 (Amd 8, Addendum A, 2026-11-04; architecture §3.3, §5.7): the generated table and `eco::lookup` are in `chess-rules`; the "deepest named position" rule and everything about a game stay here, and this crate calls `rules::eco::lookup`.* `observe(current, key, ply)`: if `rules::eco::lookup(key)` is `Some(entry)` return `Some(EcoMatch{ code, name, ply })` (deeper replaces shallower), else return `current`. So after the last move of a game the stored match is the **deepest named position reached along the path** (D-20). *1.0.1 (A-D4, desk review D4; F-D9):* a transposition reaches the same entry **only when the final position is itself named**. Two move orders to an unnamed position can give different codes: `[RAN]` `1.d4 Nf6 2.c4 e6` classifies `A50 Indian Defense: Normal Variation` and `1.c4 e6 2.d4 Nf6` classifies `A13 English Opening: Agincourt Defense`, because the shared final position is unnamed and the deepest named position differs along each path. This is the path rule of D-20 and not a defect; the earlier wording "a transposition reaches the same position and therefore the same entry" was wrong for such positions. The classification that `classify_import` receives comes from the same path rule (DAT-3, CR-8) `[OBS requirements.md:608; step1-domain-A-evidence.md F-D9]`. `Game` applies it at ply 0 and after every move of every game, whatever the start: *CR-9.11 (user ruling 2026-10-31)* removes the earlier "standard start only" rule, and the user ruling of 2026-11-01 says the start position of a custom start is itself looked up, so a custom FEN that is a named position is classified with `EcoMatch.ply = 0`, and a FEN equal to the standard start position is a standard start for ECO (which the table does not name, so it gives no match at ply 0). A custom start that is not and never reaches a named position has no code and no name. After a takeback it recomputes over the remaining keys, ply 0 included; the app reads `view().eco` at finalize (XC-14). `normalize_eco_tag`, `classify_import` and `resolve` (IFP-DOM-6) give: agree, code and table name; tag only, normalised code and empty name (CR-9.8); table only (no tag or a malformed one), both from the table; mismatch, the player's choice (CR-9.12): keep the PGN's ECO (normalised code, empty name) or keep the position classification (table code and name). D-59 fixes the protocol in architecture §5.8; this crate holds no state and asks nothing.

#### 3.11.10 VariationTree (DD-DOM-016)

An arena of nodes; `NodeId(u32)` is an index and is never reused (a deleted node becomes a tombstone), so ids held by a UI stay valid. Each node stores the `Move`, its parent, its children in creation order (the first child is the "main" continuation) and the resulting `Position`. `play(at, mv)` returns the existing child when the same move was already played there (no duplicates), else checks legality through `chess-rules` and appends. `delete(node)` removes the node and its subtree (never the root). `line_to(node)` walks up to the root. Limit: `MAX_NODES` (4096, `ESTIMATE`) -> `TreeError::Full`. **Depth limit (1.0.1, A-D5, desk review D7):** `play` returns `TreeError::TooDeep` when the new move would nest variations deeper than `chess_rules::DEFAULT_MAX_VARIATION_DEPTH` (64), so `to_pgn_text` succeeds for every tree that can be built. Depth is the number of non-first-child edges on the path from the root; a move that becomes a non-first child counts one more. Playing a move that is already a child returns the existing child before the check; a refusal changes nothing; deleting a first child promotes the next sibling and only lowers depth, so refusing in `play` is enough `[INF, tested: step1-domain-conditions-evidence.md 3(b)]`. Reading text nested 65 deep with `from_pgn_text` is still `BadText`. The `BadText` arm of `to_pgn_text` is now a guard that no tree built through the API reaches. The cause of the limit is the rules writer's depth (`chess-rules` 3.11.7), not this crate. *Known limit (DF-04, accepted for step 1, risk RSK-DOM-006):* the arena grows under play and delete cycles because a deleted node stays a tombstone; `MAX_NODES` caps live nodes only, and a cap on the total arena length is a later G1 task. `to_pgn_nodes` gives the tree as `PgnNode`s with nested variations; `to_pgn_text` writes them through `chess-rules::format_line`. Saving a branch that starts after the **last** ply of a game is **refused** (decision 13, CR-9.4; FIND-DOM-006 (h) RESOLVED): it is a variation of no move, and PGN has no place for it. `saved_line` returns `TreeError::AtFinalPosition` and the app shows a message (NFR-9); the branch can still be played and discarded. One saved line is one stored variation with its anchor ply and `created_at`, and no `player_id` (Q-SE-9).

#### 3.11.11 Stats aggregation (DD-DOM-018, UI-2, UI-5)

Input row (one per game, from the store's row query, filtered only by structural keys: the viewed Player, the side, the reset window `started_at >= reset_at` and a `LIMIT`): `StatsRow { status, self_play, custom_start, mode, color, result_for_viewed: Win|Loss|Draw, started_at, plies, active_ms, opponent: { player, kind, category_now } }`. **This crate owns the counting predicate** (TR-7, D-44): `counts_in_aggregates(&StatsRow)` is true when `status` is completed, the game is not self-play, not a custom start (`custom_start`, the single definition of 3.11.6, D-64), and `started_at` is inside the reset window. A voided game is never counted (`status`), and its `content_hash` is advisory (D-67). `aggregate` applies it to every row, so the store applies no counting filter and the SQL views `player_stats` and `head_to_head` are dropped; `games_for_history` stays a row query. `StatsService` calls the store, then this crate, and maps to DTOs; it adds no filter and no arithmetic. The cost is more rows per query on a local single-user store; FF-5 measures `player_stats` on a 10 000-game fixture against the NFR budget (unmeasured `[UNV]`), and a SQL fast path may be added only behind a differential test against these functions. `aggregate(rows, window)`:

- `window = Some(reset_at)` only for the Player's **own** view: drop rows with `started_at < reset_at` (D-26, Q76). An opponent's view passes `None`, so it keeps every game against the reset Player.
- W/L/D totals; by colour; by mode (Training and Strict separately); by opponent; by opponent category (the computer's current label, FIND-DOM-006 on the filter boundary).
- Average length in moves = mean of `(plies + 1) / 2` (full moves, ⌈plies/2⌉) and average time = mean of `active_ms` (UI-2, Q73). A mean with no games is `None`, never 0 or NaN; the front-end shows "—" (CR-4.15).
- Output ordering is deterministic (opponents sorted by id) so snapshot tests are stable.

`rating_series(points, track, window)` returns the points of one track ordered by `(at, id)`, from the reset point on when `window` is set. `check_history` verifies, per track: each row's `rating_before` equals the previous row's `rating_after`, the first row (null game) has `before == after`, and `final == initial + Σ(after − before)` (ELO-1 integration check). Voided, aborted, unfinished and imported games never appear because their rows are not selected.

#### 3.11.12 BoardGrid (DD-DOM-017)

`BoardGrid::from_fen` parses the FEN and the UCI `last_move` text, then maps each square to a `Cell` for the chosen orientation (`Orientation::White` at the bottom puts rank 1 last; `Black` flips ranks and files). `glyph` comes from the `BoardStyle`:

| Style | Glyphs | Colour | Shade and highlight conveyed by |
|---|---|---|---|
| `Plain` (ASCII) | letters `KQRBNP` for White, `kqrbnp` for Black, `.` or space for empty | none | characters (for example `[ ]` around the last-move squares) |
| `Unicode` | U+2654 to U+2659 White, U+265A to U+265F Black `[INF: Unicode chess symbols block]` | none | characters |
| `Ansi` | Unicode glyphs | basic SGR colour codes for square shade and highlight | colour |
| `NoColor` | Unicode glyphs | none, no escape bytes | characters |

The style names are `Plain`, `Unicode`, `Ansi`, `NoColor`; the CLI's prose names ("plain ASCII, Unicode glyphs, ANSI colour") follow them (XC-12).

Labels: files `A` to `H` upper case and ranks `1` to `8` on all four sides of the board panel (CLI-2 `[OBS requirements.md:906-909]`), flipped with the orientation. Each square is rendered 3 columns wide (padding on both sides) so a wide or narrow glyph does not move the next square (R-7). `Highlight` flags: `LastMoveFrom`, `LastMoveTo`, `Check` (the king of the side to move when in check), `Rewound`. `render_text` returns lines; it writes an ESC byte only for the `Ansi` style, so `NO_COLOR` (read by the CLI, not here) maps to `NoColor` and the UI-4 check "no colour escape sequences" holds by construction.

#### 3.11.13 Time totals of a finished game (Amd 8, D-63, SF-01; DD-DOM-006)

`GameEnd` carries `white_time_used_ms`, `black_time_used_ms` and `total_active_ms` (whole milliseconds, `>= 0`, always present). They are **not** `Fact` fields and cannot be rebuilt by `replay` (facts carry no monotonic time), so the session measures them while the game is live and the `GameEnd` assembler writes them; this crate states the accrual rule once, as a pure function the session calls (the architecture assigns the rule to the domain clock rule, T8 and T11):

| `GameState` (3.10) | Charged to the side to move (`white_time_used_ms` or `black_time_used_ms`) | Added to `total_active_ms` |
|---|---|---|
| `AwaitingMove`, `EngineThinking`, `EngineError` (the clock keeps running, D-15), and `EngineThinking` with `stepping` | yes | yes |
| `DrawOffered` (T8: all clocks stop) | no | **yes** (the session is active, both players are deciding) |
| `Paused` (T11), `Suspended` (T14), a closed app or a crashed process | no | no |
| `Completed`, `Aborted`, `Voided`, `Finalized` | no | no |

Rules: time is charged when it is spent and **never refunded**: a Training takeback drops plies but not the time already spent; a resignation, flag or end after a long think counts the unfinished think up to the instant of the ending fact. Time with the app closed, suspended or paused is excluded (DAT-3). Because `DrawOffered` is added to `total_active_ms` and not to a side, `total_active_ms >= white_time_used_ms + black_time_used_ms`. The same states decide for an untimed game; an untimed game does measure totals: **ASM-10 is closed** (architecture §14, Addendum E, 2026-11-04) on the evidence of 3.11.12 (`Clock::after_move` sets `think_ms = turn_elapsed` for an untimed game too), UT-DOM-014 and DR-DOM-004. The API is `time_accrual(state: &GameState, side_to_move: Side) -> Accrual { side: Option<Side>, total: bool }` and `TimeTotals { white_used_ms, black_used_ms, total_active_ms }` with a saturating `add(accrual, elapsed_ms)`; the session feeds it elapsed monotonic time between state changes (`Stamp`), so the crate reads no clock. **Seeding a resumed game (D-78, ruled under Brian's delegation and ratified by Brian Prascher on 2026-11-04, option A; no new journal field, no change to SF-01):** `TimeTotals::seed_from_facts(&[Fact])` sums `think_ms` per mover over **every** `Move` fact it is given, including plies that a later `Takeback` removed (it reads the journal's facts, not the plies in force of a rebuilt `Game`, because time is never refunded); a `Move` without a `think_ms` adds 0; `Clock` facts are ignored; `total_active_ms` of the seed is the white sum plus the black sum. **Stated loss, part of the definition (accepted by Brian, option A):** after a stop (detach, shutdown, crash) the seed **may omit** (i) the time the side to move had spent on its unfinished turn, because no journal record carries it in a form the seed uses (for a clean stop the `wall_ms` gap to the `Suspend` record could carry it, but the seed does not use it; a crash leaves no such record), and (ii) the time spent in `DrawOffered`: a `Fact` carries no stamp for a draw offer or its answer, so the seed counts none of it, whether the interval was open at the stop or closed earlier. **A resumed game may lose up to one turn of time per stop and is not required to** (Brian's wording): the loss is accepted, not a limit that must not be improved, and a later `seed_from_facts` may recover (i) at a clean stop without changing DAT-3 or any format. The loss is zero for a game that is never stopped. The clock is not part of the totals: it is restored from the `Clock` records (RULE-5, at most 1 s lost). From the seed on, the session adds live time with `time_accrual` and `add` as before. *Narrowing option (D-78 (4)):* the gap can be narrowed later without any format change, because the inputs are in the journal (for a timed game, the fall of the running side's clock between its last `Move` and its last `Clock` record); that is a change to `seed_from_facts` alone and is not made now (increments and takebacks make it a rule with its own tests; an untimed game has no running clock to read, so only the wall times of records could narrow it, which is not exact: see the proposal for Brian). **D-78 is ratified by Brian (option A, 2026-11-04; architecture OQ-28 closed; the proposal is [PROPOSED-D-78-DAT-3-for-Brian.md](PROPOSED-D-78-DAT-3-for-Brian.md), marked decided).**

**Definition of `total_active_ms` and the DAT-3 bounds (desk review m-10, XC-DOM-A8-4; architecture §11.4.14).** `total_active_ms` is the time, in whole milliseconds, during which the game was open in a running app process while its players were deciding: `white_used_ms + black_used_ms` plus the time spent in `DrawOffered`. It excludes `Paused`, `Suspended`, closed-app and crashed time (the table above). A game that is never stopped stores the exact value. For a game that is stopped and resumed, per Player *P*, let **L(P)** be the sum of `think_ms` over every completed turn of *P* in the journal (taken-back plies included) plus the live time of the final segment, and **U(P)** the value a never-stopped run of the same moves and readings gives; the stored per-Player time *T(P)* satisfies **L(P) <= T(P) <= U(P)**, and the stored `total_active_ms` *T* satisfies **L(white) + L(black) <= T <= U(total)**. `total_active_ms >= white + black` still holds. **Open draw-offer interval at a stop:** the seed does not count it (nor any earlier `DrawOffered` time); it lies between L and U like the unfinished turn, and the same "may, not required to" wording applies. Tests assert the bounds only (UT-DOM-123); none asserts equality with L. After a journal has been rebased following damage (store 3.11.3, D-83) the seed counts `think_ms` of every `Move` of the intact run (taken-back plies included) and of the synthesized plies; the time of taken-back plies in the lost part of the file is not counted.

### 3.12 Resource viewpoint

| Resource | Design | Provenance |
|---|---|---|
| Memory per `Game` | O(plies): per ply a `PlyRecord` (SAN, FEN text up to about 100 bytes, numbers), a `PositionKey` and a `Move`; a few hundred bytes per ply | `[INF]`; measure in step 1 |
| Cost of copy-per-command | One `Game` clone per command (architecture §4.8 requires apply-to-a-copy). With a few hundred plies this is on the order of tens of microseconds `ESTIMATE` | Measure with the NFR-8 latency test; if it matters, keep plies in an `Arc`ed persistent vector (two-way) |
| `MAX_PLIES` | 10 000 plies as a guard that returns `GameError::TooLong` (should be unreachable: the fifty-move and repetition rules end games earlier) | `ESTIMATE` |
| `MAX_NODES` | 4096 per `VariationTree` | `ESTIMATE` |
| Roster generation | 64 attempts per index at most; for N up to 25 plus the default 25, quadratic comparison of parameter sets over fewer than a few hundred entries | `[INF]` |
| Time | No wall-clock use inside the crate; `Stamp` values arrive as arguments | |
| Stack | No recursion over game length. `VariationTree` walks are iterative. `to_pgn_nodes` recurses over tree depth, bounded by `MAX_NODES` | CERT-informed |
| Concurrency resources | None. No locks, channels or threads (section 6) | |

---

## 4 Design entities

`Code:` is empty until implementation. "Failure behaviour" is stated for every entity that parses, allocates a growing structure, or can reject input.

### DD-DOM-001 Shared value types
- Type: module `types` | Traces to: PLY-1, PLY-5, ELO-2, GAME-4 | Function: supports F-2.1.1, F-4.1
- Purpose: `GameId(Uuid)`, `PlayerId(Uuid)`, `Mode`, `Matchup`, `PlayerKind`, `Seat`, `Category`, `Track`, `GameResult`, `Outcome`, `EndReason`, `VoidReason`, `GameStatus`, `MonoMs(u64)`, `WallMs(i64)`, `Stamp`, `ClockValues`. Stable text forms in 3.5.
- Failure behaviour: `FromStr` for the stored forms returns a typed error; no panic.
- Rationale: newtypes keep milliseconds, plies and ratings from being swapped. `GameId` and `PlayerId` are UUID newtypes (TR-3, D-40); the store keeps integer ids as internal row keys that never cross its API, the journal, the protocol or an export, because a restore can reuse integer ids. The crate already needs `uuid` for the roster identity, so the policy adds no dependency. `GameSetup`, `Mode`, `Matchup`, `ClockSpec`, `Category` and `Preferences` derive `ts_rs::TS` behind feature `ts` (D-50, OQ-DOM-004). Alternative rejected: keep `PlayerId(i64)` and map at the boundary (needs a mapping entity).
- Verification: UT-DOM-001, UT-DOM-121 | Code: (pending)

### DD-DOM-002 Edge traits
- Type: traits and `SplitMix64` | Traces to: architecture §5.7 row `TimeSource, Rng`, test-strategy "Determinism" | Function: supports F-2.4.1, F-1.6
- Purpose: IFP-DOM-10. `SplitMix64` is a small, fully specified generator (about twenty lines) so the stream is stable for ever. Also `error_pick_seed(GameId, ply) -> u64`, the one function that derives the engine's error-pick seed (TR-12).
- Rationale: the roster must be reproducible after a release (UUIDs are derived from it, D-34). The `rand` crate documents that its standard generator may change between versions `[UNV: not re-read]`, and a dependency is avoided. A published ChaCha-based generator would also be stable; own code was chosen to keep the pure crate small.
- Verification: UT-DOM-002 (golden outputs, `below` bounds), UT-DOM-101, UT-DOM-102 | Code: (pending)

### DD-DOM-003 Clock
- Type: struct | Traces to: RULE-4, RULE-5, GAME-2, ENG-4 (D-15), DAT-3 | Function: F-2.4.1; supports F-2.4.2, F-2.4.3
- Purpose: 3.11.3. Always present; `spec = None` means untimed.
- Failure behaviour: saturating arithmetic; a backwards `MonoMs` gives zero elapsed.
- Rationale: one type for timed and untimed games gives every move a `think_ms` (DAT-3) without a second timer. Time arrives as arguments so tests need no fake clock object. Alternative rejected: the `Clock` owning a `&dyn TimeSource` (hidden input, harder to test and to replay).
- Verification: UT-DOM-010 to 014 | Code: (pending)

### DD-DOM-004 Policy
- Type: functions and enums | Traces to: PLY-5, ANA-1, RULE-2, RULE-3, GAME-2, ENG-5 | Function: F-2.3.1; supports F-3.3
- Purpose: 3.11.5.
- Failure behaviour: total over the product of its inputs; unknown combinations return `Denied`, never panic.
- Rationale: the table form lets a test enumerate the full product of mode × matchup × state × side kinds and lets `cargo-mutants` find untested rows (test-strategy principle 5). `Game::decide` calls `Policy::check` itself, so no caller can bypass it (the gateway and services call the same function).
- Verification: UT-DOM-020 to 024 | Code: (pending)

### DD-DOM-005 Setup validation, slot holders, colours
- Type: functions | Traces to: GAME-1, GAME-4, PLY-1, PLY-5, RULE-8, D-27 | Function: supports F-2.1.1, F-2.1.2
- Purpose: 3.11.6, including the single definition of `StartPosition` (D-64, SF-02).
- Failure behaviour: `SetupError{field, reason}` which `chess-app` maps to `ValidationFailed` (section 5).
- Rationale: computing slot holders here keeps D-27 in one place; `GameSetupService` and `StartGame`'s transaction both use it. Alternative rejected: slot rules inside the service (the architecture warns that a service-level check is racy across processes, the store enforces the key, but the *rule* of who holds a slot is still logic).
- Verification: UT-DOM-025, 026, UT-DOM-115 | Code: (pending)

### DD-DOM-006 Game aggregate
- Type: struct | Traces to: GAME-1 to GAME-4, RULE-1 to RULE-5, NFR-2, NFR-3, D-13, D-33 | Function: F-2.2.4; supports F-2.2.3, F-2.5.x, F-2.6.x
- Purpose: the value held by one `GameSession`: setup, state, current `Position`, `plies: Vec<PlyRecord>`, repetition keys, `Clock`, `pending_offer`, `offer_blocked_for`, `stepping`, resume target, `outcome`, ECO match. The time totals of 3.11.13 are measured by the session with `TimeTotals` and are not part of the `Game` value that `evolve` rebuilds.
- Processing: `decide`/`evolve` (3.11.1); `view` builds the snapshot fields (`allowed_actions` from `Policy`).
- Failure behaviour: every command returns `Result`; a rejected command returns the error and **no** state change (the actor still holds the old `Game`).
- Concurrency: `Send`, not shared; the session actor owns it (D-13).
- Rationale: event sourcing with one reducer is what makes "the journal wins" and idempotent replay checkable by a property test (R-15). Alternative rejected: in-place mutation with a separate "apply journal" function (two code paths drift).
- Verification: UT-DOM-030 to 046, UT-DOM-116, UT-DOM-120, UT-DOM-122, UT-DOM-123 | Code: (pending)

### DD-DOM-007 Game state machine
- Type: enum `GameState` and the transition table of 3.10 | Traces to: architecture §4.3, GAME-2, GAME-4, D-14, D-15, D-30 | Function: supports F-2.5.x, F-2.6.1, F-2.6.4
- Failure behaviour: a command in a state that does not allow it -> `Denied` (from `Policy`) or `GameError::InvalidTransition` for internal inconsistencies.
- Rationale: the sub-states of `InProgress` are explicit because `Policy` rows depend on them (draw reasons, `CancelEngine`). Alternative rejected: derive state from flags.
- Verification: UT-DOM-030 (one test per row T1 to T19) | Code: (pending)

### DD-DOM-008 Termination detection
- Type: function inside `game` | Traces to: RULE-1, RULE-2, RULE-4 | Function: F-2.2.4
- Purpose: 3.11.2.
- Rationale: history-based detection needs the move history `Game` holds; the position questions come from `chess-rules` (FIND-RUL-001). Order in 3.11.2.
- Verification: UT-DOM-031 to 035, UT-DOM-117 | Code: (pending)

### DD-DOM-009 In-play action rules
- Type: functions inside `game` | Traces to: RULE-2, RULE-3, GAME-2, ENG-4, ENG-5, D-33, R-20 | Function: F-2.5.1 to F-2.5.5
- Purpose: 3.11.4.
- Rationale: R-20 (an unanswered h–h offer stops both clocks without limit) is accepted upstream, so no time-out is added here.
- Verification: UT-DOM-036 to 041 | Code: (pending)

### DD-DOM-010 Facts and replay
- Type: enum `Fact`, `ReplayOutcome`, `ReplayError` | Traces to: RULE-5, NFR-2, D-23, R-15 | Function: F-2.6.2, supports F-6.3
- Purpose: 3.11.1. The `Fact` vocabulary, 1:1 with the journal record kinds through `JournalCodec` (FIND-DOM-001 RESOLVED, D-41); replay without implicit rules.
- Failure behaviour: `replay` never panics and reports `applied`; a SAN mismatch with a legal `uci` and a `DrawDropped.by` mismatch are warnings (D-72, SF-22); the terminal re-check reports `terminal` (D-65).
- Verification: UT-DOM-042 to 044, UT-DOM-105, UT-DOM-108, UT-DOM-118, UT-DOM-119, CT-DOM-001, FZ-DOM-001 | Code: (pending)

### DD-DOM-011 EloCalc and rating eligibility
- Type: functions | Traces to: ELO-1, ELO-2, RULE-8 | Function: F-4.1, F-4.2
- Purpose: 3.11.7, IFP-DOM-4.
- Failure behaviour: `EloError::RatingOverflow` on `i32` overflow (not reachable in practice); inputs are integers so no NaN path exists.
- Rationale: integer ratings and `f64` for `E` follow ELO-1 exactly, including "round the change, not the rating". The narrowing cast carries a written suppression reason (SWE-001 ASM-S2).
- Verification: UT-DOM-050 to 058 (mutation-tested) | Code: (pending)

### DD-DOM-012 Category bands
- Type: `Category` | Traces to: ELO-1 (bands), PLY-2, PLY-4 (Q79) | Function: F-4.4
- Rationale: one function for the label so a Training rating cannot reach it (the signature takes the Strict rating by name).
- Verification: UT-DOM-059 (boundary values 599/600, 1199/1200, 2199/2200, 2499/2500, negative, above 2500) | Code: (pending)

### DD-DOM-013 RosterGen
- Type: struct | Traces to: PLY-4, ENG-2, R-2, R-17, D-34 | Function: supports F-1.6
- Purpose: 3.11.8.
- Failure behaviour: `RosterError::{CountOutOfRange, ParameterSpaceExhausted, BoundsInvalid}`.
- Rationale: determinism from `(seed, index, range)` alone, where the range is the pinned constant passed as a plain value (D-46); interleaved index space (FIND-DOM-004).
- Verification: UT-DOM-060 to 066, UT-DOM-109 | Code: (pending)

### DD-DOM-014 Name generator
- Type: functions and static pools | Traces to: PLY-4, PLY-6 | Function: supports F-1.6
- Failure behaviour: none (infinite candidate sequence).
- Verification: UT-DOM-067 | Code: (pending)

### DD-DOM-015 EcoTable
- Type: functions | Traces to: DAT-3, D-20, F-4.6 | Function: F-4.6
- Purpose: 3.11.9. Table data comes from [SDD-chess-rules](SDD-chess-rules.md) (DD-RUL-013).
- Verification: UT-DOM-070 to 072, UT-DOM-112 to 114 | Code: (pending)

### DD-DOM-016 VariationTree
- Type: struct | Traces to: ANA-2 | Function: F-5.2, F-5.3
- Purpose: 3.11.10.
- Failure behaviour: `TreeError::{IllegalMove, Full, NotFound, DeleteRoot, AtFinalPosition, TooDeep}` (*1.0.1:* `TooDeep` added; `AtFinalPosition` is in the error table of section 5 and was missing from this list).
- Verification: UT-DOM-073 to 076 | Code: (pending)

### DD-DOM-017 BoardGrid
- Type: struct and functions | Traces to: CLI-1, CLI-2, UI-3, R-7 | Function: supports F-7.1.1
- Purpose: 3.11.12. Public entry point `BoardGrid::from_fen` (TR-1.6).
- Failure behaviour: `BoardError` for an invalid FEN or an invalid `last_move` text; no panic.
- Rationale: one snapshot suite covers the TUI and plain mode (§6.1 `[OBS architecture.md:876]`). The `Cell` has exactly `{glyph, shade, highlight}` as §5.7 states.
- Verification: UT-DOM-080 to 084 (`insta` snapshots), UT-DOM-104 | Code: (pending)

### DD-DOM-018 Stats aggregation
- Type: functions | Traces to: UI-2, UI-5, PLY-7 (view window), ELO-1 (history check), DAT-3 | Function: F-4.5 (computation), supports F-1.8.3, F-7.3.1
- Purpose: 3.11.11.
- Rationale: a pure fold over rows is testable without a database and gives the empty-state rule one home; settled by TR-7: the domain owns the predicate and the arithmetic, and the SQL views are dropped (D-44; FIND-DOM-002 RESOLVED).
- Verification: UT-DOM-090 to 096 | Code: (pending)

### DD-DOM-019 Error types
- Type: `thiserror` enums: `GameError`, `SetupError`, `Denied`, `ReplayError`, `EloError`, `RosterError`, `TreeError`, `HistoryError`, `BoardError` | Traces to: NFR-9, architecture §8 | Function: all
- Rationale: typed errors mapped to §5.5 in `chess-app` (section 5). Messages are English, carry no names or move lists (NFR-10 log rule) and no paths.
- Verification: UT-DOM-100 | Code: (pending)

### DD-DOM-020 Personality
- Type: struct | Traces to: ENG-2, PLY-4, D-43 | Function: supports F-1.6
- Purpose: the **stored and identity** type of a computer Player's engine parameters: `skill_level: u8`, `depth_limit: u32`, `movetime_ms: u32`, `uci_elo: Option<u32>`, `error_permille: u16` (0 to 1000), `error_multipv: u8` (TR-6).
- Dependencies: none. The engine's own `EnginePersonality` (`error_rate: f64 = permille / 1000.0`) is converted by `personality_to_engine` in `chess-app`; there is no `engine -> domain` edge.
- Failure behaviour: constructors reject `error_permille` above 1000 and `error_multipv` 0 or 1 when `error_permille` is above 0; no panic.
- Rationale: an integer makes the ENG-2 uniqueness check and the store's UNIQUE index compare integers, never floats, and the value is "byte-identical after any number of games". Alternatives rejected: one shared type with an `engine -> domain` edge (D-43); `f64` in the stored type.
- Verification: UT-DOM-062, UT-DOM-111 | Code: (pending)

---

## 5 Error handling, mapped to the architecture catalogue (§5.5)

`chess-app` maps domain errors to protocol codes `[OBS architecture.md:789]`. Nothing from this crate carries internal text.

| Domain error | Where it arises | §5.5 code | Client behaviour (upstream) |
|---|---|---|---|
| `Denied { reason }` | `Policy::check`, `Game::decide` | `Denied{reason}` | Should not happen for a correct client; show the reason |
| `GameError::StalePosition { live_ply }` | `decide(Move)` | `StalePosition{live_ply}` | Refresh from the snapshot |
| `GameError::IllegalMove(reason)` | `decide(Move)` | `IllegalMove{reason}` | Show reason, revert the piece |
| `GameError::NothingToTakeBack` | `decide(Takeback)` | `NothingToTakeBack` | Show "Nothing to take back" |
| `SetupError { field, reason }` | `Policy::check_setup`, `Game::new` | `ValidationFailed{field, reason}` | Highlight the field |
| `GameError::FlagNotFallen` | `decide(Flag)` | none (internal race result; the session ignores it) | Not shown |
| `ReplayError` (including `NotResumed`) with `applied` | `Game::replay` | `JournalUnreadable{game_id, recovered_moves}` (by `SessionRegistry` after comparing with the store) | Report the count, or offer `VoidUnreadableGame` |
| `RosterError::CountOutOfRange` | `RosterGen::generate` | `ValidationFailed{field: count, reason}` | Highlight the field |
| `RosterError::ParameterSpaceExhausted`, `EloError::RatingOverflow`, `GameError::TooLong`, `GameError::InvalidTransition` | internal invariants | `Internal{id}` | Generic message with the id |
| `TreeError` | `VariationTree` | `IllegalMove{reason}` for `IllegalMove`; `ValidationFailed` for `Full`, for `AtFinalPosition` (message: a branch from the final position cannot be saved, CR-9.4) and, *1.0.1,* for `TooDeep` (message: the variation is nested too deeply) | Show the message; the branch can be discarded |
| `BoardError` | `BoardGrid::from_fen` | `Internal{id}` (a front-end passes the snapshot's own FEN and move text, so a failure is a defect) | Generic message with the id |
| `HistoryError` | `check_history` | none (integration check; a test failure or a log entry) | |

`UnfinishedGameExists`, `PlayerHasUnfinishedGames`, `ConfirmationRequired` and the store codes are **not** raised here: they need the store or the confirmation mechanism.

Failure modes owned by this crate, with the control and the test that injects them:

| FM | Failure | Effect | Control | Test |
|---|---|---|---|---|
| FM-DOM-001 | Live game and replayed game diverge | A resumed game differs from the played one (RULE-5) | One reducer; replay equality property | UT-DOM-042 |
| FM-DOM-002 | Flag timer and move message race | Move accepted after expiry, or flag declared with time left | Flag decided from the clock at command time | UT-DOM-013 |
| FM-DOM-003 | Wrong K or wrong track counter | Wrong ratings for ever | Known-value table, per-track counters, mutation testing | UT-DOM-050 to 058 |
| FM-DOM-004 | Training rating changes a computer's label | Wrong opponent category (Q79) | `Category::from_rating` takes the Strict rating; test | UT-DOM-059 |
| FM-DOM-005 | Policy row missing for a new state/action pair | Control shown but rejected, or hidden but allowed | Full-product test, `allowed_actions`/`check` agreement | UT-DOM-020 to 024 |
| FM-DOM-006 | Roster stream or its inputs change after release | Computer UUIDs and parameters change | Golden output test; version tag `v1` in the UUID name; the `UCI_Elo` range is a pinned plain value, never a run-time reading (D-46) | UT-DOM-060, UT-DOM-063 |
| FM-DOM-007 | A takeback leaves stale keys or ECO state | False repetition draw, wrong opening | Truncate keys and recompute ECO; test | UT-DOM-038 |
| FM-DOM-008 | Hostile or corrupt facts in a replay | Panic or illegal state (NFR-3) | Typed errors, no indexing without checks; random-input property test (`proptest`, D-76) | FZ-DOM-001 |
| FM-DOM-009 | Window boundary applied to the wrong Player's view | An opponent loses games against a reset Player (Q76) | `window` only for the own view; seeded test | UT-DOM-093 |
| FM-DOM-010 | `Fact` variants and journal record kinds diverge, or replay depends on an implicit rule | A resumed game differs from the played one (RULE-5) | 1:1 table, no implicit rule, `NotResumed` error; round-trip property FF-3 in `chess-app` | UT-DOM-105, UT-DOM-108 |
| FM-DOM-011 | The two `SplitMix64` copies diverge | Error picks differ between replays (TR-12) | Shared test-vector file, CI diff (FF-8) | UT-DOM-102 |

---

## 6 Concurrency (architecture §4.8)

`chess-domain` has no execution context of its own in the §4.8 table: no thread, task, lock, channel or global mutable state. Its code runs inside the context of its caller:

| Caller context (§4.8) | Domain calls made there | Rule |
|---|---|---|
| `GameSession` actor (tokio task, one per live game) | `Game::decide`, `evolve`, `view`, `Clock`, `Policy` | The actor owns the `Game`; commands are handled one at a time. Calls take microseconds, so they run inline and never `await` |
| Store thread | `rating_track`, `settle`, `Game::replay` (journal recovery), `check_history` | No `await`; no engine or UI call |
| Tokio workers (`PlayerService`, `StatsService`, `GameSetupService`) | `RosterGen`, `aggregate`, `check_setup`, `slot_holders` | Quadratic loops are bounded (3.12); `aggregate` over a long history is O(rows) and may be run with `spawn_blocking` if the row count is large |
| TUI loop | `BoardGrid::from_fen`, `render_text`, `Policy::allowed_actions` | Pure and fast; called from `render` and `update` |

All public types are `Send + Sync` except values holding `&mut dyn Rng` (call-scoped). `TimeSource` requires `Send + Sync`. The ECO table and name pools are immutable statics. Because `Game` is a plain value, "apply to a copy, journal, swap" (§4.8) needs no lock. No lock ordering applies. Determinism: no hidden input, so a result depends only on arguments, which is what makes replay and the property tests meaningful.

---

## 7 Verification mapping (test-strategy.md, architecture §9)

Levels: Unit (`cargo test`), Property (`proptest`, random input on stable Rust; this includes the tests whose IDs keep the historical prefix `FZ-`, D-76), Snapshot (`insta`), Mutation (`cargo-mutants`), Contract (`tests/`, public API only); coverage measured with `cargo-llvm-cov` (D-76). There is no coverage-guided fuzzer and no nightly toolchain (D-76). Targets: at least 90 % line coverage for Elo, clock, policy and parser modules; mutation testing on **Elo and mode policy** `[OBS test-strategy.md "Quality gates"]`. This SDD also recommends mutation runs on `clock` and the termination order, as a cheap strength check. All figures are **not available**: nothing has been run.

| ID | Level | What | Oracle | Requirement |
|---|---|---|---|---|
| UT-DOM-001 | Unit | Stable text forms of `Mode`, `Matchup`, `Track`, `GameStatus`, `EndReason` round trip | table | DAT-3 |
| UT-DOM-002 | Unit | `SplitMix64` golden outputs from the shared vector file; `below(n)` stays in range for n = 1, 2, 2^63 | fixed vectors | PLY-4 |
| UT-DOM-010 | Unit | Clock with fake time: start, stop, switch, increment added after the move, pause and resume do not charge time | scripted `Stamp`s `[OBS requirements.md:461]` | RULE-4 |
| UT-DOM-011 | Unit | Flag deadline value and re-arm after each move; zero never goes negative | table | RULE-4 |
| UT-DOM-012 | Property | `remaining_at_turn_start − turn_elapsed = remaining_now` at every stop | `proptest` | RULE-4 |
| UT-DOM-013 | Unit | A move arriving after expiry yields the flag result and does not apply the move; flag with a bare-king opponent gives a draw | fixtures | RULE-4 |
| UT-DOM-014 | Unit | Untimed game still reports `think_ms`; `restore` from a checkpoint loses at most the checkpoint interval | table | RULE-5, DAT-3 |
| UT-DOM-020 | Unit | **Policy full product:** every action × mode × matchup × state × side kinds against the 3.11.5 table, generated from the table, not hand-listed. *1.0.1 (C-D4, DF-08):* the oracle must not be a copy of the implementation; the independent table `crates/chess-domain/tests/data/policy_independent_table.txt` (rule rows with IDs, first match wins, written from the text of 3.11.4, 3.11.5 and architecture 4.4 and 4.5) is the oracle source, see UT-DOM-129 | table-driven | PLY-5, test-strategy principle 5 |
| UT-DOM-021 | Unit | `allowed_actions` equals the set of actions for which `check` succeeds, for every context | enumerate | PLY-5 |
| UT-DOM-022 | Unit | Strict: no `LiveAnalysis`, no `WhatIf` in progress, no `Takeback`; both allowed after the game ends (`WhatIf`). *1.0.2:* Training `WhatIf` on a live game only in `AwaitingMove` with a human to move (UT-DOM-130) | table | ANA-1, PLY-5 |
| UT-DOM-023 | Unit | The five draw reasons, in the check order of 3.11.4 | table | RULE-2 |
| UT-DOM-024 | Unit | `CancelEngine` only in `EngineThinking` of an h–c game, both modes; voided and finished games deny everything but analysis | table | ENG-5, D-30 |
| UT-DOM-025 | Unit | `check_setup`: Training with h–h or c–c rejected; clock with Training rejected; wrong seat kinds; *1.0.1:* the same Player on both seats with different kinds is refused (`players`, `players_wrong_kind`), in h–c Strict and Training and in both colour orders, while self-play with one kind and a normal h–c game stay allowed; custom clock limits; terminal start FEN | table `[OBS requirements.md:342-348]` | GAME-1, PLY-1, PLY-5 |
| UT-DOM-026 | Unit | `slot_holders` for h–h (two humans, self-play), h–c, c–c (two computers, self-play) | table `[OBS requirements.md:368]` | GAME-4, D-27 |
| UT-DOM-030 | Unit | One test per transition T1 to T19 of 3.10, plus every disallowed pair returns `Denied` | table | architecture §4.3 |
| UT-DOM-031 | Unit | Each termination reason from fixtures: checkmate, stalemate, insufficient material, threefold (including by transposition), fifty-move | FEN + move lists | RULE-1, RULE-2 |
| UT-DOM-032 | Unit | The move that completes the fifty-move count and gives mate ends as checkmate; a blocked-pawn position is **not** drawn | FEN | RULE-1 `[OBS requirements.md:416-417]` |
| UT-DOM-033 | Unit | Precedence when several conditions hold on one move | constructed positions | FIND-DOM-006 |
| UT-DOM-034 | Unit | `Move` with a stale `expected_ply` returns `StalePosition{live_ply}` and changes nothing; illegal move returns `IllegalMove` and changes nothing | script | GAME-3, NFR-3 |
| UT-DOM-035 | Property | Random legal playouts never reach an illegal state; every ended game has exactly one `Ended` fact | `proptest` | NFR-3 |
| UT-DOM-036 | Unit | Takeback bounds: human White (earliest = start), human Black (earliest = after the computer's first move; the next takeback is `NothingToTakeBack`), custom FEN, during a search (one move), after the reply (two moves) | scripts `[OBS requirements.md:445-453]` | RULE-3 |
| UT-DOM-037 | Unit | Takeback removes the moves from `plies`; the fact `Takeback{to_ply}` replays to the same state | script | RULE-3 |
| UT-DOM-038 | Unit | After a takeback the repetition keys and the ECO match equal those of a game that never played the moves | compare | FM-DOM-007 |
| UT-DOM-039 | Unit | Draw offer: refused on the opponent's turn, during a search and during a pending offer; both clocks stop; decline restarts the same side; repeat offer blocked until the offerer moves; acceptance gives `DrawAgreed`; engine failure drops the offer | script `[OBS requirements.md:437-443]` | RULE-2 |
| UT-DOM-040 | Unit | Pause, step (exactly one move, back to Paused), resume, abort in c–c; none in other matchups | script | GAME-2 |
| UT-DOM-041 | Unit | Resign: loss for the resigning side, h–h either side, self-play resign, refused in c–c; abort refused in human games; `Void(Reset)` refused in c–c | script | RULE-2, GAME-4 |
| UT-DOM-042 | Property | `replay(facts)` equals the live game for random command scripts; replay twice is equal | `proptest` | RULE-5, R-15 |
| UT-DOM-043 | Unit | Suspend and resume: clocks frozen, offer to a human survives, offer to a computer is dropped, `EngineThinking` resumes as `AwaitingMove` | script | D-14, architecture §4.3 note |
| UT-DOM-044 | Unit | `replay` stops at a bad fact and reports `applied` and the error (wrong ply, illegal move, SAN mismatch, second `Start`, a fact after `Suspend` that is not `SuspendResume`) | corrupt fact lists | DAT-7, §5.5 `JournalUnreadable` |
| UT-DOM-045 | Unit | EngineError keeps the side to move's clock running | script | ENG-4, D-15 |
| UT-DOM-046 | Unit | `view` returns `allowed_actions`, per-ply FEN/SAN and `ClockSync` consistent with the state | table | architecture §5.1 |
| UT-DOM-050 | Unit | `expected_score` equal ratings 0.5; +200 gives 0.7597469266; +400 gives 0.9090909091; the two scores sum to 1 within 1e-9 | hand values `[OBS requirements.md:683]` | ELO-1 |
| UT-DOM-051 | Unit | **Exact integer deltas**, no tolerance: 1200 v 1200 K 32 win +16/−16, draw 0/0, loss −16/+16; K 40 for A and 32 for B, A wins +20/−16; 1400 v 1200 K 32: win +8/−8, draw −8/+8, loss −24/+24 | ELO-1 table | ELO-1 |
| UT-DOM-052 | Unit | `round_half_away` directly: 0.5→1, −0.5→−1, 1.5→2, −1.5→−2, 2.4→2, −2.6→−3 | ELO-1 table | ELO-1 |
| UT-DOM-053 | Unit | K switches after exactly 30 rated games on a track (game 30 uses 40, game 31 uses 32); the two tracks are independent (31 Strict and 0 Training gives K 32 Strict and 40 Training) | table | ELO-1 (Q78) |
| UT-DOM-054 | Property | `abs(delta) <= K`; delta has the sign of `S − E` or is 0; equal Ks give exactly opposite deltas; ratings stay integers | `proptest` | ELO-1 |
| UT-DOM-055 | Unit | `rating_track`: Training game gives Training, Strict gives Strict; unrated for self-play, custom start, imported, aborted c–c, voided; a resignation is rated as a loss; takeback does not change it | table | ELO-2 |
| UT-DOM-056 | Unit | No clamping: rating above 2500 and below the start value | table | ELO-1 |
| UT-DOM-057 | Unit | A Training game changes only Training inputs; the Strict `RatedSide` is never read | spy type | ELO-2 |
| UT-DOM-058 | Mutation | `cargo-mutants` on `elo` and `policy` with zero surviving mutants as the target; survivors are reported, not hidden | tool output (not available) | quality gate |
| UT-DOM-059 | Unit | Category bands at 599/600, 1199/1200, 2199/2200, 2499/2500; baselines strictly increasing; a Training change cannot alter a label | table | ELO-1, PLY-4 |
| UT-DOM-060 | Unit | Roster determinism: same seed gives byte-identical 25 `ComputerPlayerSpec`s; golden file for the default seed | golden | PLY-4, ENG-2 |
| UT-DOM-061 | Unit | UUID stable and derived from `(seed, index)`; different indices differ; the name string format is pinned | golden | D-34 |
| UT-DOM-062 | Unit | Parameters inside class bounds; no two sets identical across 25 default plus 100 generated; bounds data valid | table | ENG-2 |
| UT-DOM-063 | Unit | `uci_elo` is `Some` only for classes whose baseline lies in the passed `UciEloRange`, and then lies inside it; a range that contains no class baseline gives all `None`. Test ranges are chosen relative to the class baselines, never the engine's real range | table | ENG-2 (CR-3), D-46 |
| UT-DOM-064 | Unit | Starting ratings on both tracks equal the class baseline | table | ELO-1, PLY-4 |
| UT-DOM-065 | Unit | `generate` counts 1, 5, 25 succeed, 0 and 26 are rejected; indices continue from `first_k` | table | PLY-4 (TBD-31) |
| UT-DOM-066 | Unit | A taken name (human named like the next candidate, archived Player) is skipped; the suffix sequence never ends | fixture | PLY-4 `[OBS requirements.md:262]` |
| UT-DOM-067 | Unit | Every pool name passes the PLY-6 rules | enumerate | PLY-6 |
| UT-DOM-070 | Unit | ECO: a known opening gives its code and name; deepest named position wins; *1.0.1:* a transposition to a **named** final position gives the same result as the direct order (the two Ruy Lopez move orders are the fixture), and two orders to an unnamed position may differ (the `d4 Nf6 c4 e6` / `c4 e6 d4 Nf6` pair above); an unnamed game gives `None` | list `[OBS requirements.md:608]` | DAT-3 |
| UT-DOM-071 | Unit | Imported PGN with an `ECO` tag that agrees with the table keeps the tag code and takes the name from the table; without a tag both come from the table; tag present and the table finds nothing keeps the tag code with an empty name (CR-9.8). `classify_import` returns the right variant for each of the five cases (agree, mismatch, tag only, table only, neither), including lowercase and padded tags (`c60`, ` C60 ` normalise to `C60`) and malformed tags (`XYZ`, `F00`, `A0`, empty), which count as no tag | table | DAT-3, CR-9.8, CR-9.12 |
| UT-DOM-112 | Unit | `resolve`: mismatch with `KeepPgn` gives the file's code and an empty name; with `KeepTable` gives the table's code and name; with no choice returns `EcoUnanswered`; `KeepPgn` on a lowercase tag stores the upper-case code; every non-mismatch variant ignores the choice and gives the values of the IFP-DOM-6 table | table | DAT-3, CR-9.12, CR-9.13 |
| UT-DOM-113 | Property | For any tag and classification, `resolve` never panics; the result code is always the normalised tag's or the table's, never a third value, and is always `A00` to `E99`; `KeepTable` on a mismatch equals `TableOnly` | `proptest` | DAT-3, CR-9.12 |
| UT-DOM-114 | Unit | CR-9.11: a custom-start game that transposes into a named position gets that position's code and name; a custom FEN that is itself a named position is classified at ply 0 and stays classified after a takeback to ply 0; a custom start with no named position gets none; a game whose start FEN equals the standard start position is classified exactly as the same game without a custom start | table | DAT-3, CR-9.11 |
| UT-DOM-072 | Unit | ECO works with networking disabled (no I/O in the crate, shown by the dependency check) | CI | PLAT-3 |
| UT-DOM-073 | Unit | `VariationTree`: add, navigate back and forward, branch again, delete a subtree, same move twice reuses the node, ids stay valid after delete | table | ANA-2 `[OBS requirements.md:855]` |
| UT-DOM-074 | Unit | Illegal what-if move rejected; the original game is untouched (value semantics) | table | ANA-2 |
| UT-DOM-075 | Unit | `to_pgn_text` then `from_pgn_text` gives the same tree; the text is valid PGN variation text | round trip with [SDD-chess-rules](SDD-chess-rules.md) UT-RUL-022 | ANA-2 |
| UT-DOM-076 | Unit | `MAX_NODES` returns `Full` | table | resource |
| UT-DOM-080 | Snapshot | `BoardGrid` text for each style (Plain, Unicode, Ansi, NoColor) in both orientations, with last move, check and rewound highlights | `insta` | CLI-2, UI-3 |
| UT-DOM-081 | Unit | Labels A to H and 1 to 8 on all four sides, flipped with the orientation | table | CLI-2 |
| UT-DOM-082 | Unit | `NoColor` and `Plain` output contains no ESC byte; `Ansi` does | scan | UI-4 (CLI `NO_COLOR`) |
| UT-DOM-083 | Unit | Every rendered square is exactly 3 columns in every style | scan | R-7 |
| UT-DOM-084 | Unit | Grid for the start position matches the standard layout for both orientations | table | CLI-2 |
| UT-DOM-090 | Unit | Aggregates on seeded rows equal hand-computed totals: W/L/D, by colour, by mode, by opponent and category, average length in moves and time | seeded rows (test-strategy "Reference data") | UI-2, UI-5 |
| UT-DOM-091 | Unit | Self-play, custom-start, aborted, voided, unfinished and imported games are not counted (`aggregate` applies `counts_in_aggregates` itself; rows are not pre-filtered by the store) | table | UI-2, D-44 |
| UT-DOM-092 | Unit | Empty state: counts 0, means `None`, series has the baseline point | table | UI-2 (CR-4.15) |
| UT-DOM-093 | Unit | Reset window: the reset Player's own view drops older games; the opponent's view (window `None`) keeps them | seeded rows | PLY-7, Q76 |
| UT-DOM-094 | Unit | `check_history` accepts a valid series with a reset point and rejects a gap or a wrong sum | table | ELO-1 |
| UT-DOM-095 | Unit | Average length uses full moves (⌈plies/2⌉): 1 ply gives 1, 2 plies 1, 3 plies 2 | table | UI-2 |
| UT-DOM-096 | Unit | Output order is deterministic | repeat | |
| UT-DOM-100 | Unit | Every error variant renders a non-empty message with no name, move list or path | enumerate | NFR-9, NFR-10 |
| UT-DOM-101 | Unit | `error_pick_seed(game_id, ply)` is deterministic, differs for different `(game_id, ply)` pairs, and is a single function (no second derivation in the app) | golden values from the first implementation | TR-12 |
| UT-DOM-102 | Unit | The `SplitMix64` vector file in this crate is byte-identical to the engine's (CI diff) | file compare | FF-8 |
| UT-DOM-103 | Unit | `ClockSpec::from_minutes_plus_seconds` and `from_seconds`: presets, `5+0` is 300 s base, PGN `TimeControl` seconds map directly, limit edges of TBD-34 | table | RULE-4, XC-23 |
| UT-DOM-104 | Unit | `BoardGrid::from_fen`: invalid FEN and invalid `last_move` text return `BoardError`; a valid UCI `last_move` sets the two highlights; no rules type appears in the public signature | table | CLI-2, XC-12 |
| UT-DOM-105 | Unit | Replay of `Suspend` then a `Move` without `SuspendResume` is `NotResumed`; an interrupted journal reports `interrupted`; `decide(Suspend)` with an offer to a computer pending emits `DrawDropped{by, cause = Suspend}` before `Suspend`, and `decide(EngineFailed)` with an offer pending emits `DrawDropped{cause = EngineFailure}`; `decide(Suspend)` then `decide(SuspendResume)` on an interrupted replay yields a game equal to the one played (D-58); no other command emits `DrawDropped` | corrupt and crash fact lists | D-41, RULE-5 |
| UT-DOM-106 | Unit | `check_player_action`: computer rename, archive and reset give `computer_player`; archiving the selected Player gives `active_player`; `UseAsSide` for an archived Player gives `archived_player`; no `game_open` reason exists | table | PLY-4, XC-17 |
| UT-DOM-107 | Unit | `saved_line` returns the anchor ply and text for a branch from a position before the last ply and `TreeError::AtFinalPosition` after the last ply | table | ANA-2, CR-9.4 |
| UT-DOM-108 | Unit | Every `Fact` variant is listed in the 1:1 table; the count of record kinds equals the architecture §7.6 list plus the two new kinds | exhaustive match | D-41 |
| UT-DOM-109 | Unit | `first_k_after(category, &stored)`: an empty slice gives 0; a slice with no index of the class gives 0; a slice mixing several classes gives one more than the largest *k* of the requested class only; an unsorted slice gives the same result; indices stay in the class | table | PLY-4, D-46 |
| UT-DOM-110 | Unit | `Orientation` and `BoardStyle` names are exactly `White`/`Black` and `Plain`/`Unicode`/`Ansi`/`NoColor` | table | XC-12 |
| UT-DOM-111 | Unit | `Personality`: `error_permille` above 1000 rejected; equality is integer equality; every value 0 to 1000 round-trips through the `f64` conversion that `chess-app` performs (the exactness test itself lives in `chess-app`) | table | ENG-2, D-43 |
| UT-DOM-115 | Unit | `StartPosition::from_fen` (D-64, SF-02): the standard FEN gives `Standard`; the same placement with another halfmove or fullmove number gives `Custom`; another castling rights set gives `Custom`; another en passant square: *1.0.1:* `parse_error`, neither `Standard` nor `Custom` (the standard placement accepts no en passant square; XC-DOM-A8-5 resolved); another placement gives `Custom`; `Custom` has `custom_start` true and `rated = 0`; `Standard` has a null `start_fen`; the four starts of BP-005 give the expected `custom_start`, `rated` and statistics predicate; **drift guard (SF-02):** the seven-row table defined once in UT-RUL-031 row (5) (inputs from the one source file named there; the standard FEN plus one variant per FEN field: placement, side to move, castling, en passant square, halfmove clock, fullmove number, each differing in exactly that field); the standard FEN gives `Standard` and the placement, side to move, castling-rights, halfmove clock and fullmove number variants give `Custom`; **the en passant row has the expected result `parse_error`** (1.0.1, A-D7; the "pending XC-DOM-A8-5" wording of 0.4.x is superseded); only the inputs are shared with `chess-rules`, whose expected results are tags kept or dropped; so the two six-field lists cannot change apart without a red case | table | RULE-8, D-64 |
| UT-DOM-116 | Unit | `decide(Suspend{cause})` for `Detach`, `Shutdown`, `Recovered` emits `Suspend` with that cause (and `DrawDropped` first when an offer to a computer is pending); replay accepts every cause and the resume target does not depend on it; recovery of an interrupted game uses `Recovered` (SF-21) | script | D-14, D-58, SF-21 |
| UT-DOM-117 | Unit | Terminal re-check (D-65): a replayed journal that ends with a `Move` into checkmate, stalemate, a dead position, a threefold repetition or the fifty-move draw and no `Ended` gives `terminal = Some(outcome)` and `interrupted = false`; `decide(ResolveTerminal)` emits the `Ended` fact with the same reason as live play (`Game::pending_termination` equals the order of 3.11.2); on a non-terminal position `ResolveTerminal` is `state_not_allowed`; no `Suspend` or `SuspendResume` is needed or emitted | scripted corrupt journals | RULE-1, RULE-5, D-65 |
| UT-DOM-118 | Unit | SAN policy (D-72): a `MoveCheck` with a different SAN and a legal `uci` gives `ReplayWarning::SanMismatch` and the recomputed SAN and `fen_after`; an illegal `uci` is `ReplayError::Illegal`; a `fen_after` that differs with an identical SAN is `ReplayError::FenMismatch`; a `fen_after` and a SAN that both differ is `ReplayError::FenMismatch` (D-79 (3)); a SAN-only difference with equal positions is the warning; an unparseable recorded `fen_after` is `FenMismatch`; a difference in the en passant square alone is neither asserted to be an error nor asserted to be accepted by this clause: fixtures (a) and (b) say which case holds and what waits for step-1 code `[UNV: chess-rules FEN type, XC-DOM-A8-5]`; no `MoveCheck` means no comparison. **Fixture required before the domain code is accepted (OQ-16 desk review F-07, G1; architecture Addendum E):** (a) **No capture possible:** a journal of 1.e4 from the standard start (no black pawn on d4 or f4, so no en passant capture exists and `e3` and `-` describe the same position); the recorded `fen_after` is fed once with the en passant square written (`e3`) and once with `-`; **Expected result pending XC-DOM-A8-5** (the same marker as UT-DOM-115): with a comparison of the parsed position, an en passant square that no capture can use is dropped and both spellings equal the computed position (no `FenMismatch`); with a comparison of the raw FEN token, `-` against a writer that emits `e3` gives `FenMismatch`. This SDD does not choose; the fixture is run at step 1 and its result is recorded in 3.11.6 and in XC-DOM-A8-5, and the test is accepted only when the recorded result agrees with the writer's spelling. (b) **Capture possible:** a journal of 1.a3 d5 2.a4 d4 3.e4 (after 3.e4 the black pawn on d4 can capture on e3 en passant, so `e3` and `-` are different positions); the recorded `fen_after` with `e3` gives no error, and the same `fen_after` with `-` gives `ReplayError::FenMismatch` (`-` says no capture exists, which is false). **Pass criterion for (b), required whichever way XC-DOM-A8-5 closes:** a normalisation that drops the en passant field altogether, or that treats `e3` and `-` as equal when a capture exists, is not allowed and makes (b) fail (`[INF]`, reasoned from the chess rule and from the `PositionKey` rule in the rules SDD; asserted when the step-1 code runs, not before). (c) A recorded `fen_after` that differs in any other field must still give `FenMismatch`. The fixture does not say which spelling the `chess-rules` writer produces (that is XC-DOM-A8-5, open) | table | D-72, DAT-7 |
| UT-DOM-119 | Unit | `DrawDropped.by` that differs from the pending offerer gives `ReplayWarning::DrawDroppedBy` and replay continues with the pending side (SF-22); `Ended` followed by `Voided` replays to `Voided` (T18 from `Completed`, D-67 (v)); `Voided` after `MarkFinalized` is rejected | corrupt fact lists | SF-22, D-67, D-69 |
| UT-DOM-120 | Unit | Transition table rows T14 (with `cause`) and T18 (including the replay-only row from `Completed`; `decide(Void)` from `Completed` is rejected) | table | D-14, D-30, D-69 |
| UT-DOM-121 | Unit | `EndReason::journal_code` and `from_journal_code` round trip for the nine `GameEnd` reasons of 3.5 (SF-15), the spellings are exactly the architecture's list; an unknown code, and `aborted`, `voided by reset` or the `GAME.termination` spellings, are errors; `VoidReason` journal strings `reset` and `unreadable` round trip and others are errors (SF-10); `ClockSpec` text form `300+0` round trips and `05+0`, `5 + 0`, `+5` are rejected (SF-11) | table | SF-10, SF-11, SF-15 |
| UT-DOM-122 | Unit | `time_accrual` table of 3.11.13 for every `GameState`; `TimeTotals::add` saturates; a takeback does not refund time; `DrawOffered` adds to `total_active_ms` only, so `total_active_ms >= white + black` over random state sequences (`proptest`); `seed_from_facts` (D-78) sums `think_ms` per mover over every `Move` fact, taken-back plies included, ignores `Clock` facts, gives `total_active_ms` = white + black, and a `Move` without `think_ms` adds 0 | table, property | DAT-3, D-63, SF-01, D-78 |
| UT-DOM-123 | Unit | Bounds, not equality (D-78 ratified, option A; architecture §11.4.14): over a generated fact sequence with N stops, the seeded totals plus the live segments give per-Player *T(P)* and `total_active_ms` *T* that satisfy **L(P) <= T(P) <= U(P)** and **L(white) + L(black) <= T <= U(total)**, where L(P) is the sum of `think_ms` of every completed turn of *P* (taken-back plies included) plus the live time of the final segment and U is the value a never-stopped replay with the same fake `TimeSource` readings gives. The test **accepts** a shortfall of up to the unfinished turn at each stop (and `DrawOffered` time) and **does not require** one: a variant seed that also adds the clean-stop `wall_ms` gap passes the same assertions, and no assertion equals the lower bound; a sequence with no stop gives *T(P)* = U(P) exactly | property | DAT-3, D-78 |
| UT-DOM-124 | Unit | Draw-offer time in the totals (XC-DOM-A8-4, m-10): `DrawOffered` adds to `total_active_ms` and to neither side; `seed_from_facts` of a journal that holds a closed `DrawOffer` interval and one open at the stop counts neither, so `total_active_ms` of the seed equals white + black exactly; after the resume the live total is >= white + black; the result lies within the UT-DOM-123 bounds | table | DAT-3, D-78 |
| UT-DOM-125 | Unit / property | **Added 1.0.1 (B5, D-94, C-D2).** Finals clocks are not journaled: (1) 10 s base, flag at 11 s: live White 0 ms, replay 10 000 ms, `journal_eq` true; (2) 5+0, a resignation at 201 s: live and replayed clocks differ, `journal_eq` true; (3) the ending step carries only `GameEnd`, no `Clock` fact; (4) `journal_eq` still tells apart a changed `think_ms`, a changed outcome and a missing ply in a finished game (test `ut_dom_042_b5_journal_eq_still_compares_think_time_outcome_and_plies_of_a_finished_game`, renamed in the re-check because it does not compare every other field); (4a) *re-check RC-02:* with a `Clock` fact inserted before `Ended`, its content is applied on replay (replayed White remaining differs from live), a different running side and a dropped fact are still `journal_eq` true, and a different clock spec (6+0 against 5+0) is false (`ut_dom_042_rc_02_a_finished_game_compares_the_clock_spec_but_no_remaining_time`); (5) while the game runs a changed journaled clock fails `journal_eq`; (6) a finished game still compares the clock **spec** (unit test in `game.rs`). The property of UT-DOM-042 keeps asserting `journal_eq` | `tests/replay.rs` (`ut_dom_042_b5_*`, 5 tests), `src/game.rs` unit test | RULE-5, D-94 |
| UT-DOM-126 | Unit | **Added 1.0.1 (A-D2, desk review D2).** A `Clock` fact after `Completed`, `Finalized`, `Aborted` and `Voided` is ignored through `evolve` and `replay` (nothing changes, the clock is not restored); in a live state it still restores the checkpoint; an `Ended` outcome that contradicts the position (checkmate on the start position) replays as recorded | `tests/replay.rs` (`ut_dom_044_d2_*`, 3 tests) | RULE-5, DAT-7 |
| UT-DOM-127 | Unit | **Added 1.0.1 (A-D5, desk review D7).** `VariationTree::play`: depth 64 accepted and 65 refused with `TooDeep`; a tree built at the maximum, with a main continuation below the deepest node, exports and round-trips through `from_pgn_text` to equal text; repeated attempts past the limit keep the tree exportable; deleting a first child makes room again; text nested 65 deep read by `from_pgn_text` is `BadText`; `TooDeep` renders a plain message | `tests/variation.rs` | ANA-2 |
| UT-DOM-128 | Scenario | **Added 1.0.1 (A-D3 (f), T4a).** `EngineFailed` in an h–c `DrawOffered` drops the offer with a `DrawDropped` fact (`cause = EngineFailure`) and the game returns to `AwaitingMove`; in an h–h `DrawOffered` the command is refused and the offer stays | `tests/policy_independent.rs` (`fd6_f_*`) | RULE-2, ENG-4 |
| UT-DOM-129 | Table | **Added 1.0.1 (C-D4, DF-08).** The independent policy table (`tests/data/policy_independent_table.txt`, 122 lines with rule rows and IDs) and a generic interpreter with no policy knowledge: 9 900 contexts, 9 648 compared (252 are `MakeMove{Engine}` with `by` not the mover, which the text leaves open, PD-1), `Policy::check` (verdict and reason) and `Policy::allowed_actions` agree in every compared case; changing three table rows makes the comparison fail (36, 48 and 18 differences), so the comparison is live; a row that decides no case fails a test. **Disclosed limit:** the table's author had read the F-D6 list and the first lines of the old oracle, so it is independent of the implementation body but not blind to F-D6 `[OBS step1-domain-conditions-evidence.md section 4]` | `tests/policy_independent.rs`, 5 tests | PLY-5, test-strategy principle 5 |
| UT-DOM-130 | Unit | **Added 1.0.2 (R-1, R-2, PD-2; D-98 to D-100).** `ut_dom_027_r_1_select_clock_is_state_not_allowed_in_every_started_state_and_mode` (every unfinished context; absent from `allowed_actions`; finished games give `voided` or `game_over`); `ut_dom_027_r_1_started_games_never_list_select_clock_and_setup_clock_rules_are_unchanged` (Strict h-h, Strict h-c and Training games from `Game::new`; `check_setup` Training with a clock is `Clock/TrainingUntimed`); `ut_dom_028_r_2_...` (all six unfinished states, both sides to move, agreement with `allowed_actions`, Strict `strict_mode` including `Suspended`, finished unconditional in both modes including `Voided`); `ut_dom_029_pd_2_...` (`RespondDraw` by the wrong side or actor is `state_not_allowed`). The independent table changed with the decisions (`FD6d-1` removed, `A-WI3` narrowed to `mode=T state=A tomove=H`, `A-SC2` replaced by `A-SC1` (`SelectClock` gives `state_not_allowed`); 61 non-comment rows); the context counts quoted in UT-DOM-129 predate this change and were not re-stated `[UNV]`. `[RAN by the software engineer, 2026-11-09: 232 domain tests passed; `Policy::check` and `Policy::allowed_actions` scoped mutation run 77 mutants, 72 caught, 0 missed, 5 unviable; `policy.rs` 100 % of 273 lines, crate 98.90 % lines; not re-run for this edit]`. The same disclosed limit as UT-DOM-129 holds: the table is independent of the implementation body, not of the readings text | `tests/policy.rs`, `tests/policy_independent.rs` | PLY-5, ANA-1, ANA-4, GAME-1, RULE-2, RULE-4 |
| UT-DOM-131 | Unit | **Added 1.0.3 (D-159); planned.** c-c `RespondDraw` across all unfinished states, both sides and both actors, and `allowed_actions` | table | PLY-5, DD-DOM-004 |
| UT-DOM-132 | Unit | **Added 1.0.3 (D-159); planned.** Replay rejects a c-c `DrawOffer` fact, both offerers, and keeps the valid prefix | table | PLY-5, DD-DOM-004 |
| FZ-DOM-001 | Property (`proptest`, random input; ID kept, the `FZ` prefix is historical) | `Game::replay` on arbitrary and random-legal fact sequences (including arbitrary `MoveCheck` values): no panic, `applied` ≤ length, any returned game passes its own invariants, `ReplayOutcome.terminal` and `error` are never both set. **Accepted loss (D-76):** random generation reaches narrow, deep sequences less often than a coverage-guided fuzzer, so the evidence for NFR-3 is these properties plus the soak and perft tables | `proptest` | NFR-3, FM-DOM-008 |
| CT-DOM-001 | Contract | The `Fact` variants equal the 1:1 table of 3.11.1 (exhaustive match in a test); the JSON shape of the six `ts` types is stable (snapshot) and unknown fields are rejected on `GameSetup`; the store round trip (FF-3) is in `chess-app` | `insta` | RULE-5, D-50 |
| CT-DOM-002 | Contract | Consumers build against the public API only: `chess-store` calls `settle`, `chess-app` calls `Game` and `Policy` | workspace build | §3.2 |
| CT-DOM-003 | Contract | `cargo tree -e normal,build -p chess-domain` lists no `tokio`, `rusqlite`, `rand` or time crate (dev-dependencies excluded; with `proptest` as a dev-dependency plain `cargo tree` would show `rand`, `[RAN dependency-lookup-step1.md E11]`) | `cargo tree -e normal,build` | principle 2 |
| CI-DOM-001 | CI | Lint with warnings as errors; `cargo-deny`; no `unsafe` | | SWE-001 §6 |

Not run: every test above. No code exists. Test names will carry requirement IDs (test-strategy principle 4).

---

## 8 Requirement-to-design traceability

| Requirement / function | Design entities | Verification |
|---|---|---|
| PLY-5 modes; F-2.3.1 | DD-DOM-004 | UT-DOM-020 to 024, UT-DOM-128, UT-DOM-129, UT-DOM-130, UT-DOM-131, UT-DOM-132 |
| PLY-1, GAME-1; F-2.1.1 | DD-DOM-005 | UT-DOM-025 |
| GAME-4, D-27 (slots); F-2.1.2 | DD-DOM-005, 006, 007 | UT-DOM-026, 041 |
| GAME-2 pause, step, abort | DD-DOM-007, 009 | UT-DOM-040 |
| GAME-3 stale ply (rewind is client-side) | DD-DOM-006 | UT-DOM-034 |
| RULE-1, RULE-2 termination; F-2.2.4 | DD-DOM-008 | UT-DOM-031 to 035 |
| RULE-2 draw offer, resign | DD-DOM-009 | UT-DOM-023, 039, 041 |
| RULE-3 takeback | DD-DOM-009 | UT-DOM-036 to 038 |
| RULE-4 clocks; F-2.4.1, F-2.4.2 | DD-DOM-003, 008 | UT-DOM-010 to 014 |
| RULE-5 resume (replay), NFR-2 (incl. D-65 terminal re-check, D-72 SAN policy, SF-22) | DD-DOM-006, 008, 010 | UT-DOM-042 to 044, UT-DOM-117 to 119, UT-DOM-125, UT-DOM-126, CT-DOM-001, FZ-DOM-001 |
| RULE-8 custom start unrated; D-64 one definition of custom start | DD-DOM-005, 011 | UT-DOM-055, UT-DOM-115 |
| ENG-4 / D-15 clock keeps running in EngineError | DD-DOM-007 | UT-DOM-045 |
| ENG-5 CancelEngine policy | DD-DOM-004 | UT-DOM-024 |
| ANA-1 no analysis in Strict play | DD-DOM-004 | UT-DOM-022 |
| ELO-1; F-4.2 | DD-DOM-011 | UT-DOM-050 to 058, 094 |
| ELO-2; F-4.1 | DD-DOM-011 | UT-DOM-055, 057 |
| PLY-4 label and roster; F-4.4, F-1.6 | DD-DOM-012, 013, 014 | UT-DOM-059 to 067 |
| ENG-2 parameter bounds and uniqueness | DD-DOM-013 | UT-DOM-062, 063 |
| PLY-2 starting rating from category | DD-DOM-012, 013 | UT-DOM-064 |
| DAT-3 time accounting, ECO; F-4.6 | DD-DOM-003, 006, 015 | UT-DOM-014, 070 to 072, 122, 123, 124 |
| ANA-2 variations; F-5.2, F-5.3 | DD-DOM-016 | UT-DOM-073 to 076 |
| CLI-2 coordinates, UI-3 CLI styles, CLI-1 board panel | DD-DOM-017 | UT-DOM-080 to 084 |
| UI-2, UI-5 statistics; F-4.5 | DD-DOM-018 | UT-DOM-090 to 096 |
| PLY-7 reset view window, void | DD-DOM-007 (T18), 018 | UT-DOM-041, 093 |
| NFR-3 no illegal state | DD-DOM-006, 008 | UT-DOM-034, 035, FZ-DOM-001 |
| NFR-9 messages | DD-DOM-019 | UT-DOM-100 |
| TR-3 identity, TR-6 `Personality`, TR-12 seed (D-40, D-43, D-46) | DD-DOM-001, 002, 020 | UT-DOM-101, 102, 111 |

Reverse check (design without a driver): `MAX_PLIES`, `MAX_NODES` and the attempt cap are CERT-informed resource bounds; the `Fact` additions `DrawDropped` and `SuspendResume` are driven by RULE-2 (offer dropped) and D-14 (suspend/resume) and are decided by D-41 (FIND-DOM-001 RESOLVED); `StartPosition` is driven by D-64, `SuspendCause` by SF-21, `ResolveTerminal` and `pending_termination` by D-65, `MoveCheck` and `ReplayWarning` by D-72 and SF-22, `TimeTotals` by D-63 and SF-01; `Policy::check_player_action` is driven by the catalogue reasons `computer_player`, `active_player` and `archived_player` and by PLY-4 (FIND-DOM-008 RESOLVED); `first_k_after` is driven by D-46. No orphan entity.

---

## 9 Design decisions and rationale

| ID | Decision | Alternatives rejected | Why | Door |
|---|---|---|---|---|
| DR-DOM-001 | `Game` is an event-sourced value: `decide` produces facts, `evolve` is the only mutator | Mutating methods plus a separate journal-apply function | One code path for live and replay; makes R-15 a property test | Two-way |
| DR-DOM-002 | `Game::decide` calls `Policy::check` itself | Callers check, then call `Game` | A front-end or service cannot bypass the table (principle 1, §4.4) | Two-way |
| DR-DOM-003 | Time passed as `Stamp` arguments; `TimeSource` is only the trait callers use to produce it | `Clock` owning a time source | No hidden input; replay needs none | Two-way |
| DR-DOM-004 | One `Clock` type for timed and untimed games | Separate timers | Every move gets `think_ms` (DAT-3) | Two-way |
| DR-DOM-005 | A move after expiry becomes the flag result | Apply the move, then flag | Result independent of message order | Two-way |
| DR-DOM-006 | Exact integer Elo with `f64` `E`, rounding the change | Fixed-point integer `E` table | Matches ELO-1 text and its test vectors exactly | Two-way (code) |
| DR-DOM-007 | Interleaved roster index `5·k + class` | Global counter per request | Cross-install identity (FIND-DOM-004) | **One-way once released (D-34)** |
| DR-DOM-008 | Parameter uniqueness checked against lower indices recomputed from the seed | Check against the store | Two installs agree; no store dependency in a pure crate | One-way once released |
| DR-DOM-009 | Own `SplitMix64`, duplicated in the engine with shared vectors | `rand` or `rand_chacha`; a shared crate; an `engine -> domain` edge | Stability, no dependency, no new edge (TR-12, D-31 rejected) | One-way once released |
| DR-DOM-010 | Stats as a pure fold over rows; the domain owns the predicate | SQL views; SQL plus a duplicate domain function | Testable without a database; one home for predicate and empty-state rule (D-44, FIND-DOM-002 RESOLVED) | Two-way |
| DR-DOM-011 | `BoardGrid` cells carry a resolved `glyph` per style | Cells carry pieces only | §5.7 says `{glyph, shade, highlight}` | Two-way |
| DR-DOM-012 | End-reason order: checkmate, stalemate, dead position, threefold, fifty-move | Any other order | Only the first rule is upstream; the rest is confirmed as SE interpretation Q-SE-4 and tested | Two-way |
| DR-DOM-013 | `GameId` and `PlayerId` are UUID newtypes | Integer ids with a mapping entity | One identity policy outside the store (D-40) | Two-way now, one-way at release |
| DR-DOM-014 | One `Fact`, one journal record kind; no implicit replay rule | Implicit-resume fallback | Replay has one interpretation (D-41) | One-way at release |
| DR-DOM-015 | Stored `Personality` with integer `error_permille` | `f64`; an `engine -> domain` edge | Integer identity, no float equality (D-43) | Two-way |
| DR-DOM-016 | `BoardGrid::from_fen` with UCI-text `last_move` and an own `Orientation` | `render(&Position, ...)` exposed to front-ends | No front-end needs a `Position` or a rules type (D-38) | Two-way |
| DR-DOM-017 | `TimeSource` and `Rng` traits here, implementations in `chess-app`; `error_pick_seed` here | Traits in the app; seed derived by the session | The domain owns the generator and `GameId` (TR-12) | Two-way |
| DR-DOM-018 | Feature-gated `ts-rs` derive on six value types | Mirror the types in the app | One wire definition (D-50) | Two-way |

**ADR requests (v0.1) are closed.** ADR-REQ-DOM-001 (`uuid` dependency and roster identity) is decided by D-40, D-46 and D-47; ADR-REQ-DOM-002 (journal record kinds) by D-41. Both were approved by Brian Prascher on 2026-10-31. No new ADR request arises from v0.2.

---

## 10 Open issues / upstream findings

Findings from v0.1, with the ruling that settled them. A RESOLVED finding is kept for traceability.

| ID | Finding (summary) | Status | Ruling and what changed here |
|---|---|---|---|
| FIND-DOM-001 | Journal record kinds missing for the state machine (`DrawDropped`, `SuspendResume`, stepped move in `Paused`) | **RESOLVED** (TR-4, D-41, XC-1) | Both kinds added; `PlayResume` maps to the store's `Resume`; the implicit-resume fallback is removed; 1:1 table in 3.11.1 |
| FIND-DOM-002 | Where statistics aggregation lives | **RESOLVED** (TR-7, D-44, XC-13) | The domain owns predicate and arithmetic; the store returns rows; SQL views dropped; `StatsService` is thin |
| FIND-DOM-003 | New dependency `uuid` (v5) | **RESOLVED in principle** (D-47, review row D-5) | Admitted. *Amd 8 / P10 (rest):* looked up on 2026-11-04 for step 1: `uuid` 1.29.0, feature `v5` (`serde` per lookup F8), [dependency-lookup-step1.md](../engineering/dependency-lookup-step1.md) F8, P1; not re-run in this session `[UNV]` |
| FIND-DOM-004 | Roster identity under-specified | **RESOLVED in principle** (TR-9, D-46, UR-12) | Interleaved index `5*k + class`; UUIDv5 over `chess-roster/v1/{seed}/{index}`; `StoreApi::roster_indexes()` in the store and `first_k_after` over the full list in this crate (addendum A, ruling 3). The `ROSTER_NAMESPACE` UUID is **accepted (B2, D-91, 2026-11-09)**; the default seed, pools and bounds stay editable until the first release, then permanent (D-34) |
| FIND-DOM-005 | `TimeSource` and `Rng` placement; the engine cannot name the trait | **RESOLVED** (TR-12, XC-15, UR-13) | Traits here, implementations in `chess-app`, `error_pick_seed` here, plain `u64` seed to the engine, shared vectors (FF-8) |
| FIND-DOM-006 | Behaviour the requirements leave open, (a) to (i) | **RESOLVED** (a to g: Q-SE-4 confirmed, CR-9.2, TBD-34; h: decision 13, CR-9.4; i: TR-1) | (a) custom limits are TBD-34 (ESTIMATE); (b) White's clock runs from game start; (c) Fischer increment; (d) Step runs the clock for that one move; (e) end-reason order as in 3.11.2; (f) takeback in `EngineError` allowed; (g) reset boundary `started_at >=` the reset time, store creation time; (h) saving from the final position is refused; (i) the `cli -> domain` question is closed by the facade rule |
| FIND-DOM-007 | `GAME.termination` strings | **RESOLVED** (Q-SE-5 confirmed) | The table in 3.5 stands; the strings are part of format version 1 and are frozen before the first release |
| FIND-DOM-008 | Policy scope: `computer_player`, `active_player` | **RESOLVED** (XC-17, UR-23, AMD-14, Q-SE-3) | `check_player_action` stays here; `archived_player` is added; `game_open` is not (own code `PlayerHasUnfinishedGames`) |
| FIND-DOM-009 | Custom FEN that is already mate or stalemate | **RESOLVED** (Q-SE-5 confirmed) | Rejected for a new game, accepted for analysis |
| FIND-DOM-010 | Owner of the clock-derived engine budget | **RESOLVED** (UR-14, Q-SE-10) | The engine owns the formula (engine DD-EN-009); the intent is an upper limit, never a target |
| FIND-DOM-011 | Owner of the Elo chart renderer | **RESOLVED** (UR-25, Q-SE-23) | `chess-cli`; this crate exports series data only |
| FIND-DOM-012 | `error_rate` and `uci_elo` representation | **RESOLVED** (TR-6, D-43) | `error_permille: u16` stored as `INTEGER`; engine keeps `f64`; one conversion in `chess-app` |
| FIND-DOM-013 | `Finalized` is a store event | Informational, unchanged | None |

Open items for other owners (none blocks drafting):

| ID | Item | Owner |
|---|---|---|
| OQ-DOM-004 | `Preferences` and `ts-rs` ownership. *What the architecture decides:* §3.2 item 6 and D-50 (AGREED 2026-10-31) list `Preferences` among the domain value types that derive `ts-rs` behind feature `ts`, and reject mirroring the six types in the app. So the type is a domain value type, and the derive sits in this crate. *Still open:* this SDD defines no `Preferences` type and no field list; the field list (UI-1 settings) is in the app design (`update_preferences`). Owner: app owner and SE to give the field list and defaults, then this SDD adds the entity. Not a G2 question (no edge, no protocol change) | app owner |
| OQ-DOM-009 | **RESOLVED** by the user rulings of 2026-11-01 (Brian Prascher): (a) the tag is trimmed and upper-cased and valid only as A00 to E99, a malformed tag counts as no tag, the stored code is the normalised code and the name is empty when the PGN's ECO is kept; (b) the domain needs no tag name; (c) ply 0 of a custom start is looked up. Applied in IFP-DOM-6, 3.11.9, UT-DOM-071, 112 to 114. OQ-ECO-1 to OQ-ECO-3 were decided earlier. Closed |

Closed in v0.3 (kept for traceability):

| ID | Item | Status |
|---|---|---|
| OQ-DOM-005 | An imported custom start that carries an `ECO` tag | **RESOLVED** by CR-9.8 (file's code kept, empty name while the table finds nothing) and CR-9.11 (a custom start that reaches a named position is classified; the restriction is removed from `observe` and `eco_for_import`). The tag-versus-table disagreement that remained is CR-9.12, applied through D-59 (IFP-DOM-6); residual points in OQ-DOM-009 |
| OQ-DOM-006 | `next_roster_index` versus `first_k_after` | **RESOLVED** by addendum A ruling 3 and D-46: the store returns every stored index; `first_k_after` takes the slice (3.11.8) |
| OQ-DOM-007 | Recovery of an interrupted game | **RESOLVED** by D-58: `decide(Suspend)` then `decide(SuspendResume)`; `Game::decide` is the only emitter of `DrawDropped` (3.11.1). The app SDD follows (FIND-JR-002) |
| OQ-DOM-008 | `Orientation` in the curated `chess-app` list | **RESOLVED** by architecture §3.2 and §5.7 (addendum A; FIND-JR-005): `Orientation` joins the curated list. This SDD already names it (3.4) |

---

### 10.1 Findings of version 0.4 (alignment with Amendment 8)

Points where the architecture leaves a choice or the SDDs differ. They are findings for the architect or the systems engineer; this SDD records the choice it made.

| ID | Sev | Finding | This SDD's choice | Owner |
|---|---|---|---|---|
| XC-DOM-A8-1 | Major | D-63 and SF-01 add the three totals to `GameEnd` but no record carries the time accumulated before a suspend, restart or crash, so a resumed game has no durable source for it except `Move.think_ms` and `Clock` records (lossy) | **Ruled D-78, applied** (2026-11-04, under Brian's delegation): no journal field; 3.11.13 defines `seed_from_facts` over every `Move` fact and states the loss | **Applied; D-78 is ratified by Brian (option A, 2026-11-04; architecture OQ-28 closed); ASM-10 is closed** |
| XC-DOM-A8-2 | Major | D-72 (BP-013) puts the SAN comparison in the domain replay, but `Fact::Move` has no `san` or `fen_after` (§7.6: the `Fact` does not change) | **Ruled D-79, applied** (2026-11-04, under Brian's delegation; **ratified by Brian, 2026-11-04**): `replay` takes `ReplayItem{fact, check: Option<MoveCheck>}`; a `fen_after` difference is always `FenMismatch`; 3.11.1 states the one reading | Closed (ratified) |
| XC-DOM-A8-3 | Minor | D-67 (v) and D-69 let a journal hold `Ended` then `Voided`; §4.3 has no `Completed -> Voided` transition | T18 gains a replay-only row from `Completed`. **Ruled D-87 (architect, 2026-11-04, Addendum E): architecture §4.3 now draws `Completed -> Voided` as replay only; a journal with `GameEnd` then `Voided` is voided and the `GameEnd` is never finalized; `Abort` then `Voided` is not a pair this design produces, and T18 allows `Voided` only from `Completed`, so it is a replay error reported as damage (RR-A-2, Addendum F)** | Applied (G1, not reviewed) |
| XC-DOM-A8-4 | Minor | SF-01 leaves "the exact treatment of a pending draw offer" to the domain clock rule | 3.11.13: counted in `total_active_ms` only (ASM-DOM-008); `total_active_ms` is defined and the open-interval treatment is stated (0.4.3; UT-DOM-124) | Closed by architecture Addendum F (D-78 ratified, OQ-28 closed); the systems engineer's DAT-3 verification case is CR-12 |
| XC-DOM-A8-5 | Minor | SF-02 requires the six-field comparison to normalise castling and en passant, which depends on the `chess-rules` FEN type | Stated as `[UNV]` in 3.11.6; UT-DOM-115 covers it. (OQ-16 desk review F-07, owner software engineer at step 1.) 0.4.4 added the fixture F-07 asks for to UT-DOM-118. **RESOLVED 2026-11-09 by the step-1 code (1.0.1, A-D7):** `Fen` keeps the en passant square as given and compares normalised text; the replay check compares positions; the en passant row of the drift-guard table is `parse_error` (3.11.6, 3.11.1, UT-DOM-115). The baseline condition chess-2bb can be marked satisfied once this text is entered | Closed (text 1.0.1) |

## 11 Risks, assumptions, questions, not analyzed

### 11.1 Assumptions

| ID | Assumption | Validation | Impact if wrong |
|---|---|---|---|
| ASM-DOM-001 | White's clock starts when the game starts | Confirmed as SE interpretation Q-SE-4 (CR-9.2); FIDE article not checked `[UNV]` | One line in `Game::new` |
| ASM-DOM-002 | During a c–c `Step`, the stepping side's clock runs for that one move | Confirmed, Q-SE-4 | One line in T12 |
| ASM-DOM-003 | The increment is added after the move is completed (Fischer), after the flag check | Confirmed, Q-SE-4; FIDE Laws Art. 6.4 to be read `[UNV]` | Clock arithmetic |
| ASM-DOM-004 | `i32` is enough for ratings | Ratings are small; overflow returns an error | None |
| ASM-DOM-005 | The upstream `Position` type is cheap to clone | Measure in step 1 | Use `Arc` for history |
| ASM-DOM-006 | An opponent's category label for stats is the label **now**, not at game time | SE | Row shape |
| ASM-DOM-008 | **Amd 8 (D-63, SF-01), design choice of this SDD:** `DrawOffered` time counts in `total_active_ms` and in neither side's used time; untimed games use the same rule (architecture ASM-10 is closed, Addendum E) | SE to confirm against DAT-3 ("time spent by each Player; excludes time the app was closed/paused"); the rule is one table in 3.11.13 | One table row and UT-DOM-122 |
| ASM-DOM-009 | *(1.0.1, B5, desk review D1)* No requirement and no consumer reads the remaining time of a **finished** game from a replay or from `GAME.white_clock_ms`/`black_clock_ms` at finalize. Evidence: the time totals come from `GameEnd` (D-63) and no final remaining time is displayed or stored by a requirement; the author of the desk review did not read every UI SDD `[UNV]` | Systems Engineer and the UI SDD owners confirm (ASM-SA2 of the desk review); if wrong, final clocks must be journaled (option (a), G2) | A front-end shows a wrong final clock after a restart |
| ASM-DOM-007 | An interrupted game (journal ends without `Suspend`) is resumed by `decide(Suspend)` then `decide(SuspendResume)`, written to the journal | **Settled by D-58** (architecture addendum A, ruling 6, G1; OQ-DOM-007 closed). Retained as a traceability row | A different explicit recovery command is needed |

### 11.2 Open questions

| ID | Question | Closing step |
|---|---|---|
| OQ-DOM-001 | Which exact set of draw-offer sub-states does the session need to expose through `GameView` (offerer, offeree, pending-for-computer)? | With [SDD-chess-app](SDD-chess-app.md) |
| OQ-DOM-002 | Should `Rewind` be in `allowed_actions` at all, since it never reaches the core? (§4.4 lists it in the table, so it is included) | SA |
| OQ-DOM-003 | Full tree or single line when a what-if branch is saved (`VARIATION.pgn` is one text per row) | **RESOLVED** (Q-SE-9, CR-9.4): one row is one saved line with its anchor ply; nested imported variations are stored as separate lines |
| OQ-DOM-010 | *(1.0.1, PD-1)* `MakeMove{actor: Engine}` with `by` not the side to move: the text names `by` rules only for the human actor. Implementation: `state_not_allowed` (the 252 contexts concerned are not compared in UT-DOM-129). Must `by` equal the side to move, and with which reason? SE-CONF-POLICY-1 recommends `state_not_allowed` (draft, not decided) | **APPLIED 1.0.2** (PD-1; SE recommendation, architect's wording in 3.11.5 (c); no behaviour change; SE confirmation not recorded, OQ-DOM-018) |
| OQ-DOM-011 | *(1.0.1, PD-2)* `RespondDraw` by the wrong side, or by a human for a computer offeree (and the reverse): the row lists only `state_not_allowed`. Implementation: `state_not_allowed`. State the reason for a wrong answerer in 3.11.5? (A new reason code touches the protocol, G2.) SE-CONF-POLICY-1 recommends stating `state_not_allowed` and adding **no** new reason; whether to add a response-specific denial reason is a question for Brian (FOR BRIAN) | **DECIDED 2026-11-09 (Brian Prascher, PD-2, D-100):** `state_not_allowed`, no new reason; stated in 3.11.5. A response-specific reason stays a G2 option |
| OQ-DOM-012 | *(1.0.1, PD-3)* Strict mode with `Suspended` for `Takeback`, `LiveAnalysis`, `WhatIf`: implementation reports `strict_mode` (architecture 4.4: Strict is never allowed "until the game ends"); the cells say "strict_mode (S, in progress)" and `Suspended` is not `InProgress`, which can be read as `state_not_allowed`. Confirm `strict_mode` and fix the cell wording ("game not finished") | **APPLIED 1.0.2** (PD-3 / (b3): `strict_mode`, cells read "S, game not finished"; SE recommendation, OQ-DOM-018) |
| OQ-DOM-013 | *(1.0.1, PD-4)* Precedence of the global rows (`voided`, `game_over`) over per-action reasons, for example a Strict `Takeback` on a Completed game gives `game_over`: implemented, not stated in one sentence. SE-CONF-POLICY-1 recommends one sentence in 3.11.5: global rows first, then per-action rules in table order. Confirm and state | **APPLIED 1.0.2** (PD-4: one precedence sentence in 3.11.5; SE recommendation, OQ-DOM-018) |
| OQ-DOM-014 | *(1.0.1, F-D6 (d))* `SelectClock` is allowed in every non-finished Strict game ("S only"). SE-CONF-POLICY-1 does **not** confirm it (no command or fact changes a running game's clock; the control would do nothing) and recommends a setup-time check only. Decision needed: keep, restrict, or remove it from the in-game policy. Gate G1 if it stays inside this crate and this text; G2 if architecture 4.4 or the protocol changes | **DECIDED 2026-11-09 (Brian Prascher, R-1, D-98):** `SelectClock` leaves the in-game policy (`state_not_allowed`, absent from `allowed_actions`); `check_setup` owns the clock rules. G1 inside this crate. **Open, FOR BRIAN (G2):** whether to retire `DeniedReason::TrainingUntimed`, which `Policy::check` no longer produces |
| OQ-DOM-015 | *(1.0.1, SE-CONF-POLICY-1 F-2)* Training `WhatIf` on a live game is allowed in `DrawOffered` (the human is the side to move while the computer decides the offer); `LiveAnalysis` needs `AwaitingMove`. Is that intended (ANA-1: analysis must not compete with the computer's own search)? SE recommends restricting it | **DECIDED 2026-11-09 (Brian Prascher, R-2, D-99):** Training `WhatIf` on a live game only in `AwaitingMove` with a human to move; finished games unconditional |
| OQ-DOM-016 | *(1.0.1, SE F-3)* Define "unfinished" (`AwaitingMove` to `Suspended`) versus `InProgress` (3.10 super-state) in 3.11.4, 3.11.5 and architecture 4.4/4.5, which use "in progress" for three sets. SE recommends the terms as in the note of 3.11.5 | **APPLIED 1.0.2** in this SDD ("unfinished" versus `InProgress`, note in 3.11.5); architecture 4.4 and 4.5 not rewritten, read through the Addendum I notes (architect) |
| OQ-DOM-017 | *(1.0.1, re-check RC-12)* A `Clock` fact after the end is a silent no-op. Should replay report a `ReplayWarning` so that a writer-order bug in the app becomes visible? No state effect either way | **Architect** (a domain addition, G1) |
| OQ-DOM-018 | *(1.0.2)* The wording items of SE-CONF-POLICY-1 (R-3: (a), (b3), (c), PD-1, PD-4, (e), (f), F-3) are applied by the architect's reading; the Systems Engineer has not recorded a confirmation of the applied text, and the UI owner has not confirmed that re-offering a draw is the ENG-4 "retry" (F-5). No behaviour changes with the wording | **Systems Engineer** (confirmation); UI owner for F-5 |

### 11.3 Risks

| ID | Risk | Mitigation |
|---|---|---|
| RSK-DOM-001 | Roster stream or UUID scheme changes after release | Golden tests, `v1` in the name string, one-way door recorded (DR-DOM-007 to 9) |
| RSK-DOM-002 | Class bounds not calibrated, so categories overlap | Bounds are data; calibration before release (R-2); uniqueness rule independent of the numbers |
| RSK-DOM-003 | Copy-per-command cost grows with long games | Measure; persistent vector is a two-way change |
| RSK-DOM-004 | Cross-platform `powf` differences | Exact-integer vectors on each platform that is run; the argument in 3.11.7 |
| RSK-DOM-005 | Unspecified rules (FIND-DOM-006) decided differently by the SE | Each default is isolated in one function |
| RSK-DOM-006 | *(1.0.1, DF-04)* The `VariationTree` arena grows under repeated play and delete cycles (tombstones; `MAX_NODES` caps live nodes only) | Accepted for step 1; cap the total arena length in a later G1 task |

### 11.4 Not analyzed or not run

- *Text of 0.x and 1.0 (history):* nothing was built, run or measured. *1.0.1:* the step-1 code exists. Figures cited by this amendment come from the author's evidence files and are not re-run for it `[UNV by this edit]`: `cargo test -p chess-domain`: 227 passed; line coverage 98.90 % (2541 lines, 28 missed); a scoped mutation run of the changed functions: 79 mutants, 72 caught, 0 missed, 7 unviable; whole-crate mutation was not done. Not run: Intel Macs and other platforms; `chess-store` and `chess-app` consumers of the journal do not exist yet, so the effect of "a `Clock` fact after the end is ignored" and of the ply base on `JournalCodec` is `[UNV]`; the Reviewer re-check of the domain rework.
- *Amd 8 / P10 (rest):* `uuid`, `serde` and `thiserror` were looked up on 2026-11-04 for step 1 ([dependency-lookup-step1.md](../engineering/dependency-lookup-step1.md) F8, P1, P2; `uuid` 1.29.0 with feature `v5`, `serde` with `derive`); this session did not re-run that lookup, and their runtime behaviour in this crate is still `[UNV]` until built.
- The FIDE Laws were not re-read (RULE-1/RULE-4 cite their own source checks); Art. 6.4 on increments is `[UNV]`.
- Sibling SDDs were not re-read for v0.2 (revised in parallel). Consumer expectations come from the amended architecture §5.7, §4.1, §7.6 and §10.1 and from the triage rulings. The `Fact` table (3.11.1), `Settlement` (IFP-DOM-4) and the `BoardGrid` curated list must still be checked against the app and store SDDs at their v0.2.
- The use-case files were not read in full; the architecture, requirements and functional decomposition were used as the authoritative sources for behaviour.

---

## 12 Review and approval record

| Item | Status |
|---|---|
| Baseline v1.0 (2026-11-05) | **Baselined by Brian Prascher (G2), 2026-11-05, tracker chess-a0r.1.53.** The rows below record the state at the last 0.4.x revision and are kept as history. Where they say Pending, Not done or Not reviewed, the baseline decision and the Gate record in the header apply; the open conditions are in the 1.0 change-log row. No independent review of the final fix-pass text was held (accepted residual risk FIND-R23-015) |
| Author self-check against `swe-governance` guardrails | Done (no upstream symbol cited as fact without evidence; unverified items marked `[UNV]`) |
| Reviewer pass (separate stance) | **Not done.** Required before implementation (G1 and above) |
| System-architect desk review (G1 for in-crate implementation) | **PENDING.** Not requested yet |
| Approval of FIND-DOM-001, 003, 004, 005 (G2, G3 for the journal kinds) | **APPROVED by Brian Prascher, 2026-10-31** (triage decisions 3, 4, 7, 8; requirements CR-9.1; architecture D-40, D-41, D-46, D-50) |
| Systems engineer review of FIND-DOM-006, 007, 009 | Interpretations confirmed by Brian Prascher (CR-9.2); formal SE review of the SDD **PENDING** |
| Mermaid validation | See the delivery message: the validator was re-run on this file for v0.2. A parse pass proves syntax, not readability. v0.4 `[RAN 2026-11-04 node validate-mermaid.mjs docs/design/SDD-chess-domain.md -> 8/8 mermaid blocks parsed OK]` after the class diagram (`StartPosition`) and the resume sequence (terminal re-check, `Suspend` cause) were edited |
| Amendment 8 (version 0.4) | Carried as text. Approved decisions: Brian Prascher, 2026-11-04. This text (version 0.4): **no desk review** at that time; OQ-16 was open until the system-architect and the systems engineer had reviewed the batch in the SDDs (separate invocations from the author). *Status 2026-11-05: the desk reviews were held and OQ-16 closed 2026-11-04 by Brian Prascher, gate G-2, beads chess-a0r.1.47.* |
