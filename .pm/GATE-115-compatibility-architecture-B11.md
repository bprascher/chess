# GATE-115 compatibility architecture — B11

| Field | Value |
|---|---|
| Artifact ID / version | GATE-115-SA-COMPAT-01 / 0.2 (proposal; not baselined) |
| Date | 2026-12-01 |
| Owner / stance | System Architect / Engineer |
| Baseline | B11 |
| Status | PM cross-check requested; human G2/G3 decisions remain open |
| Scope | CR-46 Option A, reconciled to SE DAT-7 recovery contract proposal v0.2 |

## Change summary v0.2

This revision incorporates PM-accepted SE input `.pm/GATE-115-DAT7-recovery-contract-proposal-B11.md` v0.2. Changed sections: recommendation and alternatives; replay/recovery contract; Store/data and source preservation; atomicity/retry; move count and user outcome; physical versus semantic damage; rollback/downgrade; verification; gate classification; UNV/open-item disposition; acceptance checklist.

**Key reconciliation:** append-only recovery remains the rule for a complete journal whose legacy offer is at EOF or followed only by valid facts. It cannot meet DAT-7 when a later semantic-invalid fact remains ahead of appended records. For that case, the proposal now requires a Store-owned, crash-recoverable semantic-prefix preservation/rebase operation: preserve the entire original file byte-for-byte in the damaged-history area, then install an active journal made from the longest semantically valid prefix and approved recovery suffix. Existing physical-damage rebase machinery is a design precedent, not evidence that this semantic trigger/API/manifest already exists. No controlled document, code, test, gate status, or risk disposition is changed here.

## 1. Recommendation and alternatives

**Recommendation: Option A with Store-assisted semantic-prefix preservation/rebase. Confidence: Medium-low.** Keep strict writers and legacy-tolerant replay. Recover ordinary EOF/all-valid suffixes through the existing append-only Suspend/Resume path. For the first later semantic-invalid fact, stop replay there, preserve the complete original journal unchanged, and rebuild the active journal from the longest replayable prefix under a Store-owned operation. Resolve a pending c–c offer in that prefix through the usual recovered-suspension sequence before exposing a writable session. Report the recovered count. This is the only evaluated Option A design here that attempts to satisfy DAT-7 for semantic-invalid suffixes while retaining full source bytes.

This depends on a new or explicitly extended Store contract and a persistent-file/database crash protocol. Existing physical damage rebase is relevant precedent but does not prove the new semantic path is supported or gate-approved. If Store cannot supply the required no-overwrite, idempotent operation, return to Brian with a concrete alternative or ask for a requirement disposition; do not fall back to append-after-invalid or silently discard history.

| Alternative | Contract | Main impact / trade-off |
|---|---|---|
| **A1. Tolerant replay, append-only recovery** | Replay legacy offer and valid suffixes; suspend/resume drops an open offer. | Appropriate for EOF/all-valid suffix. **Insufficient** for later invalid suffix: replay stops at the invalid record and future appends remain behind it, so restart fails again. |
| **A2. Tolerant replay plus semantic-prefix preserve/rebase (recommended)** | For later semantic-invalid fact, preserve whole original, rebase active journal from valid prefix, reconcile Store rows/clocks/sequence, then recover/resume. | Meets proposed DAT-7 semantics if atomicity and byte criteria are proven. Adds a Store operation/path and alters when a complete but semantically invalid journal moves to damaged history; gate/persistence classification required. |
| **B. Strict replay plus quarantine/parking** | Replay rejects legacy fact; app returns typed blocked recovery state; preserve source and park/resolve Store row before any user action. | Fail-closed, but does not itself resume the DAT-7 valid prefix. It still needs prefix extraction/rebase or a human-approved requirement exception, plus active-slot/Store consistency. More app-facing API and Store lifecycle work. |
| **C. Defer/revert** | Do not accept semantic change; handle unaccepted code through approved corrective path. | Avoids selecting an unproven recovery design but leaves policy defect open. Does not erase `.3.96` process history. |

