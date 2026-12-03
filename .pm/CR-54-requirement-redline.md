# CR-54 requirement redline (proposed text)

| Field | Value |
|---|---|
| Artifact ID / version | CR54-SE-REDLINE-01 / 0.3 (aligned to design delta 0.2; supersedes 0.2) |
| Date | 2026-12-02 |
| Owner / stance | Systems Engineer / Engineer |
| Status | **DRAFT. Nothing here is approved, applied or binding.** Brian Prascher chose only the option ("Go with option A", relayed, `chess-a0r.3.113`). Approval of this text is CR-54 items A1 to A3 at gate `chess-cn6` |
| Inputs | `.pm/CR-54-scope-simplification-2026-12-02.md` (sections 3, 4, 7); `.pm/SCOPE-simplification-SA-2026-12-02.md` (sections 3, 5, 6); `docs/requirements.md`; CR-49 and CR-51 verification traces; for 0.2: `.pm/CR-54-independent-review.md` (R01 to R08, C1 to C6) and `.pm/CR-54-design-delta.md` |
| Source state | Working tree at commit `b01458c`. Anchor edits by ID and quoted text, not line number: work order W6 may be editing the Decision Log in parallel |
| Not changed | DAT-5, DAT-7 base statement, NFR-2, NFR-9, RULE-5 statements and pass criteria. No ID is renumbered or reused |

Placeholders `<approval date>`, `<quotation>` and `<tracker id>` are filled only from Brian's recorded approval. "CR-54 s3.n" means item n of section 3 of the CR draft.

## 1. ASM-SCOPE-1 (CR-54 s3.1; approval items A1, A2)

**Old text:** none (new).

**New text,** placed under the heading `## 5. Persistence & Data` and repeated in the Decision Log entry:

> **ASM-SCOPE-1 (assumption; to be confirmed by Brian Prascher).** No build able to write user data has been distributed, and no existing store or journal must be kept readable.
> - **Expiry:** the assumption expires at the first distributed build that can write a store. From then on, stored-format rules are one-way.
> - **Limits:** NFR-2 crash safety for the current version is not relaxed. DAT-5, DAT-6, DAT-7 and PLAT-5 are not waived.
> - **If false:** any legacy store or journal found gets no special recovery. Stop and raise a change request before relying on this assumption further.
> - **Owner:** Systems Engineer (register); Brian Prascher (confirmation). **Confirm by:** CR-54 approval. **Check expiry:** at every release gate, before the first build is distributed.

| Item | Content |
|---|---|
| Source of first two sentences | CR-54 s3.1; SA assessment section 1 |
| Evidence | SA assessment section 1, one Mac only. Other Macs, copied build trees and custom `--data-dir` locations were **not checked** `[UNV]`. Not re-run by this author |
| Decisions affected (CR-54 s4) | `chess-a0r.21.8` (CR-46 Option A, legacy-tolerant replay); GATE-115 Option B (`chess-ama` comment), `.21.9`, `.3.102`; `chess-a0r.22.7` (L1); `.22.8` (D1 launch floor) |
| TBC-54-A (proposed label) | What "distributed" means (for example, a copy of your own build on a second Mac used for real games). Proposed reading: any build made available for use outside development and test, including to the owner for real play. Owner: Brian. Close by: CR-54 approval |
| ID note | The register uses `ASM-n`. The name `ASM-SCOPE-1` is kept as the CR gives it |

## 2. DAT-7: withdraw the four CR-51 draft bullets (CR-54 s3.2; A1)

Supersedes on approval: the remaining scope of CR-51 (`chess-a0r.3.110`, gate `chess-bxr`) and CR-50 (`chess-a0r.3.105`, gate `chess-y84`); the legacy replay direction of `chess-a0r.21.8`.

### 2.1 DAT-7 statement (unchanged, quoted for reference)

```text
Each user action that changes the data store (register, rename, archive, change settings, generate computer Players, reset, import, restore) shall either complete in full or leave the store as it was, and when it fails, the front-end shall show a message that names the failure and the user's next step (NFR-9). When the move journal of an unfinished game cannot be read in full at resume, the Game shall resume the game from the longest intact run of moves that the journal or the store holds, and tell the user how many moves were recovered. If neither holds a readable game, the Game shall offer to void it: the game then has no result, termination reason "voided: unreadable", and no effect on any Elo or statistic.
```

### 2.2 Old text: four bullets, verbatim

