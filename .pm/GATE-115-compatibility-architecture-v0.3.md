# GATE-115 compatibility architecture — v0.3

| Field | Value |
|---|---|
| Artifact | GATE-115-SA-COMPAT-01 |
| Status | B14 engineering proposal; first bounded correction after independent review; not approved and not an implementation authorization |
| Inputs | Approved GATE-115 option B / `chess-a0r.3.102`; approved CR-50 / `chess-a0r.3.105`; B14 baseline; SE DAT-7 proposal B11 v0.2; SA compatibility proposal B11 v0.2 |
| Scope | Source-verified feasibility refinement for Store-owned recovery of a structurally complete journal with a later domain-semantic-invalid fact |
| Skills | `architecture-governance` (engagement profile, review gate, guardrails); `data-architecture` (Store/journal ownership and consistency); `interface-contracts` (proposed Store operation and failures); `architecture-evaluation` (crash-state and fitness-function plan). Templates: engagement profile, interface card, lightweight ATAM/findings, fitness functions. |

## 1. Architect — decision and scope

**Recommendation:** Retain SE DAT-7 v0.2's two-path behavior. For an EOF or all-valid legacy c–c offer suffix, replay and use the ordinary recovered suspend/resume append path. For a later semantic-invalid fact, stop before the first invalid fact and use a new Store-owned semantic-prefix preservation/rebase operation. Existing physical rebase code supplies useful primitives but does not implement this operation. A durable intent record must be recognized before generic journal reconciliation on every retry/start.

Confidence: **Medium**. The current code has per-game journal locks, no-replace file moves, synced `.rebase` publication, atomic Store reconciliation, and startup recovery. It lacks semantic inspection before Store reconciliation, an intent record, and retry logic tying a source archive, candidate journal, and database projection together. Feasibility is therefore an architecture proposal, not a claim of proven power-loss behavior.

### Engagement profile

| Item | Profile |
|---|---|
| System/context | Existing Rust chess application; Store owns SQLite projection and journal files; App owns domain replay and recovery facts. |
| Intent | Recover a readable valid prefix, retain the complete source bytes, and avoid exposing a writer before journal/Store agreement. |
| Criticality | Data integrity is the principal quality concern; no safety/regulatory classification was found in the scoped inputs. |
| Constraints | Preserve SE v0.2 intent; no journal vocabulary/version change; no loss of original bytes; no App-side filesystem/DB mutation; no implementation or controlled SDD edit under this work order. |
| Assumptions | **ASM-01:** one local filesystem supports the existing hard-link and sync operations. Validate supported-volume matrix and actual power-loss semantics before G3. **ASM-02:** the existing game lock can be held across inspection, App replay, and Store recovery. Validate lock lifetime and cancellation/release behavior in the concrete API design. **ASM-03:** the accepted move-count rule is number of `Move` facts in the selected prefix, including later-taken-back facts; App mapping remains to be verified. |
| Validation | Separate SA review `.103.2`; then implementation design must define fault injection at each durable boundary, byte-equality checks, and rollback/downgrade behavior. |

### Drivers and constraints

| ID | Driver / criterion | Source |
|---|---|---|
| QAS-01 | Preserve original complete journal bytes, including rejected record and trailing bytes, before replacing active journal. | SE DAT-7 v0.2 V-DAT7-02/05; B11 SA §3.2. |
| QAS-02 | Recover in order from the longest semantically valid prefix; do not skip or reorder facts. | SE DAT-7 v0.2; B11 SA §3.2. |
| QAS-03 | No writable session until journal and Store projection agree and any pending offer is resolved. | SE DAT-7 v0.2; RULE-5/NFR-2 referenced by proposals. |
| QAS-04 | Retry after interruption is idempotent and recognizes every persisted intermediate state before generic recovery. | SE DAT-7 v0.2 §3.3; current startup flow below. |
| QAS-05 | Report the selected-prefix Move-fact count and a typed/actionable failure; do not promise export absent evidence. | SE DAT-7 v0.2; App path not yet source-verified. |