A2 is the recommended design direction for human review, not a human-approved design. A1 cannot be represented as satisfying the full SE v0.2 contract. B is not a viable DAT-7-compliant fallback unless it also recovers from the longest readable prefix; a pure quarantine that blocks resume does not meet the current requirement text.

## 2. Drivers, assumptions, and source basis

| ID | Driver / constraint | Trace |
|---|---|---|
| QAS-1 | No supported command path creates a new c–c offer/response. | Architecture §4.4; GATE-115 Q2. |
| QAS-2 | Historical c–c `DrawOffer` and later valid facts remain readable. | CR-46 Option A; SE v0.2. |
| QAS-3 | Resume from the longest valid prefix at the first semantic or physical invalidity; do not skip/reorder facts. | DAT-7, proposed clarification; SE v0.2. |
| QAS-4 | Preserve complete source bytes, including rejected record and trailing bytes, before a semantic rebase; active file is a separately generated valid journal. | SE v0.2 V-DAT7-02/05. |
| QAS-5 | No writable session until journal and Store agree and pending offer is resolved. | RULE-5, NFR-2, App/Store SDD gap. |
| QAS-6 | `recovered_moves` counts every `Move` fact in selected prefix, including later-taken-back moves and any Store-synthesized prefix move counted once. | SE v0.2 §Proposed contract; verify App mapping. |
| QAS-7 | Report successful recovery/count and actionable typed failure; make no unsupported export promise. | SE v0.2 user outcome; frontend path unverified. |

**Assumptions / validation plans**

- **ASM-1:** Existing Store rebase primitives (per-game locking, `.rebase`, DB reconcile plan, damaged-area no-overwrite move, startup settlement) can be safely generalized to semantic-invalid input. They are only a precedent. Validate API/source feasibility, crash windows, power-loss assumptions, and filesystem guarantees before G2/G3 package.
- **ASM-2:** Store can reconcile the selected valid prefix by removing/replacing rows beyond it, setting clocks and `GAME.journal_seq` to the active file's final sequence, including a lower sequence after rebase. Validate through a proposed Store contract and transaction plan.
- **ASM-3:** The complete original source remains available byte-for-byte in the damaged-history area; active `.jnl` is generated from the valid prefix, not obtained by mutating the preserved file. Verify exact byte equality and all crash windows.
- **ASM-4:** DAT-7 `recovered_moves` is the count of `Move` records in the chosen prefix, including taken-back moves; any included Store-synthesized move is counted once. Verify the App `JournalUnreadable`/success mapping and UI label.
- **ASM-5:** Frontend can show success count/status and typed failure with retry/support guidance; raw export is not promised unless inspection proves it exists. Inspect supported protocol and frontend.

## 3. Recovery contract

### 3.1 Prevent new invalid facts; retain old facts

1. `Policy::check` denies c–c draw response with `DrawNotAvailable`.
2. Domain command/emission boundary (`Game::decide` and any direct offer path) independently prevents c–c `DrawOffer`; app and engine callers cannot bypass this invariant.
3. `Game::replay` accepts the historical c–c `DrawOffer` under legacy semantics and then applies following facts in sequence until first invalid fact. Do not add a public warning enum unless separately reviewed for compatibility.
4. Do not change the journal record vocabulary/version for this behavior. New c–c offer events remain impossible through supported writers; old event stays readable.

### 3.2 Outcome by suffix and interruption state