```text
- **CR-51 controlled amendment draft (B15, 2026-12-02; TBR at GATE-115 G2):** For an unfinished game with a structurally readable journal and no previously published semantic-recovery intent, the Game shall establish the domain-replayable boundary before applying journal facts to the Store projection during startup or resume. A historical computer–computer draw offer is replayed under the legacy compatibility rules; it is not by itself a semantic error. If replay rejects a later fact, the Game shall not apply that fact or a later source-journal fact to the Store projection as part of this recovery. The Game shall expose no writable session until the selected replayable run, active journal and Store projection agree and any pending computer–computer offer has been resolved. This draft does not claim that prior versions could not already have applied an invalid suffix; handling such a pre-existing projection must be specified and verified by the Store/App design before G2.
- **Selected run and preserved history (CR-51 draft):** For semantic-invalid source history, the recovered source prefix ends immediately before the first rejected fact; no later source fact is skipped into that prefix. The Game shall preserve the complete original source journal byte-for-byte, including the rejected fact and all trailing bytes, before replacing the active journal. If preservation or reconciliation cannot complete, the Game shall retain the original source bytes accessibly and expose no writable session. DAT-7's existing journal-or-Store longest-intact-run obligation remains; how Store-ahead records are selected and validated without admitting a rejected source suffix remains TBR by the System Architect and Systems Engineer before G2. No unvalidated Store-synthesized record is treated as an approved extension by this amendment.
- **Physical damage and user outcome (CR-51 draft):** A physically torn, malformed or otherwise structurally damaged journal remains subject to DAT-7's existing physical-damage recovery and torn-tail rules; semantic validation must precede application of any structurally recovered facts. A readable run alone is not grounds for the DAT-7 void offer. On successful recovery, the Game shall report the count of selected `Move` facts exactly once each, including moves later removed by takeback and any Store-synthesized `Move` fact only if selected under the reviewed reconciliation rule. If recovery cannot complete, the Game shall identify the failure and offer an actionable retry or support step; it shall not claim an export action until supported. Exact frontend presentation and the Store-ahead selection rule remain TBR before G2. The existing neither-readable void condition is unchanged.
- **Verification / trace (CR-51 draft):** Proposed cases and source links are recorded in `docs/engineering/CR-51-DAT7-first-open-verification-trace.md`; all cases and permanent-ID registration are **TBR / Not Run**. Tests must distinguish process interruption from device power loss. No power-loss or supported-volume claim is established by this amendment.
```

### 2.3 New text

Insert before the four bullets:

> **Withdrawal (CR-54, `<approval date>`).** The four CR-51 draft bullets below are withdrawn. They were drafted for journals and stores that ASM-SCOPE-1 states do not exist, were never approved at GATE-115 G2, and bind nothing. The DAT-7 statement, its rationale and its verification cases dated before CR-51 remain in force.

Then keep each bullet's wording and prefix it as follows:

```text
- **WITHDRAWN by CR-54 on `<approval date>`; history only, not binding.** **CR-51 controlled amendment draft (B15, 2026-12-02; TBR at GATE-115 G2):** For an unfinished game with a structurally readable journal and no previously published semantic-recovery intent, the Game shall establish the domain-replayable boundary before applying journal facts to the Store projection during startup or resume. A historical computer–computer draw offer is replayed under the legacy compatibility rules; it is not by itself a semantic error. If replay rejects a later fact, the Game shall not apply that fact or a later source-journal fact to the Store projection as part of this recovery. The Game shall expose no writable session until the selected replayable run, active journal and Store projection agree and any pending computer–computer offer has been resolved. This draft does not claim that prior versions could not already have applied an invalid suffix; handling such a pre-existing projection must be specified and verified by the Store/App design before G2.
- **WITHDRAWN by CR-54 on `<approval date>`; history only, not binding.** **Selected run and preserved history (CR-51 draft):** For semantic-invalid source history, the recovered source prefix ends immediately before the first rejected fact; no later source fact is skipped into that prefix. The Game shall preserve the complete original source journal byte-for-byte, including the rejected fact and all trailing bytes, before replacing the active journal. If preservation or reconciliation cannot complete, the Game shall retain the original source bytes accessibly and expose no writable session. DAT-7's existing journal-or-Store longest-intact-run obligation remains; how Store-ahead records are selected and validated without admitting a rejected source suffix remains TBR by the System Architect and Systems Engineer before G2. No unvalidated Store-synthesized record is treated as an approved extension by this amendment.
- **WITHDRAWN by CR-54 on `<approval date>`; history only, not binding.** **Physical damage and user outcome (CR-51 draft):** A physically torn, malformed or otherwise structurally damaged journal remains subject to DAT-7's existing physical-damage recovery and torn-tail rules; semantic validation must precede application of any structurally recovered facts. A readable run alone is not grounds for the DAT-7 void offer. On successful recovery, the Game shall report the count of selected `Move` facts exactly once each, including moves later removed by takeback and any Store-synthesized `Move` fact only if selected under the reviewed reconciliation rule. If recovery cannot complete, the Game shall identify the failure and offer an actionable retry or support step; it shall not claim an export action until supported. Exact frontend presentation and the Store-ahead selection rule remain TBR before G2. The existing neither-readable void condition is unchanged.
- **WITHDRAWN by CR-54 on `<approval date>`; history only, not binding.** **Verification / trace (CR-51 draft):** Proposed cases and source links are recorded in `docs/engineering/CR-51-DAT7-first-open-verification-trace.md`; all cases and permanent-ID registration are **TBR / Not Run**. Tests must distinguish process interruption from device power loss. No power-loss or supported-volume claim is established by this amendment.
```

If U1 is ruled A or B, add the matching bullet from section 4 after the pre-CR-51 verification bullet and before the withdrawal note. If deferred, add the open-item pointer from section 4.3 there.

### 2.4 What the withdrawal removes (reviewer should check)

| Withdrawn obligation | Still required elsewhere? |
|---|---|
| Validate by domain replay before applying journal facts to the store projection at first open | No. Dropped |
| Legacy computer-vs-computer offer replay and resolution before a writable session | No. Dropped (ASM-SCOPE-1) |
| Recovered prefix ends before the first rejected record | Only if U1 is ruled A (section 4) |
| Preserve the complete source journal byte for byte when replay rejects a record | **Not stated by the DAT-7 base statement, NFR-2 or NFR-9.** Architecture D-83 and D-129 keep damaged files for physical damage; that is design and does not name replay rejection. This differs from the SA classification "already follows" (assessment section 2.1). Both U1 alternatives restore it; a deferral leaves it unstated |
| Count every selected `Move` fact exactly once, including taken-back and store-synthesized moves | No. DAT-7 still requires telling the user how many moves were recovered; the counting rule is unspecified |
| Actionable retry or support step on failure | Yes, NFR-9 ("where one exists, the user's next step") |
| No claim of an export action until supported | No. Dropped |
| No writable session until journal and store agree | Not stated as such. Dropped |
| Existing neither-readable void condition and physical-damage rules | Yes, DAT-7 base statement and its verification |