Architecture review tier: **R2**. `GATE-115-ARCH-v0.3 | Scores: blast 2, reversibility 2, novelty 2, regulatory/safety 0, cost 1, data sensitivity 1, cross-team coupling 3 = 11 | Tier: R2 | Overrides: none.` The public App/Store boundary and persistent recovery protocol warrant separate Board review and fitness functions.

Project gate classification: **G3 required for implementation authorization of the new Store protocol**. Basis: the contract adds durable recovery state and a cross-resource crash protocol whose failure windows span journal files and SQLite. A concrete prototype/fault-injection result for the riskiest power-loss assumption, named human approvers, and explicit rollback plan are required at G3. This work does not claim G2/G3 approval. The R2 architecture review tier and project G3 change classification are distinct.

## 2. Source-verified current behavior

| Assertion | Evidence and consequence |
|---|---|
| Store startup recovery runs before `Store::open` returns. | `crates/chess-store/src/store.rs:175-179` calls `journal::recover::startup(&store)` before returning. |
| App resume asks Store to recover/reconcile before App domain replay. | `crates/chess-app/src/resume.rs:50-69` invokes `open_for_resume(...).await` before replaying `recovered.records`; lines 70-82 map replay failure. A semantic-invalid event can therefore be applied to Store before App detects it. |
| Recovery takes the per-game journal lock, reads the Store row after flushing queued work, then settles `.rebase` and reads the active journal. | `crates/chess-store/src/journal/recover.rs:561-590,657-672`; `store/d4.rs:26-29`. |
| Existing `.rebase` settlement is physical-rebase settlement, not intent-aware semantic recovery. | `journal/files.rs:184-216,225-248`: with active `.jnl`, it deletes `.rebase`; without active `.jnl`, it installs a structurally complete file subject to `journal_seq`. No operation identity or semantic boundary is checked. |
| Physical rebase publishes candidate, reconciles DB, then swaps files. | `journal/recover.rs:970-972,1026-1058`; `journal/rebase.rs:182-217,220-273`. Candidate uses `create_new`, mode 0600, file sync and directory sync; DB step calls `apply_reconcile(..., Some(rebased.last_seq), ...)`; swap hard-links old journal to damaged history, removes old name, hard-links candidate as active, then removes candidate and syncs the directory. |
| Damaged history is a no-replace hard-link move with recoverable link/remove window. | `journal/files.rs:21-25,76-121`; only directory sync follows the link/remove sequence. |
| Store reconciliation is a single transaction and can set `journal_seq` to the candidate sequence. | `crates/chess-store/src/store/d4.rs:32-57` (transaction body); `journal/recover.rs:1040-1045`. Exact treatment of rows beyond a semantic prefix must be part of the new operation's plan. |
| App replay failure currently returns an error; it does not itself truncate/rebase the journal. | `crates/chess-app/src/resume.rs:70-82`. This corroborates that current APIs do not provide the requested semantic recovery boundary. |

**Feasibility finding:** A2 is implementable using the existing locking, candidate-file publication, no-replace archive move, and Store transaction patterns, but it cannot safely be implemented by routing a semantic-invalid journal through current `open_for_resume` or `settle_rebase_files`. Those routines may reconcile the full structurally valid journal before semantic replay, and generic settlement may discard a candidate whenever the active name exists. A semantic operation and a restart recognition path are required before these generic steps.

## 3. Interface and data ownership proposal

### Ownership