- **EOF or all later facts valid:** replay entire journal. If unfinished with a pending c–c offer, use recovered interruption handling: domain `Suspend{Recovered}` emits `DrawDropped{by: offerer, cause: Suspend}`, then `Suspend`, clock checkpoint; `SuspendResume` and its normal checkpoint follow. For c–c, the offeree is a computer whichever side offered. Persist returned facts only. Expose the session after Store application; no pending offer reaches a writable session.
- **Offer already declined/dropped, validly suspended, or game ended:** apply the suffix normally; do not append duplicate drop or reopen terminal state. A clean suspended journal with no pending offer follows normal clean-resume behavior.
- **Pending c–c offer in a `Suspended` state that conflicts with the valid transition rules:** treat the first invalid transition as the semantic boundary. Preserve/rebase from the prefix before that boundary; do not assume `SuspendResume` alone clears the offer. Confirm reachability by transition inspection and fixture.
- **First later semantic-invalid fact:** stop at that fact; selected prefix is exactly the sequence before it, subject to DAT-7's Store reconciliation rule. Preserve the entire original file, including invalid record and any suffix bytes, in the designated damaged-history location before active-file replacement. Rebuild the active file from the selected prefix (plus only normal recovery facts) through the Store operation below. If prefix ends in pending c–c offer, resolve it before a writable session is exposed.
- **Physical malformed/torn suffix:** use current physical damage recovery rules, preserving the damaged source and rebuilding from its structurally intact run/Store rows as currently specified. Then apply legacy-offer resolution to the resulting active state if needed. Do not label semantic invalidity as byte corruption or conflate its preservation oracle with torn-tail truncation.
- **No readable game in either journal or Store:** preserve existing DAT-7 void offer behavior. A readable prefix must not be voided solely because a later fact is invalid.

### 3.3 Store interface and journal/Store consistency

The architecture requires an explicit Store-owned inspection and rebase contract, or a verified Store extension. The current `open_for_resume` reconciles the structurally complete journal before `Game::replay`; that ordering cannot remain for a semantic-invalid suffix, because it could apply records beyond the domain-valid prefix before the app detects the error. Conceptual app/Store flow:

1. `open_for_resume_inspect(game_id)` acquires the existing per-game lock and returns the structurally scanned records plus Store snapshot without applying/reconciling them. Physical malformed/torn data may still enter the existing Store physical-recovery branch, but the branch must preserve source and distinguish damage class.
2. App/domain replays returned records, identifies first semantic-invalid record and longest valid prefix, then asks Store to execute a typed semantic-prefix recovery. Store owns files, DB plan, and transaction recovery; App does not mutate files/DB.
3. Store returns a writer/report only after active journal and Store projection agree. App then applies any normal `DrawDropped`/suspend/resume suffix and surfaces success. If no semantic error exists, the existing valid-journal reconciliation path can proceed.

Conceptual operation (not an approved signature):

`recover_semantic_prefix(game_id, source_identity, first_invalid_seq, selected_records, reconciled_moves, clocks) -> recovered writer/report | typed failure`

Crash safety requires a durable, recognizable in-progress state that is detected **before** generic structural reconciliation on every restart. One proposal is a versioned per-game recovery-intent manifest recording source identity/hash, selected cutoff/sequence, and operation phase, paired with `.rebase` and the preserved source. An alternative is acceptable only if it unambiguously recognizes every intermediate file/DB state. The current `.rebase` alone is insufficient: existing startup settlement deletes it when a live journal exists, and a normal `open_for_resume` could reconcile the invalid source before the app sees it. The manifest shape, retention/removal rule, and source hash policy require controlled Store design; no such file/API is evidenced today.

Required invariants and candidate ordering:

