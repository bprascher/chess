# Independent review: CR-56 DAT-7 design v0.2 (re-check) and CR-53 engine start options

**Date:** 2026-12-03 (file name as tasked) · **Stance:** Review Board (fresh invocation; wrote neither input) · **Mode:** Review · **Gate tier:** R2
**Beads:** `chess-a0r.3.137.1`, `.137.4`, `.137.5`, `.137.6`, `.137.7`, `.144`, `.163`, `.141`; new `.137.8`, `.137.9`, `.164`
**Inputs (sha256 prefix):** `.pm/CR-56-DAT7-design.md` v0.2 `9d7cb62a`; `.pm/CR-53-engine-start-options-2026-12-03.md` v0.1 `c1757e31`
**Source (working tree):** `driver.rs` `e6a39f03`, `config.rs` `9c40f2e9`, `pool.rs` `0b1eac7b`, `arbiter.rs` `babeb981`, `plan.rs` `9e97062b`, `chess-app/src/gateway.rs` `2e15829d` (all match the options header) `[RAN shasum]`
**Evidence:** `[OBS]` read, `[INF]` inferred, `[UNV]` unverified. Desk review. No build, test, Cargo or git write; no reviewed or baselined document edited. Nothing here is an approval.
**Skills:** architecture-governance. Lenses: quality attributes, data, operability, simplicity. No Mermaid.

## 0. Verdicts