| Data/entity | Owner | Consistency rule |
|---|---|---|
| Original journal bytes and active journal name | Store | Original source remains byte-identical in damaged history; active journal is separately built. |
| `MOVE` rows, clocks, `GAME.journal_seq` | Store/SQLite | One transaction sets projection to the selected plan and exact active final sequence; no writer returned while projection disagrees. |
| Semantic validity, first invalid transition, generated recovery facts | App/domain | App/domain computes the boundary and recovery facts; Store validates identity and structural constraints, but does not duplicate chess rules. |
| Recovery intent | Store | Durable operation metadata links source identity, selected prefix and candidate to the same game/store and allows restart to decide the next idempotent action. |

### Executable startup discovery and lock sequence (proposed)

The new Store binary adds a recovery preflight shared by `Store::open` startup scan and `open_for_resume`; it runs before `prepare`, generic `.rebase` settlement, and any journal-to-Store apply. Under the journal root, it enumerates (a) canonical versioned `semantic-intent/<game-uuid>.<op>.intent` records and (b) `semantic-stage/<game-uuid>.<op>.candidate` and `.intent-tmp` records. It validates names without following symlinks. The game UUID in either canonical name lets startup discover a game when no active `.jnl` exists.

The per-game arbitration sequence is fixed: (1) if a semantic intent exists, open and lock its inode first; if the active `.jnl` exists also acquire its ordinary journal lock, otherwise acquire the archived source inode named by the intent if present; (2) if no intent exists but a stage exists and `.jnl` exists, lock `.jnl`; if `.jnl` is absent, lock the stage and fail closed as an invariant violation; (3) if neither exists, use current `prepare` behavior. A holder that cannot acquire the required lock reports `Held`/`Locked` without mutation. Semantic recovery retains both locks from inspection through its completed writer handoff; cancellation releases OS locks, and next startup repeats intent dispatch. Every new Store path that could call generic recovery must first run this preflight while holding its chosen lock, then recheck for a marker before proceeding. This closes the check/lock race: a semantic creator must first hold the active journal lock, creates and locks the intent before publishing bytes, and continues to hold the journal lock; generic recovery that wins first excludes the creator, and one that sees the published intent routes through the intent lock.

Intent publication cannot expose an unlocked empty canonical marker. Create a unique `.intent-tmp` in `semantic-stage/` with `create_new`, acquire its file lock, then write and sync it. Hard-link that locked inode to the canonical intent name with no-replace semantics and sync the intent directory; only then unlink `.intent-tmp` and sync the stage directory. The canonical name is therefore already locked when discoverable. A crash before canonical linking leaves a P1-style temp with source/DB unchanged; a crash after linking leaves canonical and temp names on the same locked inode, and startup routes by canonical intent. Incomplete/unknown canonical intent is never sent to generic recovery. This lock-extension is new design work: current recovery only locks `.jnl` or legacy `.jnl.rebase` (`journal/recover.rs:297-336`); it is not an existing API.

### Proposed interface card (not an approved signature)

**Operations:** Store `inspect_for_resume(game_id)` returns an inspection lease holding the source lock, structurally valid records, immutable source identity, and Store snapshot. App/domain replays the records. On a semantic error, App passes the lease plus first-invalid sequence to `recover_semantic_prefix`; Store independently reconstructs the prefix by record boundary and computes the existing deterministic reconciliation plan. The lease cannot be forged or reused after source identity changes.

**Success mapping:** Store returns `SemanticPrefixReady { writer, records, source, selected_move_fact_count, recovery_id }` only after archive, active journal and SQLite target pass the intent oracle. The writer remains private to the App recovery routine. App replays returned records, emits required recovered `Suspend`/`SuspendResume` facts for a pending c–c offer, appends them and awaits `apply_records`; only then does it return `ResumePlan::Active` / expose a writable session. If selected prefix is terminal, return the existing terminal/final result and no playable session. `selected_move_fact_count` is the number of `Kind::Move` records in the active candidate before generated recovery facts, including later-taken-back Move records and any Store-ahead Move records explicitly selected by D-66 reconciliation, each record counted once. This is a proposed DAT-7 label meaning, not an existing UI implementation.