1. Under per-game lock, capture source identity and selected prefix; write the complete `.rebase` from exact retained record bytes plus only permitted Store-synthesized records. Fsync file and directory. Do not renumber/re-time retained records.
2. Persist the recovery-intent manifest with no-overwrite semantics and sync its directory. Its state must let startup retry from source plus prefix, not trust an incomplete active replacement.
3. Hard-link the full source to a unique `damaged/<game>.<k>.jnl` without replacement; sync `journal/` and `journal/damaged/`. Verify exact bytes/source identity before proceeding. Failure leaves active source usable and returns no session.
4. In one Store transaction reconcile `MOVE` rows/clocks and set `GAME.journal_seq` exactly to the proposed active file's last sequence; delete rows beyond selected prefix where the journal wins. This may lower the sequence. The Store transaction must be idempotent against manifest recovery.
5. Replace the active path with complete `.rebase` via no-replace link/unlink operations; sync directories. Startup must settle manifest/file/DB combinations before generic journal scan. Remove manifest only after active file, DB sequence and preserved source are verified and durable; sync directory.
6. Only then return writer/report. App appends normal pending-offer recovery facts and Store-applies them; this append/apply failure path must also be retryable under the existing writer contract.

This is a candidate recoverable protocol, not a claim that it is already safe or implemented. Required crash table must cover each point before/after manifest, source preservation, DB commit, active replacement, verification and manifest removal. Existing physical D-83 ordering and failpoints provide precedent but need explicit reconciliation with this semantic protocol; do not claim a cross-resource transaction. The SE-described damaged-history location exists for physical rebase, but no evidence establishes the semantic API, manifest, or startup interception.

## 4. Data, API, user outcome, and preservation

### 4.1 Ownership and exact bytes

Journal is the ordered fact source; Store rows/clocks are its reconciled projection plus the existing DAT-7 Store-ahead contribution. Semantic rebase creates two distinct artifacts: immutable preserved source and a new active journal for the selected prefix. For semantic invalidity, “preserve” means full file byte-for-byte including rejected frame and trailing bytes; it is not equivalent to copying only valid records. Active journal contains byte-identical retained valid records and any permitted synthesized/recovery suffix. For physical damage, source copy preservation and active intact-run behavior follow existing physical-damage criteria. These must have separate tests and report types.

### 4.2 Interface effects

| Surface | Required contract effect |
|---|---|
| `Policy::check` | Existing public result changes for synthetic c–c `DrawOffered`; GATE-115 Q2/G2 remains applicable. |
| `Game::decide` / writer | New c–c offer blocked at authoritative emission boundary. Existing/new error mapping needs contract review if a new error is required. |
| `Game::replay` | Legacy c–c fact accepted; stop at first later invalid event and return selected prefix/applied facts/count/error distinctly enough for Store/app recovery. Public signature/enum effects require review. |
| App `resume_game` / `SessionRegistry` | Map semantic invalid prefix into typed recovery success/failure; report recovered Move count; do not drop prefix as generic `ResumeAppError::Replay`; no writable session until Store recovery and offer resolution finish. |
| Store `MoveJournal` / recovery | New or extended semantic-prefix preserve/rebase entry point, typed outcome, no-overwrite source retention, reconciliation/sequence repair and crash retry. Existing public interface changes require G2 assessment. |
| Core/UI protocol | On success show recovery occurred and count; on failure show actionable retry/support guidance. Raw export only if actual export capability is confirmed. No success or preservation claim based only on an internal error. |

### 4.3 Recovered move count and clocks

`recovered_moves` is the number of `Move` facts in the selected recovery prefix, including moves later removed from current board state by `Takeback`. It is not the current ply count. Any Store-synthesized Move selected by the established DAT-7 reconciliation rule is included exactly once. Do not count generated `DrawDropped`, `Suspend`, clock, or resume records. Restore clocks from the selected prefix/Store checkpoint according to the existing physical recovery rule and RULE-5; semantic rebase must not reset them to defaults. App must surface the count as the same convention it reports.

### 4.4 User-visible behavior and export

Success returns the ordinary active session (or existing terminal outcome) only after persistence converges, and presents recovery indication plus move count. Failure returns a typed actionable recovery error, no writable session, no result/rating/statistic, and a retry route. If preservation/rebase completed before failure, retry must detect and converge from those artifacts without duplication. No raw journal export promise is made: SE identifies export as unverified. Inspection/demo of current Core/UI and export capability remains required; if no export exists, messages must not imply it.