## 3. DAT-8 restated (CR-54 s3.3; A1)

Supersedes on approval: the marker candidate of CR-45 (`chess-a0r.23`; its goal and DAT-8 intent are kept); CR-49 (`chess-a0r.3.104`, gate `chess-9fd`); L1 (`.22.7`), D1 (`.22.8`), v1.2 boundary and observable (`.22.9`); remaining CR-52 scope (`chess-a0r.3.111`, gate `chess-kqz`). **In part:** Brian's Option A on finding `.3.81.8` (`chess-a0r.3.81.8.3`, 2026-12-01: an interrupted set-aside remains non-openable until safely resumed, with a marker as candidate design). See 3.4.

### 3.1 Old text, verbatim

```text
### DAT-8 (CR-49 / CR-45, controlled reconciliation 2026-12-02) Interrupted Store set-aside

While a marker-aware Store set-aside operation is incomplete, the Game shall not report the affected data directory as a successfully initialized first-launch store.

- **Scope and boundary:** This child of DAT-5 applies forward only to operations started by marker-aware binaries. The incomplete state begins after exclusive ownership, preflight and durable publication of the set-aside intent, before the first provenance move; it ends only after the moves and resulting state have been verified and intent removal is durable. Pending or invalid intent must be detected before first-launch classification. The Store/App outcome must not present a successful first launch during pending recovery. Store recovery may be resumed through the controlled `create_fresh` path; the exact interfaces remain subject to CR-45 G2.
- **Legacy limitation (L1):** Pre-marker ambiguous partial set-asides remain outside DAT-8; retain the existing D-126/D-127 legacy classification and do not infer incomplete operation from `missing-*` archive presence. The pre-marker misclassification risk `chess-a0r.22.14` remains open; this scope decision does not accept that risk.
- **Release constraint (D1):** Before release of a binary that can create a marker, demonstrate an enforceable older-binary launch floor for marker-bearing stores; otherwise defer marker-producing release. No downgrade risk acceptance is implied.
- **Rationale / source:** DAT-5; Brian's CR-45 decisions `chess-a0r.22.7`, `.22.8`, `.22.9`; approved CR-49 `chess-a0r.3.101`; finding `chess-a0r.3.81.8`. DAT-5's existing statement and prior history remain intact. This is controlled reconciliation for review, not a G2/G3 pass or implementation authorization.
- **Verification:** Component tests `CT-ST-091`–`CT-ST-093` and integration test `IT-DAT5-01`, with method, levels, boundaries and pass criteria in `docs/engineering/CR-49-DAT8-verification-trace.md`. All are planned, not run. Process termination evidence does not establish power-loss durability. The expected macOS/internal APFS deployment is not a verified supported-volume matrix; power-loss, volume coverage and root-lock integration gaps remain accepted open risks `chess-a0r.22.11`–`.22.13` for G3/release review.
- **Priority:** Must for the forward-only CR-45 scope.
```

### 3.2 New text (one proposed sentence set)

> ### DAT-8 (CR-49 / CR-45; restated by CR-54, `<approval date>`) Interrupted Store set-aside
>
> While a Store set-aside is incomplete and the data directory still holds data that marks the earlier store as lost, the Game shall not report that directory as a successfully initialized first-launch store.
>
> - **(a) New identity:** a store that the Game creates after a set-aside, interrupted or not, shall not take the identity of the earlier store.
> - **(b) Preservation:** through a set-aside, its interruption, any retry and the first launch that follows, the Game shall keep every file that holds data of the earlier store, unchanged, in the data directory or in a set-aside folder.
> - **Terms:** a *Store set-aside* is the operation that moves what remains of a lost store into a `missing-<date>` folder before a new store is created (DAT-5; architecture D-119, D-127). *Data that marks the earlier store as lost* is any item that, by itself, makes the open report a missing store, given the state of `chess.db` (architecture 7.1 when absent; D-126 and D-137 when empty or schemaless). A store's *identity* is the value that ties its journals and backups to it (`store.id`).
> - **Completion:** once no marking data remains in the data directory, the set-aside is complete for this requirement, and a later open may create the new store, subject to (a) and (b). A retry may place the remaining items in a further `missing-<date>` folder.
> - **Rationale / source:** DAT-5; D-119 (nothing is deleted); finding `chess-a0r.3.81.8`; CR-54 (`chess-a0r.3.114`); review finding FND-CR54-R04. An interrupted set-aside must not look like a clean first launch, take over the lost store's identity, or damage what is left of it.
> - **Earlier wording:** the CR-49 statement, its scope, legacy limitation (L1) and release constraint (D1) are withdrawn and kept in the history note below.
> - **Verification:** T (component) V54-01, V54-02, V54-06; T (Store and App integration) V54-03; I and A (design) V54-04; see section 5 of the CR-54 redline, to be moved to `docs/engineering/CR-54-DAT-verification-trace.md` when applied. All are planned, not run. Process-interruption results are not evidence of behavior under power loss; NFR-2 is unchanged.
> - **Priority:** Must.

Below it, add the text of 3.1 under the line: `**History (withdrawn by CR-54, <approval date>; not binding).**` Demote its heading so that only one DAT-8 heading remains.

### 3.3 Wording history (not offered for approval)