**Failure mapping:** `Locked`/`Busy` => no session; one bounded transparent retry of the entire inspect-and-resume at the App/Core boundary, then return typed retryable recovery failure with “retry resume or contact support” guidance. Source-changed => discard in-memory inspection only and restart inspection; no disk mutation. IO/sync, Store refusal/parked state, or unrecognized state => return typed recovery failure and no writer/session; retain intent, source, stage/archive and diagnostic ID. A partial/unknown intent requires support/repair using a compatible recovery build, not automatic cleanup. No export action is promised. Success reports recovered count and status; exact localized copy remains for UI review.

**Idempotency:** operation ID plus source identity and frozen plan/target fingerprints bind one operation. A restart applies only the same frozen plan; same archive inode/bytes and same candidate digest are idempotent; a different active file, source, or DB projection is a conflict and is never overwritten.

## 4. Proposed durable protocol and crash outcomes

This protocol uses an immutable, versioned per-game intent as a recovery witness. Use a dedicated semantic staging directory and distinct suffix; never use legacy `<uuid>.jnl.rebase` for P1. The current generic settlement must remain responsible only for legacy physical-rebase files. Intent records must be checked before generic `.rebase` settlement or journal/Store reconciliation.

Intent fields: format version; store/game UUIDs; random operation ID; source identity and full-byte digest/length; selected-prefix end offset/last sequence/digest; candidate digest/length/final sequence; old Store projection fingerprint; frozen reconciliation plan (replacement/deletion boundary, writes, target clocks); target projection fingerprint and target `journal_seq`; designated unique archive name. Names must be beneath Store root; files regular, no-follow, mode 0600. Intent create is no-overwrite, lock-before-write, file-sync then directory-sync. Intent removal is last, after all postconditions are verified and parent directory is synced. The manifest does not mutate a phase field; progress is derived from artifact identity and the DB oracle below.

| Boundary/state | Durable work and required restart action | Crash outcome |
|---|---|---|
| P0: inspect | New Store preflight enumerates intent/stage namespace first. For a normal semantic trigger, lock active `.jnl`, flush queued DB writes, take Store row, return inspection lease; App replays without applying source records to Store. | No mutations. Retry inspection. The lease remains held across App replay. |
| P1: stage built, no intent | Under the still-held source lock, create a unique file only in `semantic-stage/`; write exact candidate bytes, sync file and stage directory. Candidate construction uses the frozen reconciliation result below. | Source and DB remain unchanged. On restart, stage scan finds it: if active source exists, lock it, require each canonical stage entry to be a regular no-follow file, remove all this game's no-intent stages and sync the stage directory, then rebuild on next resume. It is safe to remove them because by protocol P1 has not archived source or changed SQLite and no intent exists. If no active source and no intent, never install stage; retain it, lock it, report invariant violation/no writer. The invariant says source cannot be archived before intent. This is deterministic cleanup/rebuild. Legacy `.rebase` settlement cannot see the stage. |
| P2: intent published | Create/lock `.intent-tmp` in stage namespace; write complete immutable operation description and sync; hard-link to canonical intent without replacement and sync intent directory; remove temp link and sync stage directory. | Before canonical link, temp-only is deterministically cleaned under active source lock as P1 (or preserved/fail-closed if no active source). After canonical link, restart scan locks the same inode via the canonical name and routes semantic recovery before generic scan. If only canonical intent remains and source exists (active or designated archive), rebuild missing candidate from source bytes up to stored prefix offset plus frozen plan. If source unavailable, fail closed and retain intent. |
| P3: source archived | No-replace hard-link complete active source to the intent's fixed archive name; verify byte equality; sync journal and damaged directories; remove active original name and sync journal directory. | Link-before-unlink gives same inode at both names; retry verifies and removes active link. If active name absent, archive is mandatory. Missing archive or different bytes is conflict; do not proceed. Intent lock serializes startup; archive/source lock is also held where present. |
| P4: Store reconciled | In one SQLite transaction, compare current projection to old/target fingerprints. If old, apply frozen plan and set target clocks/sequence; if target, no-op; otherwise conflict. | Transaction is all-or-none. Restart oracle is exact old => apply; exact target => continue; neither => fail closed, retain all artifacts. Projection fingerprint covers ordered Move rows and nullable fields, GAME clocks, status, and journal_seq. Existing Store API lacks compare-and-set; this conditional transaction is a new interface requirement. |
| P5: active installed | No-replace hard-link candidate to active `.jnl`; sync journal directory; remove stage name; sync again. Verify active digest/sequence and Store target. | Link-before-stage-remove leaves same inode; retry recognizes/finishes. If active missing and archive + candidate + DB target match, install candidate. Different active file or candidate mismatch is conflict; never overwrite. |
| P6: verified, intent removed | Verify archive equals original bytes, active equals candidate bytes, selected records/sequence and DB projection equal frozen target, and operation has no conflict. Remove intent and sync intent directory. | Crash before removal repeats verification. After intent removal generic recovery may proceed. Stage debris with no intent follows P1 cleanup rule only. |