## 5. Failure atomicity, rollback, and downgrade

### 5.1 Failure windows

Specify and fault-inject at least: inspection open before generic reconciliation; manifest create/update/remove; source scan/replay; `.rebase` create/write/fsync; source hard-link/no-replace to damaged path; directory sync; DB reconcile transaction before/after commit; active journal replacement; startup manifest settlement before generic reconciliation; recovery `DrawDropped` append; Store apply; `Suspend`/checkpoint append; resume append/apply; return-before-session. Concurrent opener must serialize under per-game lock.

At every point, startup must consult the durable intent before generic `open_for_resume` reconciliation and yield one of: (a) original live source still available and recovery can restart; (b) original preserved and complete active rebase installed/reinstallable, Store sequence consistent with the selected artifact; or (c) fail-closed typed error with all bytes retained. Never overwrite an existing damaged artifact, install an incomplete `.rebase`, lose the source, expose a writable session before consistency, duplicate a logical recovery fact, or void a readable prefix.

### 5.2 Rollback

- Keep tolerant replay in every supported reader while affected journals may exist. Reverting only writer policy can recreate bad history; removing the tolerant reader can strand old journals.
- If semantic rebase has created a preserved-source/active-prefix pair, rollback must keep that pair and its Store sequence recoverable; do not restore the original as active without reconciling Store rows and `journal_seq` under lock.
- Any future removal of semantic-prefix support needs an approved migration/compatibility plan and verified affected-data inventory or explicit retention/export policy. No source deletion is implied by rebase.
- No schema or journal version bump is proposed here. If actual implementation needs a new marker/schema or changes record meaning, stop and reclassify before implementation.

### 5.3 Downgrade

UNV-4 remains open. Older builds may reject the legacy offer or new active-prefix semantics. Release must either retain tolerant replay in all supported downgrade targets or block downgrade for affected journals before mutation. Test supported build pairs and recovery suffix; do not infer compatibility from unchanged `journal_version` alone.

## 6. Verification plan (criteria not run)

Use SE proposal cases V-DAT7-01..07 as provisional references only; SE/PM must assign permanent verification IDs and RVTM links before verification baseline.

| Coverage | Acceptance evidence |
|---|---|
| V-DAT7-01 EOF / valid suffix | Both offerer sides; valid suffix matrix; exact source prefix plus only required recovery facts; no duplicate drop; final non-pending active or terminal state. |
| V-DAT7-02 semantic-invalid suffix | `N` Move records before first invalidity: active replay is exact selected prefix; full original bytes, including invalid/tail, byte-identical in damaged history; active journal is exact prefix plus approved generated records; Store `journal_seq` equals active last sequence; no command before reconciliation. |
| V-DAT7-03 physical malformed/torn | Existing damage classes and mixed legacy-offer fixture; original damaged bytes preserved according to physical contract; active run follows Store reconcile; count includes taken-back Moves. |
| V-DAT7-04 interrupted / clean suspension | Crash/retry at all durable boundaries; acknowledged moves/clocks preserved; offer gone before commands; no reopen of terminal game; clean suspend does not duplicate drop; anomalous pending suspended case uses semantic boundary. |
| V-DAT7-05 append/rebase failure | Byte equality (not hash alone) for original and preserved artifacts; incomplete `.rebase` never installed; no writable session on failure; retries converge. |
| V-DAT7-06 takeback count | Report M Move facts including K later taken back (count M, not M-K); Store-synthesized moves counted once; generated recovery records excluded. |
| V-DAT7-07 user outcome | Supported frontend shows recovery/count and actionable failure/retry; no unsupported export promise; h–h/h–c controls unchanged; recovery creates no result/rating/statistic. |

Also verify command guards at all policy, domain, engine and app entry points; byte/hash snapshot of complete valid/invalid source; Store rows, clocks and sequence before/after; process kill at every rebase window; power-loss properties only if required by the release criterion (not claimed here). Existing generic UT-DOM/CT-ST cases do not alone prove this semantic contract.

