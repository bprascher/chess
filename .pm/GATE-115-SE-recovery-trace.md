# GATE-115 systems engineering recovery trace

| Field | Value |
|---|---|
| Artifact | GATE-115-SE recovery trace |
| ID / version | GATE-115-SE-REC-01 / 1.0 (analysis; not a baseline change) |
| Date | 2026-12-01 |
| Owner / stance | Systems engineering / Reviewer, read-only |
| Context | Baseline B10; Brian selected Option B: define compatibility design before G2 decision |

## Result

The domain change stops semantic replay at a c-c `DrawOffer`, returning `WrongState` at the valid prefix. In the current application path, `resume_game` converts that to `ResumeAppError::Replay` and returns immediately. It does not turn the prefix into a resumable session, does not construct the documented `JournalUnreadable{recovered_moves}` result, and does not expose the `VoidUnreadableGame` choice on this path. The already opened writer is dropped as the function exits. For a complete, structurally readable journal with this semantic-invalid fact, the inspected store recovery path does not classify it as byte damage or rebase/move it aside; no app append occurs after replay error. **Inference:** the original journal file and its bytes therefore remain in place and can be retried, but the player is not given an app-level compatibility recovery from this route. Exact front-end message and whether it offers another route are **UNV**.

This is a contract and implementation gap relevant to Option B. It does not determine G2 disposition or approve a compatibility design.

## Evidence trace (OBS unless marked)

| Step | Evidence | Finding |
|---|---|---|
| 1. Changed domain rule | `crates/chess-domain/src/game.rs:651-658`: `Fact::DrawOffer` first gates to `AwaitingMove`; in `ComputerComputer` it returns `ReplayError::WrongState { state: self.state }` before setting `pending_offer` or changing state. GATE-115 record `docs/engineering/gates/GATE-115-chess-domain-c-c-draw.md:48-49` identifies `AwaitingMove` and the invalid legacy suffix. | **OBS:** invalid c-c offer does not apply; replay halts at that fact with prefix retained by domain outcome. |
| 2. Store open/recovery | `crates/chess-store/src/journal/recover.rs:830-840` structurally folds scanned records and reconciles moves; `:886-916` applies an intact journal's whole record vector to store; `:928-930` returns intact records in `Recovered`. `:1111-1123` documents rebase as recovery for damaged bytes/store-ahead, not semantic domain replay error. | **OBS:** store replay/reconciliation does not call `Game::replay` here. A complete, decodable c-c `DrawOffer` is not shown as byte damage in these branches. The store may already have applied/upserted valid moves and journal sequence before the app-level semantic check. |
| 3. App consumer | `crates/chess-app/src/resume.rs:58-67`: obtains `(writer, recovered)`, converts every record via `record_to_replay_item`, calls `Game::replay`, and on any replay error returns `ResumeAppError::Replay(error)` immediately. `:69-112` only builds a plan and emits recovery suspend/resume records after a successful replay. | **OBS:** prefix game and `applied` count from `ReplayOutcome` are not used on error; no continuation/prefix plan is returned. No recovery append occurs before this return. |
| 4. Caller and release of handle | `crates/chess-app/src/session.rs:194-198` propagates the resume error via `?`; `:199-233` handles only successful `ResumePlan` variants. | **OBS:** no local catch/map to `JournalUnreadable` or void offer in `SessionRegistry::resume`. **INF:** Rust drop releases the writer/lock when the error return drops the local value; no explicit close or move-aside is made by `resume_game`. |
| 5. Journal bytes | In the intact-journal path `recover.rs:886-916`, file truncation is conditional on `view.torn`; complete records are applied but not rewritten. App exits at `resume.rs:67` before `persist_step` (`:115-136`). | **OBS:** no app append or semantic-error quarantine/rebase in this route. **INF:** if the journal is complete (not torn) and store recovery succeeds, original journal bytes remain in the active `journal/<id>.jnl` file after writer drop. This exact c-c semantic case has no inspected runtime evidence; durability/immutability is inferred from code path. |
| 6. User/operator outcome | `docs/design/SDD-chess-domain.md:665` says replay errors return the game built so far/applied count/error and the caller turns the error into `JournalUnreadable`; `:1010` specifies count and report-or-void UI behavior. But actual `resume.rs:65-67` returns a generic `ResumeAppError::Replay`, and `SessionRegistry` propagates it. | **OBS:** code and SDD disagree. **UNV:** actual UI/CLI/desktop rendering, whether the game remains listed/openable, whether an operator can export the original journal, and any retry/repair option. No evidence located that `Recovered.records` or raw journal bytes are exposed through app API after failure. |