### Deterministic DAT-7 prefix-to-Store target projection

Let `Jp` be `fold(records_before_first_semantic_invalid)`; let `S0` be the Store snapshot after `resume_row` flushes queued jobs; let `cutoff_seq` be the last selected prefix sequence (zero only if no records). Compute exactly one frozen plan with the existing pure reconciler: `reconcile(ReconcileInput { journal: &Jp, stored: &S0.moves, scan_damaged: true, db_seq: S0.journal_seq, last_intact_seq: cutoff_seq, stored_clocks: S0.clocks })`. Apply the plan using the documented order—delete from `delete_from`, upsert `rows_to_write`, set plan clocks when `Some`; otherwise retain stored clocks (`reconcile.rs:111-143,157-227,230-248`). Build candidate with existing `build_rebased` using that same `Plan.source`, plan result, source prefix bytes, and reconciled clocks (`rebase.rs:1013-1023`). This deliberately preserves existing D-66 behavior: if Store is longer and matches the common plies, `RunSource::Store` may retain/synthesize those Store-ahead Move records; a differing common ply makes the journal prefix win from the first difference. No records after the first semantic-invalid source fact are folded or applied. `selected_move_fact_count` is exactly the count of every `Kind::Move` in the generated candidate before the App-generated recovery suffix; this includes selected source Move facts even when later taken back, plus each D-66 Store-synthesized candidate Move once.

Freeze `S0` fingerprint, serialized plan, candidate digest, and target projection fingerprint in intent before source archive or DB writes. On restart, if DB equals old fingerprint, apply exactly the frozen plan; if DB equals target fingerprint, it was committed and recovery continues; otherwise conflict/fail closed. A semantically invalid suffix beyond cutoff is not considered part of `last_intact_seq`; this makes Store-ahead classification deterministic with existing `reconcile` semantics. The new conditional transaction must verify the old/target state inside the transaction to avoid a time-of-check/time-of-use race.

**Important qualification:** Current physical `swap` commits Store first, then archives old source and installs candidate. This leaves a cross-resource crash interval whose generic `.rebase` settlement uses `journal_seq`/shape rules. The semantic protocol cannot inherit that ordering without an intent-aware startup branch. The proposed P2 intent is published before source or DB mutation; it makes retries recognizable but does not make SQLite and filesystem one atomic transaction. Power-loss guarantees must be demonstrated on every supported filesystem/device class.

### Byte preservation and selected-prefix rules