## 7. UNV and open item disposition

| Item | v0.2 disposition | Closure evidence / owner |
|---|---|---|
| UNV-1 actual Core/UI presentation and retained handle | **Retained.** SE v0.2 requires success count/status and typed failure/retry; code/UI mapping remains unverified. | App/UI inspection and supported-boundary demonstration before release. |
| UNV-2 prevalence/suffix distribution | **Retained.** No real journal corpus/prevalence evidence supplied; synthetic suffix matrix remains required regardless. | Inspect authorized corpus if available; otherwise record no corpus and exercise matrix. |
| UNV-3 voiding while preserving source | **Retained only for no-readable-game fallback; avoided for a readable prefix.** Semantic rebase is the proposed path; current atomic void/export support is not established. | If no valid prefix exists, verify existing DAT-7 void path preserves expected data. Do not use void to bypass semantic-prefix recovery. |
| UNV-4 downgrade/build epoch | **Retained.** No release compatibility matrix or version barrier established. | Release owner defines supported downgrade pairs; demonstrate tolerant read or enforce tested downgrade block. |
| Store inspection/rebase API, durable recovery intent and crash contract | **New explicit open item.** Existing physical rebase is precedent, not proof of support for a complete but semantically invalid file; generic startup must intercept the intent before reconciliation. | Store SDD/interface design, manifest format/retention, startup settlement and crash matrix; human G2/G3 classification before implementation. |
| Move count application mapping | **Proposed rule; validation open.** Count prefix Move records including taken-back and included Store-synthesized moves once. | Confirm `JournalUnreadable.recovered_moves` and UI label against domain/store fold. |
| Export promise | **No promise.** Export path unverified. | Inspect supported app API; if absent, omit export from messages/options. |
| Human recovery wording/notice | **Open human choice.** Proposed success notice states journal recovery and count; failure states retry/support. Exact wording and whether it identifies legacy offer are not fixed. | Brian/UI owner at G2 design review. |

## 8. Gate classification and separate stances

### [Architect]

Recommend A2 at Medium-low confidence. It reconciles the selected CR-46 direction with SE's DAT-7 interpretation while distinguishing EOF/all-valid append recovery from semantic-invalid rebase. The Store operation and data transition are the main new risk; no claim is made that current Store API already supports them.

**GATE-115:** G2 remains required because `Policy::check` changes externally observable public semantics (Q2=yes), replay read semantics change, and app recovery behavior changes. The existing human gate is not passed by CR-46/B11 approval or this package.

**G3 classification:** G3 review is **required for the proposed recovery-intent manifest and persistent state transition**, unless PM identifies an existing approved G3 classification that covers this exact mechanism. A2 adds durable per-game recovery metadata, changes active journal contents/path and reconciles Store rows/clocks/sequence after semantic failure. No chess record version/schema bump is proposed, but the new manifest and transition affect persisted recovery state; absence of a relational schema change does not by itself waive G3. Human G3 authority must decide the final tier and disposition. This architecture does not decide or pass either gate.

Architecture governance score for this bounded proposal: blast radius 2, reversibility 2, novelty 2, regulatory/safety 0, cost 2, data sensitivity 0, coupling 2 = **10 / R2**. Rebase changes durable files and DB projection and needs independent Review Board pass (below). This score does not substitute for project G2/G3.

### [Review Board]

Findings only; separate falsification pass.