## Trace to requirements, architecture, SDD and verification

| ID / artifact | Relevant contract or planned evidence | Trace status / gap |
|---|---|---|
| `RULE-5` (requirements; see `docs/design/SDD-chess-domain.md:1180`) | Resume by replay; children/verification include `UT-DOM-042..044`, `UT-DOM-117..119`, `UT-DOM-125/126`, `CT-DOM-001`, `FZ-DOM-001`. | Allocated to domain design. `UT-DOM-044` (`SDD-chess-domain.md:1086`) covers generic bad fact stop/count/error but does not name c-c `DrawOffer`, preservation, resume of valid prefix, or application presentation. **Gap:** no identified verification item for compatibility semantics at app boundary. |
| `NFR-2` (`docs/requirements.md:1074`) | No completed move lost after interruption; clocks restored; journal play-time moves prevail; fault injection verification. | Valid moves may remain in journal/store, but a semantic replay failure blocks session resume. Requirement addresses no loss, not clear availability/recovery/export contract for semantically invalid journal suffix. Whether this violates NFR-2 depends on how “present” and usable are interpreted; mark **INF**, needs owner decision. |
| `DAT-7` (`docs/requirements.md:696-700`) | On unreadable unfinished journal, resume longest intact run from journal/store and tell recovered count; if neither has readable game, offer void. Verification distinguishes torn tail, damaged middle, and neither-readable. | This input is structurally readable but semantically invalid. **Gap/conflict:** current app discards the valid-prefix outcome and returns an error, unlike the stated longest-intact-run recovery behavior. The void condition does not appear to apply where a readable prefix exists. Requirements verification does not explicitly include semantically invalid facts. |
| Architecture | `docs/architecture.md` §4.4 is cited by gate as prohibiting c-c draw offer; `docs/architecture.md` §7.6 journal record facts and §5.5 app error protocol should be read with GATE-115. | Gate record says invalid fact is not expected from valid commands, but legacy compatibility is explicitly unresolved in `GATE-115...md:48-49`. This trace did not validate every architecture clause/version; source-level current consumer was inspected. |
| Domain SDD | `docs/design/SDD-chess-domain.md:665`, `:1010`, `:1086`, `:1180`. | SDD assumes caller maps replay error to `JournalUnreadable`, compares applied moves with store, then reports count or offers void. Actual app code has no such conversion in the inspected route. **Major design-to-code mismatch.** |
| App SDD | `docs/design/SDD-chess-app.md:435` (`IFR-APP-03`, store recovery contract); `:459-460` (`DD-APP-09`); `:1000-1012` error mapping table (particularly row 1010). | SDD describes `JournalUnreadable{game_id,recovered_moves}` and offer behavior; current code's `ResumeAppError::Replay` is not represented in that mapping. This trace found no app verification case for semantic replay failure through actual resume/API/UI. |
| Store SDD and verification | `docs/design/SDD-chess-store.md:458-459` IFP-ST-02/03; `CT-ST-003`, `CT-ST-087..089`, `CT-ST-080`, `CT-ST-088/089` in §9. | Existing cases focus on crash/torn/corrupt bytes, sequence/rebase, and persisted move behavior. They do not establish app behavior for an intact journal containing a semantically invalid `DrawOffer`; store-level durability cases cannot establish UX/recovery contract. |

## Data and recovery implications

| Item | Assessment |
|---|---|
| Valid prefix | Domain replay outcome retains the prefix by its API/SDD, but app returns only the error and drops the outcome. It is not made into a playable session. |
| Store rows | Store recovery is journal-structural and applies intact records before the domain consumer; existing move rows likely retain the completed prefix. Exact c-c fixture and resulting DB snapshot not verified (**INF**). |
| Original journal | No evidence that this semantic failure moves or rewrites it. For complete intact records, source path implies unchanged bytes and active journal remains (**INF**). Torn-tail handling is separate and can truncate bytes before the app sees records. |
| Quarantine/export | No semantic-error quarantine, raw journal export, or operator recovery path was found in the inspected `chess-app` consumer. Availability in another entry point is **UNV**. |
| User-visible message | App-layer error name is `Replay(ReplayError)`; actual UI mapping/text is **UNV**. Do not claim the user sees “JournalUnreadable” or a move count based on SDD intent alone. |

## Change-control and design gaps