- Archive oracle is byte-for-byte equality with the pre-recovery source vector, including semantically rejected record and any later bytes. A digest is an identity aid, not the verification oracle.
- Candidate keeps retained record bytes, sequence numbers, and timestamps unchanged. Generated recovery records follow existing domain behavior only after the selected prefix is safely installed and reconciled.
- Store-synthesized records are allowed only if DAT-7 reconciliation explicitly selects them as part of the prefix; never infer missing moves past the first semantic-invalid boundary. Each included `Move` fact counts once, including later taken-back facts.
- If source identity changes between inspection and recovery, abort with no mutation and restart inspection.
- Do not label a semantic-invalid fact as malformed/torn bytes. Physical corruption remains on the existing physical recovery path unless a combined semantic/physical case is explicitly defined.

### Retry and rollback/downgrade

Retry is automatic only for a recognized intent whose source, candidate, archive, and DB states match one of the table's states. Busy/locked waits are bounded like existing recovery (`recover.rs:537-552,1177-1182`); on exhaustion, retain all artifacts and return retryable failure. Unknown combinations are fail-closed and must not be “repaired” by generic settlement.

Before release, use the existing migrator's `user_version` compatibility check as the downgrade fence: the feature release must first advance the Store schema/capability version to a version greater than every release that lacks semantic-intent awareness. Existing `open_blocking` refuses a database with a version above the binary's migrator latest (`open.rs:460-472`), before D4 startup recovery. Thus an older binary is refused before it can ignore an intent or run legacy `.rebase` settlement. Live cross-version refusal in `repo/coord.rs:106-143` is supplementary only; it is not the fence because it does not protect a sequential downgrade after the new process exits. This compatibility-version migration is **not in the current controlled SDD and requires a later controlled Store design/amendment**; no SDD is changed here.

Release/downgrade rule: this is a roll-forward-only compatibility boundary once the new schema version is committed. Downgrade is permitted only to a recovery-capable build whose migrator accepts that version and understands every intent version. Old binaries below the fence must refuse with `SchemaTooNew`; do not manually lower `user_version`. For partial/corrupt/unknown intents, launch the matching or newer recovery-capable build; it locks the intent, preserves all files, and returns a recovery-required/support identifier. If that build cannot resolve it, retain the store and restore from a verified backup under the existing recovery procedure; do not delete the intent or run an old build against the store. Rollback of application logic is therefore roll-forward to a compatible recovery build, not binary rollback. G3 package must include operator runbook and verify the fence against every supported older build.

## 5. Verification evidence required before G3 approval

No tests were run for this architecture task. The following are required verification items, not claimed results:

| ID | Fitness function / evidence | Pass oracle |
|---|---|---|
| FF-115-01-P | Process termination at every P0–P6 boundary and concurrent startup/resume. | Every enumerated in-process crash state converges; lock owner/lease and no-writer assertions hold. This supports process-crash behavior only. |
| FF-115-02 | Byte-preservation fixtures for semantic invalidity, including trailing bytes and both c–c offerer sides. | Damaged-history source equals original byte vector exactly; candidate equals selected valid-prefix bytes plus authorized generated records. |
| FF-115-03 | Prefix/projection reconciliation with moves, takebacks, clocks, pending offer, and Store-ahead cases. | No fact after boundary is applied; count equals all `Move` facts in selected prefix exactly once; active final sequence equals Store `journal_seq`. |
| FF-115-04 | Concurrency and stale-source injection around lock/cancellation and duplicate recovery attempts. | One operation owns the game; stale or conflicting operation mutates nothing; retries remain idempotent. |
| FF-115-05-P | Process-kill/fault-injection evidence, repeated on the declared supported OS/filesystem matrix. | Proves software restart/idempotency and ordering only; explicitly cannot support device power-loss claims. |
| FF-115-05-D | Abrupt power-cut spike on each declared supported device/filesystem class, including file/directory sync, hard-link/unlink, SQLite commit and restart oracle. | Supports power-loss claim only for the tested target/configuration. Until product-supported target matrix is confirmed, no target is declared qualified by this artifact. |
| FF-115-06 | Older/newer binary matrix, including no intent, valid intent, intent-only, stage-only, truncated/unknown intent, and downgrade after intent publication. | Every pre-fence older build refuses at open with `SchemaTooNew`; compatible recovery build resumes or produces typed fail-closed recovery result without deleting artifacts. |
| FF-115-07 | App/frontend success and failure path inspection/demo. | Correct recovered count/status and actionable retry/support response; no unsupported export claim; no session before consistency. |