1. **Major — no semantic Store rebase interface/evidence.** Existing physical recovery does not prove safe behavior for a complete journal whose domain replay fails. The Store contract, source ordering, DB row deletion/clock selection, sequence lowering, and startup retry must be specified before implementation.
2. **Major — source-preservation ordering is a one-way data risk.** Require complete original byte copy in damaged area before destructive active replacement, no-overwrite semantics, directory syncs, and kill/power failure evidence at every window.
3. **Major — DAT-7 count and Store-ahead semantics need agreement.** Count Move facts in selected prefix including takebacks and selected Store-synthesized moves once. Ensure requirement, App SDD, Store reconciliation and UI agree; current executable outcome is unknown.
4. **Major — current App path drops replay prefix.** Existing `resume_game` returns `ResumeAppError::Replay`; SDD says `JournalUnreadable{recovered_moves}`. The typed success/failure and retry mapping must be specified and verified at actual Core/UI boundary.
5. **Moderate — gate classification is unresolved.** G2 is required; G3 applicability is open because behavior moves persistent records and updates Store projection without a format change. Human/PM process authority must classify before implementation.
6. **Moderate — downgrade and export claims lack evidence.** Do not claim compatible downgrade or raw export until checked against supported builds and app API.

**Board verdict: RETURNED for PM cross-check and human G2/G3 classification; not ready for implementation.** Findings remain open, no risk accepted.

## 9. Scope boundaries

Not analyzed or performed: code/API feasibility beyond source inspection; actual data prevalence or journal contents; runtime byte/hash/crash/power-loss tests; frontend message or export behavior; supported downgrade matrix; controlled requirements/architecture/SDD/RVTM updates; implementation; gate approval; disposition of `.3.96`.

## 10. Acceptance checklist and evidence

| Work-order criterion | Status | Evidence / remaining gap |
|---|---|---|
| Reconcile to PM-accepted SE v0.2 | **Met as proposal** | §1, §3, §5–7 adopt DAT-7 semantic prefix, full-source preservation, separate physical damage, move count, user outcome and unresolved choices. |
| Explain append-only versus semantic-invalid suffix and give viable alternative | **Met** | §1 distinguishes A1 from A2; A1 explicitly insufficient after later invalid fact; A2 is Store-owned preserve/rebase. B is shown insufficient unless it also meets prefix recovery. |
| Specify Store interface, source preservation/rebase, atomicity, sequences/retries | **Met as design requirement; not established capability** | §3.3 and §5 specify a pre-reconciliation inspection path, durable intent, candidate order and crash states; Store API, manifest lifecycle, idempotency and feasibility remain open and gate-blocking. |
| Distinguish physical from semantic damage | **Met** | §3.2/§4.1 give separate classification and preservation outcomes. |
| Specify interrupted versus clean suspend, recovered Move count, visible success/failure/retry | **Met as proposed contract** | §3.2, §4.3–4.4; frontend/count mapping unverified. |
| Address export and rollback/downgrade | **Met with limits** | §4.4/§5/§7 make no export promise and retain downgrade gap; no runtime/release evidence. |
| Reconcile SE recommendation and list human choices | **Met** | §1/§8 recommend A2; §7 lists notice wording, G2/G3, downgrade and other unresolved items. |
| Classify G2/G3 without deciding or passing | **Met** | §8: G2 required, G3 applicability escalated/open; no gate decision claimed. |
| Changed sections and traceable rationale | **Met** | Change summary lists all revised sections; trace through DAT-7/RULE-5/NFR-2 and Domain/App/Store SDD is in §2/§3/§6. |
| No controlled edits, code/tests, implementation, gate or risk action | **Met** | Only this `.pm/` proposal was edited; no controlled docs/code/tests touched. |

## Skill basis

Applied `architecture-governance` (profile, R2 score and stance separation), `interface-contracts` (Domain/App/Store consumer and failure contracts), `data-architecture` (journal ownership, projection reconciliation, durable source and active artifacts), and `decision-records` (alternatives, reversibility, rollback, gate classification). Templates used: governance profile and seven-factor GATE score; interface effect table (§4.2); ownership/consistency analysis (§3.3–4.1); decision record alternatives and rationale (§1, §8). No diagram was needed for this interface and recovery protocol specification.