| Version | Sentence | Why replaced |
|---|---|---|
| CR draft s3.3, as received | "While a Store set-aside is incomplete, so that data of the earlier store that marks it as lost is still in the data directory, the Game shall not report the directory as a successfully initialized first-launch store." | "so that" can be read as purpose. The PM aligns s3.3 to 3.2 (C5) |
| Redline 0.1 | Same main sentence as 3.2, without (a) and (b); term defined by "the open of an uninterrupted data directory in the same state" | R04: it did not require the safe reorder; the term was hard to test |

### 3.4 What (a) and (b) require, and Brian's earlier choice

| Point | Analysis |
|---|---|
| Safe reorder | `[INF]` With an empty `chess.db`, `store.id` alone does not mark a lost store (D-137), so the main sentence alone is met by the built `store.id`-last order. Under (a) that order fails: the state with an empty database and only the old `store.id` (with or without sidecars) opens as a first launch with the old identity. D-158 (`store.id` first) is the proposed design that meets (a). (b) is the reason non-provenance items such as a leftover `-wal` must leave before a state can be accepted (delta 5; R-NF4-4). The order itself stays design, in D-158 |
| Scope of (b) | It does not cover a file that holds no data: the empty or schemaless `chess.db` in which the new store is built (D-127) and scratch files of a stopped process (D1-01; delta OP-W2-3) |
| Finding `.3.81.8` | Its acceptance ("a valid-`store.id` partial move is never accepted by `Store::open` as first launch; test proves Missing/no writes and successful safe retry") would be closed on the D-158 property that no partial move leaves a valid old `store.id` behind, with (a), V54-01 and V54-02 as evidence. No closure is made here |
| "Non-openable until safely resumed" (`.3.81.8.3`) | **Not kept as worded.** Under 3.2 the directory may open as new once nothing marking remains, without a retry, and a retry does not resume the same archive. `[INF]` Keeping those words needs a persistent record that a set-aside is unfinished, which is the marker design that Option A of CR-54 removes. Brian must say that he replaces that part of his earlier choice (A1/A4); if he does not, CR-54 Option A and this text need rework |
| Compound requirement | The main sentence, (a) and (b) are three obligations under one ID, because CR-54 keeps the ID. New IDs for (a) and (b) are the alternative if the reviewer or Brian prefers one obligation per ID |

### 3.5 Redline assumptions, reconciled by review section 3

| ID | Assumption | Status |
|---|---|---|
| A-54-1 | No on-disk marker, new lock, public API, error or stored format | Holds. Behaviour still changes: moved set, `SetAside.moved` order, restore on split directories (3.7) |
| A-54-2 | Order: `store.id` first, then entries that are not provenance traces (D-137), then provenance traces; syncs after archive reservation, after `store.id`, before the first provenance rename, and after the last rename | Holds with the added barrier (D-158) |
| A-54-3 | Missing-store classification in the open is unchanged | **No longer holds as proposed:** delta 0.2 adds `chess.db.pre-restore-*` to the D-137 provenance traces (A4b). The DAT-8 term then reads D-137 as amended. If Brian says no, it holds |
| A-54-4 | A retry may use a new archive folder (`-2`); the returned `SetAside` names only that one | Holds. User text must not point only to the latest folder: backups may be in an earlier one |
| A-54-5 | An empty readable `chess.db` stays in place (D-127) | Holds |

### 3.6 Restore copies `chess.db.pre-restore-*` (FND-CR54-R01, C1)

`[OBS]` `restore.rs` keeps the replaced database as `chess.db.pre-restore-<ms>` (with its `-wal` and `-shm`) and never deletes it. The set-aside does not move these names. `[INF]`, not run: with `chess.db` absent they keep the open reporting a missing store, so "start fresh" cannot finish; beside an empty `chess.db` alone they do not stop a first launch. This defect exists before CR-54. Redline 0.1 missed it.

- **Proposed (delta 0.2, 5.1):** D-158 moves every root entry whose name starts with `chess.db`, except `chess.db` itself, so these copies and any hand-made `chess.db*` file are moved. They may hold earlier data, so DAT-8 (b) covers them.
- **Open (A4b, Brian):** whether `pre-restore` copies are also provenance traces beside an empty database; the delta recommends yes (amends D-137). If no, they are still moved, but an empty `chess.db` beside only these copies may open as new, with the copies untouched.
- **If the move is deferred:** a Major finding is needed, and package 1 must say that "start fresh" fails for a store that was ever restored.

### 3.7 Restore and import on a split directory (FND-CR54-R02, C2)

`[OBS]` Restore returns `Corrupt` when `store.id` is absent. `[INF]`, not run: with `store.id` moved first, every interrupted set-aside refuses restore, and only a "start fresh" retry works. DAT-5 offers restore after a failed integrity check, and import for a missing store; this is a change in what works on a split directory. V54-06 checks it. `[OBS, delta 5.3]` Import needs an opened store, so it cannot act on a split directory; recovery-mode App behaviour is `[UNV]`. Next step shown to the user (NFR-9, delta 5.3 and 6.5): choose "start fresh" to finish, then import from a backup or export in a `missing-<date>` folder, looking in all such folders. Brian decides at A4c.

## 4. U1: replay rejection of a structurally valid journal (CR-54 s3.2; A3)

Question: does DAT-7 "cannot be read in full" include a CRC-valid record that game replay rejects? No earlier human decision on U1 is superseded; it is a new ruling. Choose A, B or defer. **None is selected here.** The SA recommends A with low confidence (assessment section 2.3).