1. **Major — recovery requirement ambiguity:** DAT-7's “longest intact run” is not explicitly scoped to physical record damage versus semantic invalidity. Define disposition for valid-prefix/invalid-semantic suffix and whether the game may resume from the prefix, remain blocked with export, or be quarantined. Preserve original statement; process any agreed change through requirements change control.
2. **Major — SDD/code mismatch:** domain and app SDD promise `JournalUnreadable` with count / void behavior, while current app returns `ResumeAppError::Replay` without prefix handling. Align implementation and SDD under the authorized gate/change route; this trace makes no edit.
3. **Major — preservation claim lacks test evidence:** define and verify byte preservation, no destructive rewrite/quarantine until explicit disposition, and retry behavior for this semantic case. Store CTs for damaged bytes are not substitutes for this case.
4. **Major — missing app-level verification:** add a planned integration case that creates an otherwise valid c-c journal ending in `DrawOffer`, starts/open/resumes through the actual app API, and asserts selected contract, count and prefix outcome, raw journal hash/bytes before and after, store rows, message/action, and a second-attempt result. Include both offerer sides and confirm no behavior change for h-c/h-h draw journals. Define criteria before execution; no new verification IDs are assigned here.
5. **Option B alternatives for G2 design package:** (A) compatibility replay/read path: keep denying new c-c offers while a versioned/explicit legacy recovery rule permits consuming the old fact and either preserves historical state or repairs it under a specified deterministic rule; assess risks that future semantic rules get bypassed. (B) quarantine-and-preserve: refuse normal resume, keep original journal byte-identical in a named recoverable location, surface a recovery/export action and define whether/when prefix can be played or game voided. Both require rollback/migration and multi-process/startup behavior analysis. Neither is selected or approved here. |

## Verification strategy (proposed, no IDs assigned)

Use a two-level, pre-criteria strategy:

1. **Domain verification (unit):** create valid c-c start/prefix followed by c-c `DrawOffer` for each `by` side. Assert exact error variant/state, applied count, and prefix game state; assert new live c-c offer commands remain denied. Also retain positive h-c/h-h offer/replay control cases.
2. **App/store integration:** write a complete journal through the real journal codec/store fixture, record byte hash and store snapshot, run startup/open and actual resume path. Under selected compatibility design assert exact session/blocked/quarantined result, recovered move count and state, persistence of original bytes or named preserved copy, no unintended record appended, no loss of acknowledged moves/clocks, and stable behavior on second restart/retry. Inspect user-facing result through the supported frontend boundary; do not infer from an internal error enum.
3. **Failure/recovery robustness:** inject crash at any planned quarantine/rebase/migration boundary; verify exactly one authoritative original/preserved journal, deterministic rollback/retry, no duplicate moves/ratings, and recoverability after process restart. Exercise concurrent opener/lock behavior and store backlog/parked outcomes if the selected option touches them.
4. **Acceptance criteria:** freeze measurable expected outcomes and byte-level decision rules before execution; record config, evidence, anomalies, and distinguish verification from validation. User validation should confirm that message/action and retained-data path meet the intended recovery need.

## Acceptance criteria disposition

| Criterion | Result |
|---|---|
| Replay error traced through actual app consumer and recovery path | **Met:** domain rule → store open/recovery → codec/replay in `resume_game` → `SessionRegistry::resume` propagation. |
| Data preservation and user-visible outcomes evidenced or marked unverified | **Met with limits:** no rewrite/append shown on this path; byte preservation is labeled inference; UI/export/operator recovery explicitly **UNV**. |
| Relevant requirements and verification IDs traced | **Met:** DAT-7, NFR-2, RULE-5; UT-DOM-044, UT-DOM-042, CT-DOM-001, CT-APP-04, CT-ST-003/087/088/089 and SDD error mapping are identified, with applicability limits. |
| Gaps/change-control needs and verification strategy stated | **Met:** requirements ambiguity, SDD/code mismatch, proposed alternatives and level-appropriate verification strategy provided. |
| No requirements or design change made | **Met:** only this assigned analysis artifact is written. |

## Assumptions, open items, questions, next step

**Assumptions:** B10 design and source snapshot are the intended comparison context; “original bytes intact” refers to a structurally complete journal with no torn tail and successful store reconciliation.

**Open items:** UI message/action, export availability, other entry-point recovery behavior, runtime exact file-byte result, and applicable architecture clause details are **UNV**. No TBD owners/dates are assigned because this is a read-only trace, not a requirements change proposal.

**Questions for Brian:** G2 package should settle whether semantic-invalid suffixes are handled by legacy compatibility replay, preserved quarantine with an operator action, or another controlled alternative, and the acceptance criteria for playable-prefix versus blocked-game behavior.

**Next step:** use this evidence to prepare the Option B compatibility design alternatives and route requirement/SDD/verification deltas through change control before the G2 decision.