SE v0.2 already proposes verification scenarios V-DAT7-01..07. They remain proposals until permanent IDs are allocated and mapped through the controlled RVTM; no test evidence is asserted here.

**Target disposition:** Current source is Unix-specific (`journal/files.rs` imports Unix `MetadataExt`; `open.rs:87-127` probes `F_FULLFSYNC` for the data directory and configures SQLite `FULL`/`fullfsync`). These facts do not identify the released OS/filesystem/device matrix. Release engineering must enumerate actual supported targets. A target without both process-crash and power-loss evidence is unsupported for enabling semantic-prefix recovery: Store must leave source and intent intact, expose no writer, and return the typed retry/support failure. Passing process-kill tests does not upgrade that target to power-loss-qualified. Do not represent an untested target as supported until its evidence or an explicit documented durability limitation is reviewed.

## 6. Review Board — source-only adversarial findings

This section records the author's preliminary source-only falsification findings, not an independent architecture review or pass. The independent reviewer returned F-115-REV-01..06 in `.pm/GATE-115-independent-architecture-review-2026-12-02.md`; dispositions are recorded in §7.

| ID | Severity | Finding |
|---|---|---|
| F-115-ARCH-01 | Major | **Resolved as design proposal.** §3 executable preflight enumerates intent/stage independently of `.jnl`, parses game identity, acquires marker/source locks, and dispatches before `prepare`/generic recovery. Intent creation locks before exposing content; the source lock is retained across App replay and Store operation. Current source still lacks this path. |
| F-115-ARCH-02 | Major | **Resolved as design proposal.** §4 uses a distinct `semantic-stage/` namespace. No-intent + active source => lock, validate, remove stage, sync, and deterministically rebuild on next resume. No-intent + no active source => lock stage, preserve it, fail closed; never install it. Legacy `.rebase` behavior is left unchanged. |
| F-115-ARCH-03 | Major | **Resolved as design proposal.** §4 defines exact DAT-7 input to the current pure `reconcile` function, `apply_plan` target, `build_rebased` candidate, frozen plan/fingerprints, and transactional old/target/conflict oracle. Implementation still needs compare-and-set transaction support. |
| F-115-ARCH-04 | Major | **Resolved as release-control proposal; controlled design follow-up required.** §4 requires a capability/schema-version fence advanced before intent emission; source `open.rs:460-472` shows old builds reject a newer `user_version` before startup recovery. Live other-version check alone is explicitly insufficient. This Store migration is not part of this artifact's authorized edits. |
| F-115-ARCH-05 | Major | **Resolved as proposed contract mapping.** §3 defines Store result, App recovery sequence, count semantics, no-writer failure behavior, bounded retry, terminal result and user guidance. Exact UI copy/localization remains a Minor open item. |
| F-115-ARCH-06 | Minor | **Resolved as evidence separation and target policy.** §5 separates process-kill from abrupt-power-loss evidence and makes unqualified targets unsupported for semantic recovery until target-specific evidence or reviewed limitation exists. |

Not analyzed: final public Store method signature; concrete capability-version number/migration and its controlled SDD approval; actual released OS/filesystem/device matrix; controlled RVTM amendment; UI localized copy; physical-plus-semantic mixed-damage precedence; terminal/final-row semantics beyond existing physical path. These are explicitly out of this B14 artifact, not represented as solved implementation facts.

## 7. Readiness and acceptance checklist