**State this with item A3 (FND-CR54-R07):** the DAT-7 base statement does not require keeping the source journal when replay rejects a record, so the SA classification "already follows" is not supported. **If U1 is deferred, no requirement keeps those bytes in the meantime.** Alternative A also needs Brian's reading against RULE-5 and NFR-2 for acknowledged moves after the rejected record; alternative B leaves a game that can be neither played nor voided and holds its slot.

`[OBS]` `crates/chess-app/src/resume.rs` returns `ResumeAppError::Replay` and recovers nothing. App SDD UT-APP-30 (D-79) says an illegal `uci` or a `fen_after` mismatch stops replay with `JournalUnreadable`.

### 4.1 Alternative A (yes: resume the replayable prefix)

**Old text:** none (the DAT-7 statement is unchanged). **New bullet:**

> - **Amended `<approval date>` (CR-54, U1 ruling A).** A journal also "cannot be read in full" when its records are structurally intact but game replay rejects one of them. An intact run, held by the journal or by the store, ends before the first rejected record and includes nothing after it. In this case the Game shall keep the original journal byte for byte.
>   - **Verification:** I: a journal with a valid prefix, one rejected record and a later valid record, once with the store behind and once with the store already holding all records: the game resumes with exactly the prefix moves and their last recorded clocks; the user is told how many moves were recovered; the original bytes are unchanged and retrievable; no rejected or later record is in the resumed game or in the stored moves of that game; a second resume gives the same result. I: rejection before any readable game, in both journal and store: the void offer appears (existing DAT-7 case).

| Consequence | Note |
|---|---|
| Moves after the rejected record are not resumed | Possible tension with RULE-5 and NFR-2 if such moves were acknowledged. Bytes are kept, but kept bytes are not a resumed move. Brian's ruling should state that he reads DAT-7 as governing this damage case |
| Store already applied the journal | A store correction may be needed `[UNV]`; SA path not inspected |
| Work | App A work; about 2 to 4 h, low confidence (SA); not in CR-54 |

### 4.2 Alternative B (no: fail closed)

**Old text:** none. **New bullet:**

> - **Amended `<approval date>` (CR-54, U1 ruling B).** A structurally intact journal with a record that game replay rejects is not a journal that "cannot be read in full" under this requirement. When this occurs at resume, the Game shall neither resume nor offer to void the game, shall leave the journal byte for byte unchanged, and shall show a message that names the failure and the user's next step (NFR-9).
>   - **Verification:** I: the same fixtures as alternative A: no writable session, no void offer, journal bytes identical before and after two attempts, message shown with the failure and next step.

| Consequence | Note |
|---|---|
| The game stays unfinished and cannot be played or voided | `[INF]` It keeps its GAME-4 slot, so the user cannot start another game in that mode with that Player until a later change. Next-step wording is TBD |
| RULE-5 resume and NFR-2 | Not met for this game while it cannot be resumed. The ruling must say whether this is a stated exception; this text does not make one |
| Design records | UT-APP-30 / D-79 use of `JournalUnreadable` must be reconciled (SA) |

### 4.3 Deferred open item (if neither is chosen now)

New row in the TBD/TBR/TBC register. `TBD-37` is the next free number at `b01458c`; confirm it when applying.

> | TBD-37 | DAT-7: whether a structurally intact journal with a record that game replay rejects "cannot be read in full"; the resulting behavior; and preservation of the journal bytes | DAT-7, RULE-5, NFR-2, NFR-9 | Systems Engineer (prepare); Brian Prascher (rule) | Before acceptance of chess-app Part A (`chess-a0r.3.12`) | Open (CR-54). Until ruled, replay rejection gives no recovery (RSK-S5, not accepted), no requirement keeps the journal bytes, and no behavior claim is made |

Pointer bullet under DAT-7: `**Open (CR-54, <approval date>):** replay rejection of a structurally intact journal is open as TBD-37.`

A deferral needs a tracker item with that owner and close-by, linked as a dependency of `chess-a0r.3.12` acceptance.

## 5. Trace and RVTM changes (CR-54 s3.4, s3.7)

### 5.1 Records to supersede (history kept)

| Record | Proposed change | CR-54 item / superseded decision |
|---|---|---|
| `docs/engineering/CR-49-DAT8-verification-trace.md` | Add header: "Superseded by CR-54 on `<approval date>`; history only". CT-ST-091, CT-ST-092, CT-ST-093, IT-DAT5-01 and A-DAT8-01 withdrawn, Not Run, never reused | s3.4; CR-49 `.3.104`, CR-45 `.23`, `.22.7` to `.22.9` |
| `docs/engineering/CR-51-DAT7-first-open-verification-trace.md` | Same header. DAT7-CR51-01 to -05, V51-01 to V51-08 and TBR-51-01 to -04 withdrawn or moot; none passed. Close TBR-51-01/02 as moot, not as resolved | s3.2, s3.4; CR-51 `.3.110`, CR-50 `.3.105`, `.21.8` |
| `docs/requirements.md` change-history row below | Keep verbatim; append: " **Withdrawn by CR-54, `<approval date>`.**" | s3.2; CR-51 `.3.110` |
| Decision Log row "2026-12-02, CR-49 controlled reconciliation" | Unchanged (history); superseded by the new entry | s4; `.3.104` |
| Decision Log row "2026-12-01, Tracker CR-45 (B12)" | Unchanged; superseded in part: marker candidate, L1, D1, v1.2, planned gates. Evidence-risk records follow A6 | s4; `.23`, `.22.7` to `.22.13` |
| Decision Log row "2026-12-01, Tracker CR-46 (B11)" | Unchanged; superseded in part: legacy-tolerant replay and app recovery, and (only if A5) the `.3.96` path. Strict new writers stand | s4; `.21.8`, `chess-a0r.26`, `.21.9` |
| Decision Log row "2026-12-02, Tracker CR-49 and CR-50 (B13, B14)" | Unchanged; superseded: CR-49 marker alignment, CR-50 remaining scope, Option B at `chess-ama` | s4; `.3.104`, `.3.105`, `.3.102` |
| Decision Log row "Tracker CR-51, CR-52 and CR-53 (B15)" | Unchanged; the CR-51 and CR-52 parts are superseded. CR-53 is not touched | s4; `.3.110`, `.3.111` |
| Decision Log row "Tracker CR-54: DRAFT" | Unchanged; its draft status is overtaken by the new entry | s9 of this CR; `.3.113` |
| `chess-a0r.3.81.8.3` (tracker decision, 2026-12-01) | Superseded in part (3.4), only if Brian says so | s3.3; review R03 item 2 |