| Item | Verdict |
|---|---|
| CR-56 DAT-7 design v0.2 | **Approve with conditions.** C56-01 to C56-06 and `.144` are resolved in the design text. Option A and **G2** upheld. One new Major (C56v2-01) to correct before Brian's G2; 5 Minor |
| CR-53 engine start options v0.1 | **Approve with conditions** (as a basis for Brian's choice). Source claims and timer sums hold, one cell is overstated. K2 upheld, **G2** upheld. 5 Minor, none changes the recommendation |

## 1. CR-56 targeted re-check

### 1.1 Earlier findings

| Finding | Result | Basis |
|---|---|---|
| C56-01 (`.137.4`) count lost | **Resolved in design** | Notice committed before rebase step 1; returned on every resume outcome and listed at open; T-17 to T-21. `session.rs` confirms the paths that needed it (`Terminal`, `Final`, early return) `[OBS]` |
| `.144` same loss, physical damage | **Confirmed and resolved in design** | The writer is the Store recovery for every rebase of an unfinished game; T-18. DAT-7 requires the count `[OBS requirements.md DAT-7]` |
| C56-02 (`.137.5`) fails open | **Resolved in design** | `StoreOptions` has a private field and `RestoreService` all-private fields, so outside the crate each is built only through `new` `[OBS store.rs, restore.rs]`. Stated limit (a check that accepts all still compiles) is honest; T-16 |
| C56-03 synthesized cut | **Resolved** | Rows past the cut and evaluations deleted, clocks from the cut, second check; T-9 asserts no later row |
| C56-04 `done/` in restore | **Resolved** | Checked; an unfinished game is moved back; T-22. `list_games` scans only `journal/`, so the move is needed `[OBS recover.rs]` |
| C56-05 dropped `Voided` | **Resolved** (stated, T-23, Q3); wording of Q3 too narrow, C56v2-04 |
| C56-06 re-apply after unpark | **Resolved** | Stated as not built, with a rule and a test duty |

"Resolved in design" meets the design wording of each bead. Nothing is built; I close no bead.

### 1.2 Candidate `.137.7`: confirmed by reading, not run

`Game::replay` of a journal that ends the game leaves `terminal = None`, `interrupted = false` and a finished state; with a writer returned, `resume_game` reaches the `state != Suspended` branch and returns `Replay(NotStarted)` `[OBS game.rs replay, resume.rs]`. A writer is returned both for a final row with an intact journal and for an in-progress row whose terminal journal the Store has just applied `[OBS recover.rs]`. Effect `[INF]`. The startup scan closes such journals, so it should clear after a restart `[INF]`. Keep Major until the failing test exists. The proposed fix has the defect below.

### 1.3 Saved pending notice: G2 or G3

**G2 upheld.** The engagement profile defines G3 as irreversible work: data migration, a stored-format change (journal, archive `format_version`, schema), or a public command or exit code `[OBS SWE-001]`. A `recovery_notice:<uuid>` row in the existing key-value table changes none of these, the export excludes it, and deleting the rows undoes it. It **is** new persisted data and adds a second writer of `APP_SETTING` (today `PlayerService` only `[OBS architecture.md §7.4]`), which is G2 (data ownership). Brian is the approver either way. A backup does contain pending notices (see C56v2-05).

### 1.4 New findings

| ID | Sev | Finding | Required action | Needed before | Bead |
|---|---|---|---|---|---|
| C56v2-01 | **Major** | **5.4(3) can close a journal whose result is not yet in the database.** A terminal journal applied during `open_for_resume` or after a rebase may return `Queued` (database busy). `Recovered` carries no apply outcome, and `close_final` moves the file to `done/` without checking the row. The startup scan closes only on `Applied` and keeps the journal otherwise; it scans only `journal/` `[OBS recover.rs, writer.rs, files.rs]`. If the process ends before the retry commits, the row stays unfinished and nothing reapplies the file; a later resume would rebuild from the rows without the result or rating change `[INF, not run]`. This runs against NFR-2 | Close only after the row is confirmed final (re-read the row, wait for the backlog, or return the apply outcome from the Store); otherwise leave the journal. Add a test with a busy database, then exit and reopen | Brian's G2 | `.137.8` |
| C56v2-02 | Minor | Startup rebases now write the notice first, "with today's connection wait". The scan has a 10 s total budget applied per database step (`wait_left`) `[OBS recover.rs]`; a plain 5 s wait per game would escape it (NFR-1) | State that the notice write uses the remaining startup budget | Build | `.137.9` |
| C56v2-03 | Minor | 5.2 row "final or voided, ends in a terminal record: unchanged" can still hold a rejected record. A resume then gets a writer and a replay error, which 5.4(2) calls a defect `[INF]` | Define the App result (for example the stored finished result) | Build | `.137.9` |
| C56v2-04 | Minor | Restore never applies **any** terminal record at or after the cut (5.3 table), so a finished and rated game, not only one voided by a reset, can return unfinished without its rating change. Q3 and approval 4 mention only the void | Widen Q3 (wording in section 3) | Brian's answer | `.137.9` |
| C56v2-05 | Minor | "Clear only when the count matches" also clears a second, unseen recovery with the same count. Restoring a backup can bring back a notice already dismissed (only the loss direction is stated) | State both as limits, or key the acknowledgement on something unique per recovery | Build | `.137.9` |
| C56v2-06 | Minor | Several Store integration tests call `StoreOptions::new` without a `test-support` gate (`apply.rs`, `open.rs`, `lifecycle.rs`, `gate109_store_kill.rs` and others), and the manifest enables the feature for no test run by itself `[OBS]`. With the opt-out behind the feature they need the feature or a stub | Say which in the work order; a `Checked` accept-all stub in tests may make the second variant unnecessary | Build | `.137.9` |

### 1.5 Author's questions and approvals

| Item | Recommendation |
|---|---|
| Q1 save the message | **Yes.** Memory only cannot meet DAT-7 after a kill or a startup repair |
| Q2 show until dismissed | **Yes** |
| Q3 older backup, bad record before an ending | **Yes**, with the wider wording of C56v2-04 |
| Approvals 1 to 5 | Approve once C56v2-01 is corrected in the text. Item 2: export and lists may also show the extra moves until resume |
| Approval 6 (document changes) | This is the independent re-check; apply after C56v2-01 |

## 2. CR-53 engine start options (`.163`)

### 2.1 Source claims

| Claim | Result |
|---|---|
| Section 2 rows (lazy start; 5 s per wait; one restart on handshake timeout; no `MultiPV` in the analysis plan; pre-search `isready`, no restart; `warm()` bypasses the lane, answers at once during a search, queues during a start; failed start not remembered; dropping `warm` does not stop it) | **Upheld** `[OBS driver.rs, plan.rs, pool.rs]`. `warm()` during a search or on a live but hung idle process sends no `isready` |
| `EnginePool::shutdown` takes the analysis instance, sets no closed flag; a later `analysis()` creates a new one | **Upheld** `[OBS pool.rs]`. The new instance starts no process until a `warm` or search. `computer_side` has the same gap (ES-04) |
| Shutdown interrupts a start in progress | **Upheld** `[OBS driver.rs Closing, until_closing]` |
| ENG-4 mentions no restart (correction to DEC-1 c3) | **Upheld** `[OBS requirements.md ENG-4]`; the restart is in architecture §4.8 and engine SDD §3.10.4 |
| `chess-app` never calls `warm()`; analysis services not written | Consistent with `gateway.rs` and the source listing `[OBS]` |

### 2.2 Timer sums

Re-added from `config.rs` and `driver.rs`: start succeeds by 10; with restart by 21; both fail 22; single failure reported by 6 or 11; prepare 5 (6 on failure); what-if 4 / 5; live first result or failure 13. All `[INF]`, nothing measured.

| Check | Result |
|---|---|
| Table 3.2: Today, V1a, V2a, V2b, V3, Vp, K1, K2, K3 | Correct, except V1b/P3 (ES-03) |
| Section 3.1: today 32; naive 44; 61 live / 52 what-if | Correct |
| K2: engine start paths, engine free: live by 23, what-if by 15 | Correct. Single failed start reported at 11 (after the save) |
| V2 + Vp keeping the restart: P4 live 34 | Correct |
| R1 33 and 24/25; R2 33, 24/25, 21; R3 about 37 and 28 | Correct as sums; R3 rests on the 0.2 s background limit `[UNV in code]` |
| **"25 s does not hold on every path under any variant"** | **Upheld** (R1 alone is enough) |

"About 25 s" is the approved wording. V2b/K1 P4 (what-if 25 success, 26 failure) is correctly marked as no margin. The 2 s live margin must absorb R4; a single stalled write (up to 5 s) would not fit.

### 2.3 Recommendation

**K2 upheld.** It is the only listed combination that brings P1 to P4 within 25 s with no idle process. Conditions: Vp is used only if E3 passes with the real engine (fallback as written); the shared start result (3.1) is part of any early start, not optional, and needs the driver to fail the commands already queued; E1 should show how often a single start exceeds 5 s per wait, since the restart is what is given up. Confidence Medium on structure, Low on real timing. G2 and tier R1 (score 6) upheld.

### 2.4 Findings (all `.164`)

| ID | Sev | Finding | Required action |
|---|---|---|---|
| ES-01 | Minor | **A path with a free lane exceeds 25 s under K2.** A newer request for the same game whose superseded search ignores `stop`: drain 2 s plus reap 1 s, and `warm` waits behind the drain, then a start of up to 10 s ends at 13; live 13 + 13 = **26 s** (restart kept: about 37 s). What-if 17/18. Section 3.3 says the drain "fits" `[INF]` | List it with R3 |
| ES-02 | Minor | R1 gives only a healthy search ahead. A silent one holds up to 13 s: live about **36 s**, what-if about 27/28 `[INF]` | Add to R1 |
| ES-03 | Minor | V1b/P3 "as today": a restart under V1b sets `MultiPV` at start, so it is what-if 24/25, live 33. Overstated, conservative | Correct the cell |
| ES-04 | Minor | The closed flag is asked for the analysis instance; `computer_side` can also create an instance after `shutdown` | One flag for both, checked under the creation locks |
| ES-05 | Minor | V3m: a retry that arrives while the background start is running shares its result and gets no start of its own; a restart after a missing or wrong engine binary is pointless. "Likely to work" is `[UNV]` | Limit V3m to a handshake timeout; say the retry may fail with the background start |

### 2.5 Author's questions

| Q | Recommendation |
|---|---|
| Q1 start the engine while saving | **Yes** |
| Q2 one try, about 11 s, restart quietly | **Yes**, saying the retry is more likely, not sure, to work |
| Q3 change line count without waiting; keep engine memory | **Yes, only if the real-engine test passes** (add repeat-analysis differences to what E3 reports) |
| Q4 start the engine when a Training game begins | **Not yet**; measure first |
| Q5 keep 25 s and accept missed paths | **Yes for the branch only**; decide before merge on measurements |

`.141`: Brian's answer "C" chose to change the engine start; the variant and Q5 are still open. I leave it open.

## 3. Questions for Brian (plain language, with recommendations)

| # | Question | Recommendation |
|---|---|---|
| 1 | Should the "N moves were recovered" message be saved, so a crash cannot lose it, and keep showing until you dismiss it? | Yes to both |
| 2 | If a game's history file has a bad record and you restore an older backup, anything after the bad record is ignored, including how the game ended. A game you finished (with its rating change) or voided could come back unfinished. Acceptable? | Yes; it should be rare |
| 3 | May the app start the engine while it saves the "analysis used" mark, and report failure after one try (about 11 seconds), restarting quietly for your retry? Computer opponents keep two tries. | Yes |
| 4 | May the app change the number of analysis lines without waiting for the engine, if a test with the real engine shows this is safe? | Yes, only with the test |
| 5 | Start the analysis engine as soon as a Training game begins? | Not yet |
| 6 | Even so, analysis can sometimes take longer than 25 seconds (mainly when another game is using the engine). Accept for now? | Yes while building; decide before merge |

Approvals stay open: CR-56 G2 (after C56v2-01) and the engine start G2.

## 4. Not analyzed

Builds, tests, timing, fault injection; real engine behaviour; Cargo feature unification; apply behaviour for a terminal record that is not last; rating invariants on restore of a prefix; protocol and front-ends; import and variation paths; power loss.

## 5. Targeted check of CR-56 design v0.3 (C56v2-01 and `.137.9`)

**Stance:** Review Board, fresh invocation (wrote neither the design nor sections 0 to 4). Desk check only; nothing built or run; design and baselined documents not edited. Nothing here is an approval. **Input:** `.pm/CR-56-DAT7-design.md` v0.3, sha256 prefix `61ba11b3`. **Source read:** `recover.rs` `a2ddcf85`, `thread.rs` `726d77ac`, plus `backlog.rs`, `rebase.rs`, `repo/apply.rs`, `resume.rs`, `session.rs`, `game.rs`.

### 5.1 Verdict

**Approve with conditions.** C56v2-01 and C56v2-02 to -06 are resolved in the design text. **No new Major.** Three new Minor. **G2 approvals 1 to 6 may now be put to Brian Prascher**, with the two disclosures in 5.4.

### 5.2 Earlier findings

| Finding | Result | Basis |
|---|---|---|
| C56v2-01 (`.137.8`) | **Resolved in design** | `Recovered.end`; with `Waiting` the writer is dropped, nothing is closed and no result is shown (5.4(3)); the file stays in `journal/` and the scan closes only after `Applied` `[OBS recover.rs recover_one]`. `Queued` covers `Busy` and `Unavailable` `[OBS thread.rs classify]`. T-24 covers busy, exit and reopen; T-25 same process. The live ending paths close only after a direct `finalize_game` or `abort_game` succeeds `[OBS session.rs]`, so they do not share the defect (`.157` is separate). One edge: C56v3-01 |
| C56v2-02 | Resolved | Notice write uses `wait_left`; spent budget means no rebase; T-26 |
| C56v2-03 | Resolved | 5.2 row (no writer, stored rows, `Saved`), 5.4(2), T-27 |
| C56v2-04 | Resolved | 5.3, Q3 and approval 4 cover any ending; T-23 |
| C56v2-05 | Resolved | New random id per write, clear on matching id; backup limit stated; T-21 |
| C56v2-06 | Resolved | Opt-out removed; test stubs, no Cargo feature |

"Resolved in design" means the text; nothing is built. No bead is closed.

### 5.3 New findings (Minor)

| ID | Finding | Required action | Needed before |
|---|---|---|---|
| C56v3-01 | A run can hold an ending that is not its last record (replay ignores a `Clock` after the end `[OBS game.rs]`). The scan decides "terminal" from the last record only `[OBS recover.rs]`. If such a run is `Waiting` and the process ends, the next start saves the result but does not close the journal; a later start reports `NeedsRecord`, and it closes only on a resume `[INF]`. No result or move is lost. 5.2's "the scan already closes only after `Applied`" holds only for a last-record ending | The scan and `end` test "holds a terminal record"; add that case to T-24 | Build |
| C56v3-02 | 5.2 justifies leaving a rejected journal alone at startup partly because a startup rebase "would leave nothing to tell the user at resume". With the saved notice of 5.5 that is no longer true; what remains is the reading of DAT-7 "at resume" | Correct the reason when applying the text; do not offer it to the user as a technical need | Approval 6 text |
| C56v3-03 | 5.7 covers database directions on ordinary moves, game-ending moves and stages only; those on automatic retry, startup reconcile and disk full/read-only (`.154`) are absent | Carry 5.4 below into the database follow-on design | That design |

### 5.4 Conflicts with Brian's database direction (`chess-a0r.3.154`; direction only, not approved)

| Direction | Against v0.3 |
|---|---|
| Ordinary move never waits; game-ending move waits until saved | **No conflict.** `Waiting` applies the same rule to resuming an ended game |
| Saving of played moves keeps retrying by itself | **Gap, existing behaviour:** the backlog parks a game after 50 failed timer retries (about 3.8 minutes, source `ESTIMATE`) `[OBS backlog.rs]`; a resume then fails as parked, not `Waiting` |
| At next start, reconcile the move log before any game is started or continued | **Conflict.** Approval 2 leaves a rejected unfinished journal unreconciled until resumed, including a good part that ends the game (result and ratings not applied). A queued apply or a spent startup budget also lets startup finish with data uncommitted, and nothing blocks play. Needs the startup-gate design; it may change approval 2 |
| Disk full or read-only: games continue untracked; a result is shown "not saved" | **Conflict.** Disk full and read-only give `Queued`, so v0.3 withholds the result of a resumed ended game. A rebase needs the saved notice first and resume appends to the journal, so a damaged game cannot be continued then. Needs a requirement change (no lost move, journal before acknowledgement) and G2/G3 first |

**Disclosures to put with the approvals (plain language):**
1. "You asked that at the next start the app bring the database up to date from the move history before any game is started or continued. Approval 2 does not do that for a game with a bad record, and this design does not block play while a save is waiting. That start-up check will be designed separately and may change approval 2."
2. "This design does not yet include your disk full or read-only choice. Until that is designed, a finished game being resumed shows no result until it is saved, and a game with a damaged history cannot be continued."

Approval 6: apply the section 7 changes as the CR-56 rule only; they should not be worded as settling the two conflicts above.

### 5.5 Not analyzed

Build, tests, fault injection; apply behaviour for a rebased prefix after `journal_seq` is already set (the existing terminal-last path was read, not run); final or voided games whose journal does not end the game on the resume path; the retry/health design itself; protocol and front-ends; re-estimate.

## 6. Check of CR-53 engine start design delta v0.2 (before Brian's G2)

**Stance:** Review Board, fresh invocation (wrote neither the design nor sections 0 to 5). Desk check; nothing built, run or measured; design, baselined documents, code and git not changed. Nothing here is an approval. **Input:** `.pm/CR-53-engine-start-options-2026-12-03.md` v0.2. **Source:** `driver.rs`, `config.rs`, `pool.rs`, `arbiter.rs`, `plan.rs`, `chess-app/src/gateway.rs`, sha256 prefixes match the design header `[RAN shasum]`. Another engineer is editing `chess-app` (`.3.95.2` in progress); app statements are as read at this time.

### 6.1 Verdict

**Approve with conditions. The G2 may be put to Brian Prascher, using the wording in 6.5 in place of section 7 of the design.** No Blocker or Major. Eight Minor. G2 is the right class (two crates, the gateway's engine seam, `EnginePool` closed behaviour, architecture text); no G3 (no stored format, public command or exit code). Tier R1 accepted. Confidence: Medium on structure, Low on real timing.

### 6.2 Checks

| Check | Result |
|---|---|
| Recorded answers on `.163` (U1 to U4) | Carried faithfully. Additions beyond the answers, all needing the G2: one try also for background, early, version-accessor and idle-restart starts; quiet restart only after a no-answer timeout; 3 lines set at start in the fallback; early start details; closed flag; background retry rule |
| Early start "human side" condition | No narrowing: Training is only human against computer `[OBS chess-domain policy.rs TrainingRequiresHumanVsComputer]` |
| Source facts 2.1 | Upheld `[OBS]` |
| Timer sums, table 3, R1, R2, R3a, R3b | Re-added from `config.rs` and `driver.rs`: correct as sums `[INF]`, except ES2-01. R3a rests on the 0.2 s background limit `[UNV in code]` |
| Shutdown flag (E-4) | Sound: flag before taking instances, checked under each creation lock; old handles get `Closed` from the shut-down driver `[OBS]` |
| Section 11.9 | C3, C4, C6 readiness, ruling 2 and the C7 simplification are compatible. The retry rule fits DD-APP-13 ("`failed` or leaves it for retry") but see ES2-03, ES2-04 |
| Later rulings on `.3.108` | A-3 and 2.6 agree with "stop retrying" and with the approved stop and end replies. Section 7's last paragraph is out of date (ES2-02) |
| `.164` ES-01 to ES-05 | Dispositioned as stated; acceptance met |
| Estimate 7 to 11 days | Adds up. Low confidence is right; treat 7 as optimistic (ES2-08) |

### 6.3 Findings (Minor)

| ID | Finding | Required action | Needed before |
|---|---|---|---|
| ES2-01 | Fallback column, P3: "14/15 · 23" holds only for a request wanting 3 lines. Any other count needs the prepare wait: 19/20 · 28 `[INF]`. Also a start queued behind a drain can report failure at about 14 s, not 11 | Footnote both | Controlled text |
| ES2-02 | Section 7 closing paragraph lists DEC-2 (stop retrying) as not decided. Brian decided it 2026-12-03 (`.3.108`), before v0.2. R3b separately relies on cancelling a superseded search, which DD-APP-12 already requires `[INF]` | Replace with the text at the end of 6.5; correct R3b wording | The G2 (done by 6.5) |
| ES2-03 | "Retried with the worker's backoff": section 11.9 C6 defines backoff for Store `Busy`/`Unavailable` only. Delay, holding the job and heartbeating meanwhile, stop interrupting the wait, and what resets "in a row" are not stated | State: keep the job, heartbeat per C3, wait with a stop-interruptible delay (value `ESTIMATE`), reset on a completed ply. A `HandshakeTimeout` also comes from the prepare wait (`driver.rs expect`); count it the same | Build |
| ES2-04 | `.3.95.2` is being built now without the rule. E-1 without it lets one slow start fail a job until the next app start | E-1 must not merge before the worker rule; tell the `.3.95.2` owner, no scope change mid-task | Merge of E-1 |
| ES2-05 | Shutdown order joins the worker (step 3) before sessions are suspended (step 5). IFP-APP-05 tells the worker to stop, suspends sessions, and joins before the Store closes `[OBS]`. A worker waiting on a blocked write would delay journal flush inside the 5 s stop budget | Signal at step 3, join after step 5 | Controlled text |
| ES2-06 | "Bounded by the 1 s shutdown allowances": a ready but hung process can take three of them (about 3 s), and a blocked `stop` write up to 5 s (engine SDD AN-EN-08 R-5) `[INF]` | Say so; measure in T-9 | Controlled text |
| ES2-07 | Early start: "first attach ... not suspended" and "once per session" do not say what happens if the first attach is to a suspended game that is then resumed. Section 6 text list omits functional decomposition's "start lazily / Restart rule" paragraph (near line 826), architecture performance rows that say engines start lazily, DD-APP-11 failure text and IFP-APP-05 detail; the `FakeEngine` also has to follow E-1, E-2 | Define as "first attach at which the conditions hold"; extend the list | Controlled text |
| ES2-08 | T-E9 needs `chess play`, which is not built; T-E1 reboot runs and the fake changes are not clearly in the days | Move T-E9 timing parts out, or note the dependency | Plan |

`ANA-1` spy reading (2.6) and the F-3.1/F-3.7 notes still need the systems engineer.

### 6.4 Not analyzed

Builds, tests, timing; real engine behaviour; whether a line change without `isready` is safe (that is T-E3); memory use; front-ends and protocol; worker code in progress.

### 6.5 The G2 in plain language

All times are added-up time limits from the code, not measurements. Each item is a yes or no.

1. **Start while saving.** When you ask for analysis, the app starts the engine while it saves the "analysis used" mark. Nothing is analyzed until the save is confirmed. If the engine fails to start, the app still finishes trying to save, then tells you; the game may be marked although you saw no analysis. **Recommend yes.**
2. **One start try for the analysis engine.** Every start of the analysis engine gets one try: when you ask, in advance, for background evaluation, and after it has died. Today it tries twice. When you are waiting, failure is normally reported within about 11 seconds. If the engine did not answer, the app tries once more quietly; your retry can still fail. Computer opponents keep two tries. Background evaluation of a finished game tries a second time; if that also fails, the game stays unevaluated until the next time you start the app. The cost: an engine that is only slow to start now fails where a second try might have worked. **Recommend yes.**
3. **Skip a wait only if a real-engine test passes.** The test tries every change among 1 to 5 analysis lines, about 100 times each, with other positions in between; every run must give the right number of legal lines with no failure or hang. If it passes, the app changes the line count without waiting and keeps the engine's memory from earlier analyses, so repeating an analysis may give somewhat different results; differences are reported to you but do not fail the test. If it fails, the waits stay, the engine is started already set to 3 lines, keeping its memory is not promised, and some ordinary requests can take up to about 28 seconds. **Recommend yes.**
4. **Start when a Training game begins.** For a Training game, new or resumed, the app starts the analysis engine in the background when the game is first shown. You do not wait for it. It uses memory (amount not measured) until you close the app, even if you never ask for analysis. If this start fails you see nothing until you ask. Strict games and computer-against-computer games do not start it. It makes the usual first analysis faster, not the worst case. You chose this against the earlier advice to measure first. **Recommend yes, as your choice, with the memory and start-up measurements before merge.**
5. **Clean closing.** Once the app is closing, no new engine can be started, and one that is still starting is stopped, not waited for. **Recommend yes.**
6. **Known slow cases while building.** Analysis can still take more than 25 seconds: about 33 to 36 when another game's analysis is using the engine (no limit if several are waiting), about 33 if the engine dies during the save, about 26 if your own previous analysis will not stop, and about 37 if a background evaluation will not stop. Some small delays are not counted. You accept this for building only and decide again before merge, with measurements. This is not a merge approval. **Recommend yes.**
7. **Update the documents.** The architecture, engine and app designs and the function list are changed to match, including the statements that engines start only when first needed and that a failed start is tried twice. No requirement statement changes; the systems engineer still has to confirm that and add notes to the function list. Effort for the whole change is estimated at 7 to 11 working days, low confidence, likely not at the low end. **Recommend yes.**

Already decided, not part of this approval: if you stop, ask again or move while the app is still retrying the save, it stops retrying and starts no search, and a save already under way may still mark the game; the stop and end reply rules are approved, message formats later. Still open: what the screen does when the 25-second limit runs out.