| Acceptance criterion | Status | Evidence |
|---|---|---|
| Verify current Store startup/reconciliation order and persistence primitives from source | **Met** | §2 cites `store.rs`, `resume.rs`, `recover.rs`, `files.rs`, `rebase.rs`, and `store/d4.rs` source locations. |
| Specify feasible intent publication/recognition/rebase state machine and crash outcomes at each boundary | **Met as proposal** | §4 P0–P6 state table; restart dispatch must precede generic settlement. Not implemented or power-loss validated. |
| Reconcile accepted SE contract v0.2 | **Met** | §1 recommendation and §4 preserve EOF/all-valid append behavior; semantic-invalid boundary path retains full source and rebases prefix; count and pending-offer constraints retained. |
| Cover retry, byte preservation, rollback/downgrade, verification evidence and G3 classification | **Met as proposal** | §4 retry and byte rules; rollback/downgrade; §5 fitness functions; §1 G3 rationale. |
| Resolve independent review findings F-115-REV-01..06 | **Met as design correction; implementation evidence pending** | §3–5 define deterministic dispatch/locking, staging cleanup, prefix projection, release fence, result mapping and separated evidence classes; §6 maps each finding to its correction. |
| Keep code, tests, controlled SDDs/RVTM, original B11 artifacts, gate pass and implementation authorization untouched | **Met** | Only this named v0.3 proposal is changed; no tests run. |

### Independent review correction record

| Finding | Correction in this revision | Residual status |
|---|---|---|
| F-115-REV-01 | §3 startup enumerates intent/staging independently of active journal names, dispatches under intent/source lock, and states lock continuity through App inspection/rebase. | Design defined; requires implementation and concurrency/fault-injection verification. |
| F-115-REV-02 | §4 dedicated staging namespace; deterministic cleanup when source is active; stage-only/no-active fails closed and is never installed. | Design defined; requires evidence that legacy recovery cannot enumerate this namespace. |
| F-115-REV-03 | §4 uses `scan_damaged=true`, prefix cutoff, current D-66 reconcile, `apply_plan`, Store-ahead behavior, serialized frozen plan and old/target/conflict compare-and-set oracle. | Deterministic from current pure rules; Store transaction/API must add conditional application and be verified. |
| F-115-REV-04 | §4 proposes a migrator capability-version fence so binaries without intent support are rejected before D4 startup; live process version refusal is supplementary. | Release design defined; schema/migration work requires controlled Store design approval before implementation. |
| F-115-REV-05 | §3 specifies Store/App success and error results, count as candidate Move-fact count, writer containment, retry/support response, and terminal handling. | Contract defined; UI localization and integration verification remain. |
| F-115-REV-06 | §5 separates process-kill and power-loss oracles, says no target is qualified absent a declared matrix, and fails closed for unsupported targets. | Evidence plan defined; target matrix/power-loss experiments remain release evidence. |

### Disposition

The bounded CR-50 scope **fits as architecture analysis**: source-verified feasibility, candidate interface, restart protocol, crash-state analysis, and G3 classification are deliverable now. This correction resolves the six review gaps at the design level. It does **not** establish a verified power-loss-safe implementation, frontend completion, controlled Store capability-version migration, controlled SDD/RVTM readiness, G2/G3 pass, risk acceptance, or implementation authorization. Fresh independent review remains the next required activity.

Mode: Specify | Architecture gate: R2 (score 11/21) | Project change gate: G3 required for implementation | Confidence: Medium
Delivered: `.pm/GATE-115-compatibility-architecture-v0.3.md` (bounded correction for F-115-REV-01..06)
Key decisions: retain SE v0.2 split path; propose Store-owned intent-guided semantic prefix rebase
Top risks: F-115-ARCH-01, F-115-ARCH-02, F-115-ARCH-03, F-115-ARCH-04
Needs a human: no new decision requested by this task; G3 approval remains required after review/evidence
Next step: fresh independent System Architect review of the corrected artifact under `chess-a0r.3.103.2`