```text
| **CR-51 draft (B15)** | 2026-12-02 | DAT-7 first-open semantic recovery ordering, preservation, count and user-outcome clarification drafted under approved CR-51 work scope (`chess-a0r.3.110`); see `docs/engineering/CR-51-DAT7-first-open-verification-trace.md`. Contract remains TBR at GATE-115 G2; proposed verification is Not Run. Original DAT-7 text is retained. |
```

### 5.2 Proposed trace rows

New file at application: `docs/engineering/CR-54-DAT-verification-trace.md`.

| Requirement | Parent / source | Allocation (proposed; SA to confirm) | Verification | Status |
|---|---|---|---|---|
| DAT-8 (restated, with (a) and (b)) | DAT-5; `.3.81.8`; CR-54 s3.3; R04 | F-6.7, F-6.5; D-158 (proposed); `chess-store` set-aside and open; App recovery presentation | V54-01 to V54-04, V54-06 | Planned, not run |
| DAT-7 U1 bullet (A or B only) | DAT-7; RULE-5; NFR-2; NFR-9; CR-54 s3.2 | F-6.3; App resume, `chess-store` journal | V54-05 (the case in 4.1 or 4.2) | Conditional on A3; not in CR-54 work |
| ASM-SCOPE-1 | CR-54 s3.1 | Release gate checklist | Inspection: confirmation recorded; expiry checked at each release gate | Unconfirmed |

IDs V54-01 to V54-06 are **provisional**: the CR-49 trace records that no project-wide test ID catalog has been identified. The verification owner (Systems Engineer) registers permanent IDs before execution.

| ID | Method / level | Setup | Success criterion (all must hold) |
|---|---|---|---|
| V54-01 | T / Store component (DAT-8 main sentence, (a), (b); D-158) | Lost-store fixtures holding every kind of item the set-aside moves, each provenance kind alone and all together, with `chess.db` (a) absent and (b) empty or schemaless and readable. One fixture is produced by a **real restore**, so that `chess.db.pre-restore-*` copies exist; one holds a `chess.db.bak` file without `-v`, `chess.db.restoring` sidecars and an unnamed `chess.db.old`. The `pre-restore` copies count as a provenance kind only if A4b is yes. Interrupt by injected error and by process kill after archive reservation, after each rename and at each sync; then call `Store::open` before any retry | While any marking item remains: no initialized store is returned (the result is the missing-store report; in hot-journal fixtures another refusal is allowed until verified), no store data is created or changed and no new identity is written. Where none remains: open may complete first launch and the new `store.id` differs from the old one. In every case every file holding earlier data is present with identical bytes in the data directory or an archive. Excluded from manifests: scratch files of stopped processes (`.store.id.tmp-*`, delta OP-W2-3) and the empty database being built |
| V54-02 | T / Store component (DAT-8 (a), (b)) | From each V54-01 state that does not yet open, retry the set-aside, including the real-restore fixture; also interrupt one retry and retry again | Retry completes first launch; a path and byte manifest shows nothing holding earlier data deleted, overwritten or changed; items may be split across `missing-<date>` folders; new identity differs |
| V54-03 | T / Store and App integration | Representative partial states for (a) and (b), opened through the App | The App presents no successful first launch while the Store reports a missing store, offers the recovery path, and its text does not point only to the latest archive. **Blocked until App startup and recovery exist** (`chess-a0r.3.12.6`); not in the CR-54 task list |
| V54-04 | I and A / design | Compare the set-aside move list and order with the items the open classifies as marking a lost store, and with **every `chess.db*` name the crate writes** | Every marking item and every file holding earlier data that the product writes is moved; no state reachable between renames holds marking data yet opens as first launch, or opens with the old identity. Any difference is a finding |
| V54-06 | T / Store component (NFR-9; DAT-8 (b)) | On each V54-01 state with `store.id` moved and a marking item remaining: call restore from a valid backup path; attempt to obtain the opened store that import needs; then retry start fresh and import from the archived backup | Restore is refused and a path and byte manifest is unchanged (OP-W2-3 scratch excluded); no store handle is obtained, so import changes nothing; after the retry, import from the archived backup works. The App message is checked with V54-03 |

Not verified by these cases: power loss, supported volumes, concurrent recovery (U2). NFR-2's verification includes simulated power loss; CR-54 s3.7 does not run it for the set-aside, so that evidence stays missing, not waived. Disposition of `.22.10` to `.22.14` is A6 and is not made here. Per FND-CR54-R06, `.22.11` (power loss) and `.22.12` (volume coverage) cover renames and syncs that D-158 still performs: they should be re-scoped to the D-158 sequence, or replaced by new records for Brian's decision (RSK-S6), not closed as not applicable. The earlier acceptance covered the CR-45 path and does not carry over by itself. `.22.13` and `.22.14` can reasonably close if A2 is confirmed, with concurrency held as RSK-S4.

### 5.3 Related documents

| Document | Change | Note |
|---|---|---|
| `docs/functional_decomp.md` requirement table | Add `DAT-8 \| F-6.5, F-6.7 \| CR-54` | `[OBS]` a search found no DAT-8 allocation there. Addition beyond the CR draft; include it under A1 or raise separately |
| `docs/use_cases/README.md` and UC-26 | Add DAT-8 to the requirement map and UC-26 | `[OBS]` no DAT-8 reference found. Same note |
| Architecture D-119 **items 5 (moved set) and 7 (order)**, D-137 provenance list (A4b), D-158, Store SDD notes 14 and 35 (check 22, 29, 33), its `missing-<date>/` layout row and dated D-119 note, CR-51 Store and App sections, CR-49 App paragraphs, GATE-115 record | Owned by W2 | CR-54 s3.4, s3.5; D-119 (`chess-a0r.3.36`). D-136 confirmed `create_fresh` as D-119 specifies it, so that confirmation is also amended |
| `RELEASE_NOTES.md` | Entry for the applied amendment (draft in section 6); project rules require it. PM to add it to the `.114.1` description and acceptance | R05 |

Local coverage only: DAT-8 would have a parent, a proposed allocation and four planned cases, with zero passed. No project-wide RVTM, orphan or ID uniqueness audit was done.

## 6. Decision Log entry (draft; apply only after approval)

Row for `## Decision Log`, labelled "Tracker CR-54" under the numbering note added by `chess-a0r.3.115` (uncommitted when read):

> | `<approval date>` | **Tracker CR-54 (Option A scope reduction; `chess-a0r.3.114`; modifies B15, proposes local B16).** Choice of option, relayed: Brian Prascher, 2026-12-02, "Go with option A" (`chess-a0r.3.113`). Approval of this text: `<quotation>` (`<tracker id>`). (1) **ASM-SCOPE-1** recorded: no build able to write user data has been distributed, and no existing store or journal must be kept readable; it expires at the first distributed build that can write a store. Confirmation (A2): `<quotation>`. (2) **DAT-7:** the four CR-51 draft bullets are withdrawn; history kept; the statement is unchanged. (3) **DAT-8:** same ID, restated without the marker, L1 and D1, and adding that the new store does not take the earlier identity and that files holding earlier data are kept unchanged. Design: D-158, `<G2 result: order; syncs; moved set of every chess.db* root entry except chess.db; whether chess.db.pre-restore-* joins the D-137 provenance traces; restore refused on a split directory>`. (4) **U1:** `<ruled A | ruled B | deferred as TBD-37, owner and close-by as registered>`. (5) **Superseded:** `chess-a0r.21.8` (CR-46 Option A); `chess-a0r.26` (`.3.96` path, only if A5 is approved); GATE-115 Option B (`chess-ama` comment, `.3.102`) and choice 2 (`.21.9`); CR-50 (`.3.105`) and CR-51 (`.3.110`) remaining scope; CR-45 (`chess-a0r.23`) marker candidate, goal kept; CR-49 (`.3.104`) marker alignment; `.22.7`, `.22.8`, `.22.9`; CR-52 (`.3.111`) remaining scope; `<only if A4b is yes: D-137 provenance list gains chess.db.pre-restore-*>`; D-119 (`.3.36`) items 5 and 7, and with them the D-136 confirmation of `create_fresh` as to those items; Brian's choice on `.3.81.8` (`.3.81.8.3`) as to "non-openable until safely resumed": `<his words>`. `<only if A8 is an override: chess-a0r.27 superseded; otherwise delete this clause>`. (6) Risk records `.22.10` to `.22.14`: `<A6 disposition, record by record, including how .22.11 and .22.12 are re-scoped to the D-158 renames and syncs; or unchanged>`. (7) Finding `chess-a0r.3.96` stays Critical and open until acceptance at `chess-26s`; nothing is backdated. This entry passes no gate, closes no finding and accepts no risk. | DAT-7, DAT-8; ASM-SCOPE-1; related DAT-5, NFR-2, RULE-5 |

Change-history row (top table):

> | **CR-54 (`<proposed B16>`)** | `<approval date>` | DAT-8 restated; CR-51 DAT-7 draft bullets withdrawn; ASM-SCOPE-1 recorded; U1 `<result>`. No ID renumbered. See the Decision Log. |

If A1 is approved without A5 or A6, delete those clauses; do not assume them.

`RELEASE_NOTES.md` entry (draft; apply with `.114.1`, only after approval):

> **CR-54 requirement amendment, `<approval date>`.** DAT-8 restated (same ID) with new-identity and preservation clauses; marker scope, L1 and D1 withdrawn. CR-51 draft bullets under DAT-7 withdrawn. ASM-SCOPE-1 recorded. U1: `<result>`. Code and verification: `<state as it is; nothing is claimed run>`.

## 7. Open points

| ID | Item | Owner | Close by |
|---|---|---|---|
| A2 | Confirm ASM-SCOPE-1, including other Macs, copied build trees, custom data directories | Brian | CR-54 approval |
| TBC-54-A | Meaning of "distributed" | Brian | CR-54 approval |
| U1 / A3 | A, B or defer | Brian | CR-54 approval; if deferred, before `.3.12` acceptance |
| OP-54-1 | Byte preservation on replay rejection is unstated if U1 is deferred (2.4) | Systems Engineer | with TBD-37 |
| OP-54-2 | Residual mismatches with the design delta (section 9) | SE and SA | before package 1 |
| OP-54-6 | `ASM-SCOPE-1`: register an `ASM-n` alias when applying (`ASM-9` to `ASM-11` appear in `docs`; allocate the next free number then). `TBC-54-A` likewise | Systems Engineer | `.114.1` |
| OP-54-7 | A4b (`pre-restore` as provenance trace), A4c (restore refused on a split directory), replacement of `.3.81.8.3` wording | Brian | G2 `chess-ama` / CR approval |
| OP-54-3 | Register permanent verification IDs | Systems Engineer | before execution |
| OP-54-4 | Whether `functional_decomp.md` and use case edits (5.3) join this CR | Brian via PM | CR-54 approval |
| OP-54-5 | Re-check Decision Log anchors and the next free TBD number after the W6 edits (`chess-a0r.3.115`, uncommitted and unreviewed here) | Systems Engineer | `.114.1` |

## 8. Self-check (author; not an independent review)

- Old text for DAT-7 bullets, DAT-8 and the history row was copied from the file by script.
- No requirement ID is renumbered or reused. TBD-37 and V54-xx are provisional.
- The restated DAT-8 depends on the "data that marks the earlier store as lost" term, which points to architecture rules, and (a) names `store.id` in its term. A reviewer should judge whether that places too much design in the requirement.
- Version 0.2 has had no independent check. The review advises a short check of the corrected drafts.
- The U1 bullets each contain more than one obligation's worth of conditions; split into separate IDs if the reviewer finds them compound.
- Not run: any test or build. Not verified: SA claims beyond the source lines cited in 3.4, 3.6, 3.7 and 4, premise A2, any restore or import behaviour by execution.

## 8. Disposition of review findings (author's proposal; none is closed here)

| Finding | Disposition in 0.2 | Where | Left with |
|---|---|---|---|
| R01 Major, `pre-restore` | Accepted. `[OBS]` re-read in `restore.rs` module comment | 3.6, A-54-3, V54-01/02/04, Decision Log | SA: D-158 text. Brian: A4b |
| R02 Major, restore on split states | Accepted for the requirement and verification side | 3.7, V54-06 | SA: D-158 and App text. Brian: A4c. Import unanalyzed |
| R03 Major, supersession | Items 2 and 4 applied; items 1 and 3 reflected in 5.3 and the Decision Log; item 6 is SA's; item 5 (gate texts, task closure order) is PM's | 3, 5.1, 5.3, 6 | PM, SA |
| R04 Major, DAT-8 | Accepted: added (a) and (b), so `store.id`-last no longer complies; shorter term used; `.3.81.8` closure basis and the replaced "non-openable until safely resumed" wording stated | 3.2 to 3.4 | Brian |
| R05 Major, alignment | Redline items applied: split V54-01 criterion, scratch and hot-journal allowances, one sentence, release note, "not provenance traces (D-137)" wording | 3.3, 3.5, 5.2, 5.3, 6 | PM: CR s3.3, s3.4, s3.7, `.114.1`, `.114.4`, `.114.5`. SA: D-158 |
| R06 Major, risk records | Accepted: re-scope, do not close silently | 5.2, Decision Log (6) | PM: rewrite A6. Brian |
| R07 Minor, bytes | Agreed; statement added for A3 | 4, TBD-37 row | PM: put it in A3 |
| R08 Note, IDs | Agreed | OP-54-6 | `.114.1` |

## 9. Residual mismatches with the design delta

Rechecked against design delta 0.2 (sha1 `67ec7ab4`) by reading; nothing run.

| 0.2 item | State |
|---|---|
| M-1 `pre-restore` in D-158 | Closed (delta 5.1, 6.1); A4b open for Brian |
| M-2 restore and import effect | Closed (delta 5.3, 6.5); recovery-mode App behaviour `[UNV]` |
| M-3 "do not mark" wording | Closed in D-158 and 5.1. Delta 10 item 6 still says "non-marking"; read as "not a provenance trace" (editorial, SA) |
| M-4 DAT-8 (a), (b) citation | Closed (delta 6.4, 6.5, 6.6) |
| M-5 verification cases | Closed (delta 10 items 7, 7a, 7b). App integration (V54-03) is named in delta 6.5 but is not a row of delta 10, and stays blocked on `chess-a0r.3.12.6` |
| M-6 Store SDD layout row | Closed (delta 6.4) |
| Delta 6.6 request on V54-04 | Done: unnamed-file example removed |

DAT-8 text: delta 6.6 reports agreement. No substantive mismatch found.

## Change log

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-12-02 | Initial draft for CR-54 package 1 (work order W1). |
| 0.3 | 2026-12-02 | Reconciliation with design delta 0.2: A-54-3, 3.6, 3.7, V54-01, V54-04, V54-06, D-137 amendment in 5.3 and the Decision Log, section 9. Section 8 records the 0.2 dispositions as then written |
| 0.2 | 2026-12-02 | Correction round after CR54-IR-01: DAT-8 clauses (a) and (b) and shorter term (R04); `pre-restore` and restore on split directories (R01, R02); supersession and Decision Log rows (R03); V54-01 allowances, V54-06, one sentence, release note (R05); risk re-scoping (R06); byte-preservation statement (R07); ID notes (R08). Sections 8 disposition and 9 added. 0.1 reviewed as sha1 `f3c36b68`. |
