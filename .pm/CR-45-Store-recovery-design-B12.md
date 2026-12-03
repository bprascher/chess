# CR-45 Store recovery design proposal — B12

**Status:** Revised proposal v1.2 after Brian's G2 return; no design selected, no SDD amendment, and no human gate passed  
**Tracker:** `chess-a0r.22.6` (rework of `chess-a0r.22.2`)  
**Date:** 2026-12-01  
**Stance:** Architect synthesis followed by a separate desk Review Board pass  
**Skills applied:** architecture-governance, data-architecture, interface-contracts, decision-records, architecture-evaluation  
**Decision authority:** Brian owns G2/G3 and any stored-state or compatibility risk acceptance.

## 1. Engagement profile — ENG-002

| Field | Profile |
|---|---|
| Intent / phase | Brownfield recovery contract / design |
| Criticality | C3 per project profile; local chess data integrity is the decision concern |
| Regulatory scope | None identified for this work order |
| System boundary | `chess-store` data directory and `Store::open` / `Store::create_fresh`; App recovery caller is an interface consumer |
| Scale / deployment | Single-user local macOS application; concurrent processes are in scope; supported filesystem matrix is not identified in the inspected evidence |
| Evidence | Existing SDD/requirement text plus read-only working-tree source inspection; no execution or filesystem durability experiment |
| Risk appetite | No silent data loss or false first-launch classification; any compatibility compromise requires Brian's decision |

**ASM-CR45-01:** The supported deployment includes local filesystems whose rename and sync semantics must be established before a power-loss guarantee is claimed. Validation: list supported filesystem/volume types and test the required syscall ordering on each before implementation acceptance.

**ASM-CR45-02:** An older application binary may be pointed at a data directory after an interrupted operation. Validation: document the actual downgrade/launch policy and test the oldest supported binary against each marker-bearing state before G3.

**Not analyzed:** implementation/test execution, power-cut behavior, a filesystem compatibility matrix, application UI wording, backup/import behavior for empty databases, and any code or controlled SDD/requirement change.

## 2. Evidence and decision context

The approved constraints to preserve are:

- **D-126 / DAT-5:** an empty or schemaless database beside the defined provenance traces is refused by `Store::open` with `Missing` and no mutation. The current governing trace rule is Store SDD dated note 29; it supersedes the earlier WAL/journal-sidecar wording in notes 22 and 27.
- **D-127:** a readable empty/schemaless `chess.db` is allowed through `create_fresh`, remains in place, and is completed as first launch; a schema-bearing or unreadable database is refused before set-aside.
- **D-119:** provenance is moved by rename into a unique `missing-<UTC date>[-N]/`; entries are not merged, overwritten, or deleted; `store.id` is moved last; the database itself is not moved when empty.
- **NF4 / Store SDD note 29:** `missing-*` is benign, not a data trace. A normal archive may already exist and must not itself make an otherwise valid first-launch layout fail.

Sources: `docs/design/SDD-chess-store.md` §3.9.1 notes 14, 22, 23, 27, 29, 33–34; `docs/engineering/store-rework-specs.md` §2; `docs/architecture.md` D-126/D-127; approved CR-43 `.pm/CR-43-D119-empty-database-reconciliation.md`; CR-45 `.pm/CR-45-interrupted-store-set-aside.md`; finding `chess-a0r.3.81.8`.

### Alignment with the SE DAT-8 proposal

The concurrent SE proposal `.pm/CR-45-DAT5-SE-proposal-B12.md` v1.0 proposes **DAT-8**: “While a Store set-aside operation is incomplete, the Game shall not report the affected data directory as a successfully initialized first-launch store.” It is a candidate child of DAT-5, not an approved requirement. The proposal identifies `CT-ST-091..093` and `IT-DAT5-01` as candidate verification IDs; all are proposed and **Not Run**.

| SE proposal element | Candidate mapping in this SA proposal | Alignment / conflict to resolve |
|---|---|---|
| DAT-8 state boundary | For Option A only: the operation enters the durable **in-progress set-aside** state when its intent is durably published before the first move. It remains in progress through every move and ends only after the manifest is verified and intent removal is durable. First-launch schema completion after this boundary remains the separate existing D-127 interrupted-first-launch behavior. | Makes “incomplete” measurable for new marker-aware operations. SE correctly marks the start/completion boundary TBR. If DAT-8 intends to include pre-publication method execution or the later first-launch schema work, this proposed boundary does not align and needs G2 revision. |
| DAT-8 observable | While a valid intent exists, `Store::open` must not produce an opened store or `first_launch=true`; a candidate is existing `StoreError::Missing`. App must not report successful first launch and may route to the recovery action that calls `create_fresh`. | Fits the requirement outcome without selecting a marker in the requirement itself. Exact Store/App outcome, error mapping, and UI behavior remain TBR in SE's allocation and IT-DAT5-01. |
| Allocation | Provisional Store allocation: `Store::open` recognizes/blocks; `Store::create_fresh` resumes; `DD-ST-005` is a candidate element. Provisional App allocation: consume the Store result and withhold successful first-launch reporting until Store recovery completes. | Consistent with SE's provisional Store/App split, but not confirmed as a complete allocation. Owner IDs and App behavior require G2; do not treat `DD-ST-005` as already allocated authority. |
| `CT-ST-091` | Exercise every SA-defined interruption boundary, then call `Store::open` **before** any retry; include journal moved / root `store.id` still present. | Direct match to QAS-01. SA must supply the boundary list. It proves process-crash behavior only, not power-loss durability. |
| `CT-ST-092` | Retry/resume each recoverable intent state twice; first retry converges, second is idempotent, one archive and all prior bytes preserved. | Direct match to QAS-02. Final state and permitted metadata writes must be defined by the approved design before execution. |
| `CT-ST-093` | Preserve pristine first launch, allowed D-127 empty DB/identity state, and a completed archive as controls; do not treat `missing-*` alone as pending intent. | Direct match to CON-01/02 and NF4 controls. The “completed” fixture must include no pending intent and exactly the approved archive state. |
| `IT-DAT5-01` | Exercise Store results through App recovery route; no incomplete state is reported or acted on as a successful new store. | Matches the required system observable. App-visible wording/choices and allocation remain TBR; Store-only tests cannot close this criterion. |

**Normative conflict:** note 14 says an interrupted rename leaves `Store::open` returning `Missing` while a trace remains; note 29 and CR-43 note 33 treat `missing-*` as benign and retain empty-database first-launch behavior, without defining the split state. The SE proposal explicitly does not infer precedence. This SA proposal does not silently amend note 29/33 or reinterpret a pre-existing `missing-*` archive as pending work. G2 must reconcile the controlled Store SDD/requirement text to DAT-8 and approve the exact boundary and observable. Option A can meet DAT-8 for new operations only if the intent protocol is approved and implemented. It cannot determine whether an existing pre-marker split archive is an incomplete operation; that is a specific unresolved gap against DAT-8 if DAT-8 is meant to apply retroactively.

**Observed ambiguity:** when an older `create_fresh` has moved some traces into a benign `missing-*` directory but has not moved the still-valid root `store.id`, the root can look like a legitimate empty first launch. The earlier analysis explains why merely reordering renames does not distinguish all partial states: `.pm/FIND-CR43-REV-03-design-options-2026-12-01.md`.

**Working-tree source observation (not baseline proof):** `crates/chess-store/src/store/fresh.rs` currently moves `store.id` last, holds locks for journal files found during its scan, and syncs the root and archive directory after the rename sequence. The inspected function has no operation-intent marker or root-wide operation lock. Because these source files are modified in the shared worktree, this observation must be rechecked against the accepted implementation input before G2.

## 3. Drivers

These are design drivers for this proposal, not new approved requirements. QAS-01 is the architectural interpretation of candidate DAT-8; see the alignment table above. It is not itself a controlled requirement.

| ID | Driver | Measure / trace |
|---|---|---|
| QAS-01 | Do not classify an in-progress set-aside as a normal first launch. | For every crash point after intent publication and before completion, `Store::open` must not return an opened first-launch store. Trace: D-126, DAT-5, finding `.3.81.8`. |
| QAS-02 | Retry must converge without data loss or duplicate archives. | Repeated recovery reaches one completed set-aside and preserves every source byte; conflicts cause no overwrite/delete. Trace: D-119, D-127. |
| CON-01 | Preserve accepted valid first-launch states. | Pristine first launch and allowed empty `chess.db`/`store.id` layout remain accepted; schema/unreadable DB refusal unchanged. Trace: D-126/D-127 and Store SDD note 29/33. |
| CON-02 | Preserve the existing set-aside archive. | No automatic deletion, merge, or overwrite of `missing-*` content. Trace: D-119. |
| CON-03 | Do not claim persistence beyond evidence. | Process-kill tests establish process-crash behavior only. Power-loss claims require filesystem-specific durability evidence. |

## 4. [Architect] Options and proposed contract

### Option A — Versioned pending-operation intent plus root-wide lock (recommended for G2 review)

Before the first rename, publish a versioned operation intent in the data root. The record identifies the operation, its unique archive directory, and the exact allow-listed entries to move. `Store::open` recognizes the intent before D-126/D-127 classification. A root-wide cross-process operation lock serializes new opens and set-asides; the lock protocol must account for already-open Store instances, not only operations that happen to hold a journal file.

**Candidate state sequence:**

1. Acquire exclusive operation ownership. Refuse with `Busy` without changing data if a live Store/open operation owns the shared lock.
2. Recheck DB state and provenance under that ownership; reserve a never-used archive name with no replacement semantics.
3. Publish an intent record atomically and durably before any rename. Record a format version, operation identifier, archive basename, and exact move-entry manifest. Validate entry names against the D-119 allow-list; reject paths, traversal, symlinks, and unknown fields/versions rather than interpreting them permissively.
4. Move entries from the recorded manifest one at a time, preserving the current D-119 order with `store.id` last. After each move, make both affected directory entries durable before proceeding, if supported guarantees require that ordering. Exact primitives and guarantees remain **UNV** pending platform evidence.
5. On retry, resume the same operation and archive. For each manifest entry: source-only means not moved; destination-only means moved; both present or both absent when the manifest requires one means conflict/incomplete state, fail closed. Never allocate a second archive for a valid pending intent.
6. Verify all manifest entries are in the archive, no source entries remain, and required syncs completed. Remove the intent atomically and durably only after the set-aside state is complete. Then finish first launch while preserving the existing D-127 empty DB behavior.
7. Preserve the intent and all data on any error. A present intent always takes precedence over first-launch acceptance.

This is a candidate contract only. It is a possible means of satisfying DAT-8, not a consequence of CR-45 approval; Brian approved the change request scope, not this mechanism. Atomic publication, no-replace reservation, file/directory sync semantics, supported lock behavior, and the marker's durable lifecycle must be proved on supported filesystems before implementation.

### Option B — Build a complete replacement root and switch it atomically

Prepare a new root beside the existing root, transfer all valid first-launch content and provenance there, then switch roots using an atomic directory operation.

**Advantages:** avoids exposing per-entry intermediate states if the supported filesystem provides the required atomic switch. **Costs/risks:** replacement of a non-empty directory, open handles, cross-volume paths, rollback, and platform portability are unresolved; old root retention still needs an explicit policy. No evidence shows that supported filesystems provide the needed whole-root transaction. This option requires a prototype before it can be preferred.

### Option C — Keep current behavior and accept the ambiguous state

Leave D-126/D-127 behavior and current rename sequence unchanged. This preserves the existing implementation contract and avoids a new on-disk state, but does not satisfy QAS-01. This is only viable if Brian explicitly accepts the resulting risk; this design task has no authority to do so.

### Recommendation

Take Option A to G2 as the leading candidate because it explicitly distinguishes an operation in progress from both a valid empty first launch and a completed benign archive. Confidence: **Medium**. It fits the current single-root model and can preserve public signatures, but platform durability, root-lock behavior, downgrade handling, and legacy ambiguous states remain unresolved. Option A is not selected or approved by this proposal.

### Proposed data ownership / schema

| Datum | System of record / owner | Proposed lifecycle |
|---|---|---|
| Pending intent | Store data directory / `chess-store` | Created before first move; retained across errors/restarts; removed only after verified completion and durability boundary |
| Archive directory and its contents | Store data directory / `chess-store` | Unique `missing-...` destination; append-only for this operation; no overwrite/merge/delete |
| Operation lock file | Store data directory / `chess-store` | Stable root entry, not a provenance trace, not moved with archive; OS lock lifetime governs ownership |
| Empty `chess.db` | Existing Store first-launch path / `chess-store` | Left at root per D-127; first-launch classification remains unchanged only when no valid pending intent exists |

### Proposed interface card — IF-CR45-01 (internal Store contract)

| Layer | Contract proposal |
|---|---|
| Provider / consumers | Provider: `chess-store`; consumers: `Store::open`, `Store::create_fresh`, and App recovery flow |
| Syntax | Prefer no new public type or protocol code. Candidate: valid intent maps `Store::open` to existing `StoreError::Missing`; `create_fresh` resumes and returns the existing `SetAside` result. Unknown/corrupt intent maps to a non-destructive error such as existing `Corrupt`; exact mapping is a G2 choice. |
| Semantics | `open` never completes an intent. It reports the store as not openable while a valid intent exists. Only `create_fresh` resumes the named operation. Corrupt/future-version intent is never guessed or deleted. |
| Idempotency | Repeated `create_fresh` with a valid intent resumes the same operation/archive. No second archive is created. Conflict is fail-closed. Clarify whether `SetAside.moved` lists the original complete manifest or only names moved during the current call; the public signature exists, but retry semantics are not specified in the inspected contract. |
| Concurrency | Shared operation ownership is held by open Store instances for the duration that set-aside must not move their data; `create_fresh` requires exclusive ownership. Acquisition order, owner death, stale lock recovery, and whether a lifetime lock is supportable are **UNV**. Journal locks alone are not enough to prevent a new journal from appearing after a scan. |
| Evolution | Include a marker version. Newer/unknown versions fail closed. Downgrade policy must be decided before release: an old binary may ignore a new benign root file and misclassify a partial state. No compatibility claim is made until tested. |
| Errors / observability | `Busy` for live operation ownership; `Missing` for a valid pending operation so App can route to recovery; typed non-destructive error for malformed/unknown marker and archive conflicts. Log a stable reason code and operation ID, not user data paths or marker contents. Exact error shape awaits G2. |

## 5. Failure and durability contract

| Interruption / condition | Required `Store::open` behavior | `create_fresh` retry behavior |
|---|---|---|
| Before intent is durably published | Existing root remains authoritative; no rename may have started. Preserve current D-126/D-127 result. | Start a new operation after revalidation. |
| Intent exists, before first move | Return non-open disposition before first-launch classification. | Resume the recorded archive operation. |
| Between any two moves, including journal moved / root `store.id` still present | Return non-open disposition regardless of otherwise valid empty-first-launch signals. | Resume the same operation without a new archive. |
| Move may have reached destination but a sync failed or outcome is uncertain | Fail closed; preserve intent and both source/destination evidence. | Inspect manifest/source/destination; do not overwrite; require safe reconciliation or human intervention. |
| All moves complete, completion sync or intent removal not durable | Return non-open disposition while intent remains. | Verify exact manifest and finish completion. |
| Intent absent after verified completion | Apply normal D-126/D-127 rules. `missing-*` remains benign. | A later `create_fresh` is a new operation and reserves a new unique archive. |
| Malformed, unknown-version, tampered intent; archive collision; source and destination conflict | Non-destructive failure; never create/complete first launch automatically. | No automatic move, merge, delete, or rewrite; surface actionable recovery. |
| Pre-marker legacy partial state | **Cannot be classified from `missing-*` alone** without violating D-126's benign-archive rule. Preserve current approved behavior or require an explicit manual/recovery disposition; do not infer “interrupted” from an archive directory. | No automatic adoption of ambiguous legacy files without a separately approved rule. |
| Older binary sees a marker-bearing directory | **UNV and potentially unsafe:** if it ignores the marker it may accept first launch. | G3 needs a tested downgrade/launch restriction or an explicit risk disposition; marker versioning alone does not protect old code. |

**Durability boundary:** process-crash fault injection can establish that a killed process leaves an intent that the next process recognizes. It cannot prove survival of power loss, kernel panic, device-cache loss, or filesystem reordering. Before claiming power-loss safety, identify each supported filesystem/volume and establish atomic-create/rename/no-replace, file sync, directory sync, and lock semantics with a documented test or authoritative platform evidence. At present these are **UNV**.

## 6. Verification and fitness functions

| FF | Scenario and pass condition | Evidence needed |
|---|---|---|
| CT-ST-091 / FF-CR45-01 | Inject process termination at every architecture-defined boundary. On restart, call `Store::open` before retry; every incomplete state is not reported as a successful first launch; retry resumes the same archive; every original byte is preserved. Include journal-moved / root-`store.id`-present. | Deterministic failpoints, byte/hash manifest, fresh-process restart tests. Boundary list is TBR to SA. Process-kill evidence only. |
| FF-CR45-02 | Kill or crash around each required sync boundary; after restart, either the old state or a recoverable intent+manifest is visible—never an unmarked partial move. | Process-kill tests first; separate platform-specific power-loss evidence before claiming power-loss behavior. |
| FF-CR45-03 | Corrupt, truncate, tamper with, or introduce a future marker version. `open` and retry do not mutate source/archive and return the documented non-destructive error. | Component tests with malformed marker vectors and destination conflicts. |
| FF-CR45-04 | Race `open`, a live Store holding journals, and `create_fresh`; no active writer loses access and no entry appears after the operation's scan without serialization. | Multi-process tests; explicit lock acquisition/release/death scenarios. |
| CT-ST-093 / FF-CR45-05 | Pristine and valid D-127 first-launch layouts still open; completed `missing-*` archives remain benign; schema-bearing/unreadable `chess.db` still refuses before moves. | Regression matrix mapped to D-126/D-127, NF4-1..3, NF4-15..16 and CT-ST-016. |
| IT-DAT5-01 / FF-CR45-06 | App does not report or execute a successful first launch while set-aside is incomplete; after approved recovery, App behavior matches the approved contract. | Store-App integration evidence and preserved-file manifest. UI outcome is TBR to App SDD review. |
| FF-CR45-07 | An old supported binary encountering a marker cannot silently create an unrelated fresh store. | Downgrade/rollback test against each supported prior binary or an enforced downgrade prohibition. Not yet defined. |

No test or prototype was run for this proposal. **No power-loss guarantee is established.**

## 7. Rollback, compatibility, and change control

- Before release, implementation rollback is safe only if no marker-bearing state can be produced, or the rollback binary can interpret every marker version. Do not delete markers as a rollback shortcut.
- After release, an older binary may ignore the marker. The release/upgrade policy must prevent unsafe downgrade or preserve old-binary recognition; this is a G2 design decision and a G3 evidence item.
- Preserve completed `missing-*` archives and the pending marker on errors. Never restore/move their contents automatically except through the exact recorded operation.
- Old pre-marker partial states are not distinguishable from valid first-launch states when `missing-*` is benign. Any remediation rule would alter D-126/D-127 and needs separate human approval.
- Required sequence: accept the SE DAT-5/RVTM proposal; reconcile it with this SA proposal; resolve the G2 gate `chess-45r` before `.22.3`; implementation plus independent review and trace; then Brian reviews the G3 evidence at `chess-kn0`. Passing G2 is not G3 or risk acceptance.

## 8. Risk-proportional gate assessment

**GATE assessment (architect estimate):** blast radius 2 + reversibility 2 + novelty 2 + regulatory/safety 0 + cost 1 + data sensitivity 2 + cross-component coupling 2 = **11, R2**. No override. This is a design-gate estimate, not human approval. The persistent marker and downgrade behavior can cause data recovery failure; therefore the project G2 review and later G3 acceptance remain mandatory. A platform durability assumption not supported by evidence may require a prototype/spike and a higher-tier reassessment.

### Lightweight ATAM — [Architect]

| Scenario | Sensitivity / trade-off | Current assessment |
|---|---|---|
| QAS-01: interruption at every rename boundary | Marker must be durable before the first rename; `open` must check it before empty-first-launch rules. | Option A plausibly meets process-crash behavior; persistence across power loss is **at risk / UNV**. |
| QAS-02: retry converges without data loss | Manifest, unique archive, conflict checks, lock ownership, and idempotent resumption. | Plausible, but concurrent open/write exclusion and legacy state treatment are **at risk / UNV**. |
| CON-01: valid first-launch remains accepted | Intent absent means the existing D-126/D-127 classifier runs unchanged. | Probably, subject to regression evidence. |
| CON-02: archive is never overwritten/deleted | No-clobber archive reservation; conflict fails closed. | Design intent covers it; filesystem primitive evidence remains **UNV**. |

**Sensitivity points:** ordering and durability of intent publication; operation-lock scope and lifetime; old-binary recognition.  
**Trade-off point:** a persistent fail-closed marker protects data integrity but can make a store unavailable until recovery; permissive recovery improves availability at the cost of possible silent misclassification.

### [Review Board] desk pass — findings only

This is a preliminary R2 desk pass by the same architect in a separate stance; it is not the independent software review or human G2 decision.

- **FND-CR45-01 | Major | Data / quality | UNV:** The proposed durability ordering is not supported by platform evidence. **Evidence needed:** supported-filesystem matrix and power-loss or authoritative durability evidence for marker publication, rename ordering, and directory sync. No power-loss safety claim until then.
- **FND-CR45-02 | Major | Evolution / compatibility | Human decision:** A pre-marker partial set-aside cannot be safely distinguished from a valid empty first-launch layout under the approved benign `missing-*` rule. **Brian must decide** whether DAT-8 applies retroactively and what disposition is permitted for ambiguous legacy stores; do not guess by archive presence.
- **FND-CR45-03 | Major | Security / data | UNV:** Marker validation and path allow-list rules are not yet established against malformed or tampered local contents. **Evidence needed:** bounded schema, no-follow behavior, path validation, duplicate/alias handling, and non-destructive failure tests.
- **FND-CR45-04 | Major | Operability / concurrency | UNV:** The root-wide lock's supported primitive, lifetime, stale-owner behavior, and lock order are not verified. **Evidence needed:** multi-process design/test covering already-open Stores, new journal creation, process death, and `open`/`create_fresh` races.
- **FND-CR45-05 | Major | Evolution | Human decision + UNV:** Older binaries may ignore a root marker and classify an interrupted state as first launch. **Brian must approve** the downgrade/launch policy or explicitly disposition the risk; binary behavior and any enforced restriction remain unverified pending tests.

**Preliminary verdict:** Rework / not ready for G2 approval as a final architecture package until the SE DAT-8 boundary and provisional Store/App allocation are reconciled with this design, the verification IDs are confirmed, and FND-CR45-01 through FND-CR45-05 are answered or explicitly carried as human decisions. Option A remains only the leading candidate; CR-45 Option A approval did not select or approve the marker.

## 9. v1.1 work-order criteria disposition

| Work-order criterion | Status | Evidence |
|---|---|---|
| Assess at least two options | Met | Options A, B, C in §4. |
| State durability/concurrency evidence or mark UNV | Met | §4–§5 and FND-CR45-01/04 mark exact guarantees UNV. |
| Specify verification and rollback | Met as proposal | §6–§7 provide required evidence; no execution performed. |
| Ensure implementation remains behind G2 | Met | G2 `chess-45r` blocks `.22.3`; §7 records no implementation authority before pass. |
| Align with approved requirement delta | Met as explicit proposal-to-proposal reconciliation; controlled alignment pending G2 | §2 maps candidate DAT-8's boundary, Store/App allocation, and `CT-ST-091..093` / `IT-DAT5-01`; identifies the old SDD precedence conflict, legacy-state gap, and unresolved boundary/observable. No requirement or SDD is amended. |
| State unknown/corrupt marker, legacy/downgrade, locking and power-loss behavior | Met as unresolved design obligations | §5 and Board findings explicitly fail closed and mark evidence gaps. |

**Mermaid:** not used; no diagram was needed to answer this contract question.  
**No controlled artifacts, code, tests, gates, or risk dispositions were changed by this design task.**

## 10. [Architect] Revision v1.2 — response to G2 return

This revision responds to Brian's decision `chess-a0r.28` returning G2 for rework. Option A (marker plus root-wide lock) remains a candidate only. This section supersedes any earlier implication that unresolved findings were adequately specified merely by listing them. It does not amend controlled requirements, SDDs or RVTM, and it does not select human-only compatibility policy.

### 10.1 DAT-8 boundary and observable

**Proposed start boundary:** the set-aside becomes `Pending` immediately before the first provenance rename is permitted. The operation must first establish exclusive operation ownership, preflight the source and destination, and durably publish a valid intent. Until publication succeeds, no provenance rename may occur. If publication has uncertain outcome, the operation must stop and leave all entries untouched; a subsequent process must inspect the marker before classification.

**Proposed completion boundary:** `Pending` ends only after every entry in the intent manifest is at its required destination, the source/destination state has been verified, required durability operations have succeeded, and durable intent removal has completed. The later D-127 schema/first-launch completion is outside this set-aside boundary; an error there is handled by existing D-127 behavior and must not erase the completed archive.

**Store observable:** while a valid pending intent exists, `Store::open` returns a non-open result before running the ordinary first-launch classifier. The candidate mapping is existing `StoreError::Missing`; it never returns a Store with `first_launch=true`. Invalid, unknown-version, or conflicting intent returns a non-mutating recovery/corruption error; exact public/internal error variant is for SDD/interface review. `Store::open` does not resume. `Store::create_fresh` is the only proposed resume entry point and resumes the same operation/archive.

**App observable:** the App must receive a failure/recovery-required result and must not display or execute a successful new-store/first-launch flow while the Store reports pending or invalid recovery state. After a successful resume, the App may continue the approved D-127 flow. The App wording and choice set remain unverified and require App SDD allocation; no UI change is authorized here.

The boundary is intentionally observable and testable for new marker-aware operations. It cannot classify an old partial operation for which no marker was written; see FND-CR45-02. This resolves the proposal-to-proposal state definition, not DAT-8 approval or retroactive scope.

### 10.2 Proposed marker validation contract (FND-CR45-03)

The following is a concrete candidate contract for G2 review, not an approved on-disk schema:

| Rule | Proposed behavior |
|---|---|
| Location / identity | One fixed marker basename directly under the canonical Store root; open root once as a directory handle and perform marker and entry operations relative to that handle. No paths supplied by the marker may escape that root. |
| Record shape | Versioned, bounded record with exactly: `format_version`, `operation_id`, `archive_basename`, and ordered `entries`. Each entry is a fixed enum from the D-119 provenance allow-list; `store.id` must be last when present. Choose and freeze a byte-size ceiling in the SDD before implementation; reject oversized records before parsing. |
| Parsing | Strict encoding and schema: reject truncation, trailing data, duplicate keys/entries, unknown fields, unknown versions, invalid enum values, and non-canonical encodings. No permissive defaults or forward-version guessing. |
| Marker object | Use no-follow open semantics; require a regular file, expected owner/permissions under the supported platform contract, and one link. Reject symlink, hard-link/alias, directory, device, or other object types. Do not follow a marker replacement between validation and use; retain the opened handle or revalidate identity before each state-changing step. |
| Names / archive | `archive_basename` must match the exact `missing-<UTC date>[-N]` grammar generated by this Store version, contain no slash, dot component, separator, NUL, or platform alias, and be absent at reservation time. Create the destination without replacement. Reject case-folding/normalization aliases on any supported case-insensitive or normalization-folding filesystem. |
| Entry objects | Manifest entries are fixed known basenames, not arbitrary relative paths. Preflight rejects symlinks and unsupported object types; no-follow, root-relative operations are required. The operation never overwrites or merges an existing destination. |
| State reconciliation | For each manifest entry, source-only means not yet moved; destination-only means moved; both or neither where the manifest requires one means conflict. Conflict preserves marker and all objects, with no automated delete, overwrite, merge, or alternate archive creation. |
| Error behavior | Any validation failure is fail-closed and non-mutating. Report a stable error class and operation ID where safely available; do not log marker bytes or sensitive local paths. `open` never treats an invalid marker as absence. |

**Required evidence:** malformed/truncated/future-version/duplicate/alias/symlink/hard-link/destination-collision vectors; race or replacement attempt between validation and operation; source/destination conflict cases; before/after path and content manifests proving failure paths do not mutate data. These are proposed cases, not executed evidence. The required no-follow and directory-relative primitives must be confirmed on every supported platform; that is **UNV** pending the platform inventory.

### 10.3 Proposed concurrency contract (FND-CR45-04)

The logical contract is a stable root-wide kernel lock, with no deletion or replacement of the lock-file inode as a stale-lock recovery method:

1. Every Store open, every operation that can create or mutate provenance (including journal creation), and every set-aside participates in the same root lock protocol. Lock acquisition occurs before classification or provenance enumeration; lock order is root lock, then existing per-file locks. No code path may acquire these in reverse order.
2. A live Store retains shared ownership for as long as it may access or create Store data. A set-aside requires exclusive ownership. Thus a set-aside waits or returns `Busy` while any participating Store is live; it cannot move data out from under a live writer. If indefinite waiting is unsuitable, return `Busy` without mutation rather than bypassing ownership.
3. Startup obtains the shared root lock before checking intent and classifying first launch. If a marker exists, release/retain according to the caller contract and return the pending-recovery result; `create_fresh` then obtains exclusive ownership and rechecks all state before acting.
4. Kernel lock ownership is released automatically on process exit; a leftover lock file is not itself evidence of a live owner and is never unlinked to “clear” a stale lock. Lock-file identity must be verified against symlink/replacement attacks. A lock implementation that can be stolen, is process-scoped unexpectedly, or does not coordinate all supported processes is unacceptable.
5. Every attempt rechecks the marker, database state, archive reservation, and manifest under exclusive ownership. A failed or busy acquisition makes no data mutation. Newly created journal/provenance entries cannot race past the preflight because their creating code holds shared ownership.

Existing evidence: `docs/engineering/spike-oq14-fsync-flock.md` §3.1 reports two-process `flock` contention, two compatible shared locks, release after holder `SIGKILL`, and a lock surviving rename, on macOS / APFS with rustc 1.99.1; `docs/architecture.md` §3.4 records the accepted standard-library primitive decision. The spike is explicitly draft/unreviewed and did not test this proposed root-lock protocol. The precise contract therefore has **partial evidence**, not a verified implementation. Still **UNV**: lock ownership across all Store handles and journal-creation paths, ordering against per-journal locks, lifetime semantics, Store/open races, lock-file replacement/symlink protection, stopped holder behavior, unsupported/network volumes, and App-visible Busy behavior. Required before implementation acceptance: map every data-access path to the shared lock, two-process integration tests for shared/shared and shared/exclusive behavior, already-open Store versus `create_fresh`, concurrent new-journal creation, process death while holding each lock, lock-file replacement/symlink attempt, and Busy behavior. If the current lock library cannot provide this contract, return to architecture options rather than weakening the invariant silently.

### 10.4 FND-CR45-01 — crash class and filesystem evidence

The project targets macOS and its architecture identifies the default internal APFS data volume as the expected deployment (`docs/architecture.md` §§3.4, 7.1). OQ-14's draft spike ran file-lock, `F_FULLFSYNC`, no-replace and directory-sync primitives on one APFS development machine; it also found that a FAT32 image accepted the sync probe. The spike explicitly did not test power-loss survival, network/exotic volumes, or unsupported-volume behavior. Thus the available evidence identifies a target and demonstrates syscall behavior on one APFS machine, but is not a supported-volume matrix and proves no persistence ordering after power loss. External, network, virtualized, and other volumes remain **UNV** as supported/unsupported targets; existing D-71's runtime sync probe is not evidence for this marker protocol's crash ordering.

| Evidence class | What it can establish | Current status |
|---|---|---|
| Process termination / failpoint | Which writes/renames the process issued before it stopped; whether a later process recognizes every deliberately injected process-crash state. | Proposed CT-ST-091/092 only; **Not Run**. Does not test kernel, device-cache, or power-loss reordering. |
| OS crash / forced VM reset | Some kernel/reboot interruption behaviors in a named test environment. | No evidence; **UNV** and not equivalent to physical power removal. |
| Power-loss / persistence | Survival and ordering of marker publication, rename, file sync and directory sync after abrupt loss on each supported filesystem/device configuration. | OQ-14 is primitive evidence on one APFS machine, but the spike states directory-entry survival after power loss is **UNV**. No CR-45-specific prototype or power-cut evidence; **UNV**. |

Before any power-loss guarantee: confirm the supported deployment/volume matrix (including whether only internal APFS with D-71's full-sync probe is supported); document atomic create/no-replace, rename, file-sync, directory-sync, and lock semantics from authoritative platform documentation; prototype the exact syscall sequence; then run repeatable interruption testing on representative supported configurations and retain logs/manifests. OQ-14's APFS `[RAN]` syscall checks and `std` source observations are useful inputs, but a VM or process-kill result alone cannot close this item. Until CR-45-specific evidence exists, the architecture claim is limited to the specified process-crash behavior after it is tested; power-loss safety for set-aside recovery remains unclaimed and is a G3/release evidence gap. This proposal makes no change to the separately accepted open release risk `.3.71`.

### 10.5 FND-CR45-02 — pre-marker partial stores: Brian's choice required

Evidence: D-126/D-127 and SDD note 29/CR-43 keep completed `missing-*` archives benign. An old partially moved set-aside may leave precisely the same visible layout as a valid empty first launch. No archive-presence-only test can distinguish them without false positives. No classifier or compatibility evidence resolves this.

| Option | Behavior | Trade-off |
|---|---|---|
| **L1 — Forward-only DAT-8 (Architect recommendation)** | DAT-8 applies to operations started by marker-aware binaries after G2/G3. Pre-marker ambiguous layouts retain the approved legacy D-126/D-127 classification; no inference from `missing-*`. Document the known legacy gap and provide a manual recovery path only if separately designed. | Preserves valid first-launch behavior and avoids false positives; old partial stores can still be misclassified. Requires Brian to accept this scope limitation or separately disposition the risk. |
| **L2 — Fail closed on a defined legacy ambiguity signature** | Define a conservative signature using evidence independent of `missing-*` alone; block automatic first-launch and require manual recovery whenever the signature matches. | May protect some legacy partial states but risks rejecting legitimate layouts; no sufficiently discriminating signature is evidenced yet. Must be specified and tested before adoption. |
| **L3 — Broader legacy migration / manual confirmation** | Detect candidate ambiguous states and stop first-launch pending user/operator confirmation or a controlled migration tool; do not mutate automatically. | Stronger protection with availability/usability cost and implementation scope. Detection still needs a non-false-positive rule; manual confirmation cannot recover absent data. |

**Recommendation:** L1 for bounded DAT-8 scope, confidence **Medium**. It is the only option that preserves the existing benign-archive rule without inventing a legacy discriminator. It explicitly leaves pre-marker states outside DAT-8; whether Brian accepts that limitation is a human decision, and no legacy data-loss risk is accepted here.

### 10.6 FND-CR45-05 — older binaries/downgrade: Brian's choice required

Evidence: no older-binary marker behavior or launch-policy test was found. Versioning the marker does not help an older binary that ignores it.

| Option | Behavior | Trade-off |
|---|---|---|
| **D1 — Enforce downgrade/launch floor (recommended)** | Once a marker-bearing Store can be created, prevent older binaries from opening that Store (for example, a compatible minimum-format/version guard that old binaries already honor, if one exists). If no enforceable guard exists, block release of marker creation until launch control exists. | Safest data-integrity posture; may restrict rollback and requires evidence that the guard is actually enforced by old binaries. |
| **D2 — Backward-compatible signal** | Choose a marker/side signal that the oldest supported binary already recognizes as non-openable before first-launch classification. | Allows downgrade only if verified end-to-end; no such signal has been identified. Adds compatibility constraints to the format. |
| **D3 — Permit downgrade with explicit limitation** | Allow old binaries to run and document that they may misclassify or mutate a marker-bearing store; provide backup/restore guidance. | Simplest operationally but leaves known unsafe behavior. Requires explicit Brian risk disposition and cannot be implied by G2 design approval. |

**Recommendation:** D1, confidence **Low to Medium** because the existence of a usable guard is unknown. No marker-producing release until a downgrade test establishes either D1 or D2. If neither is technically enforceable, Brian must choose whether to defer marker release or explicitly accept D3 risk; this proposal does not choose for him.

### 10.7 Note 14 vs note 29 / CR-43 reconciliation

Proposed interpretation for controlled SDD reconciliation (no controlled edit made): note 14 describes a known in-progress rename state in which provenance remains at the root and therefore expects `Store::open` to refuse. Note 29/CR-43 addresses the general classifier and says an already completed `missing-*` archive is benign; it does not explicitly authorize treating a *known in-progress operation* as benign. The proposed marker supplies the distinguishing evidence: a valid pending intent takes precedence and causes refusal/recovery-required; absence of intent leaves note 29/CR-43 behavior intact. This resolves the semantic split for new marker-aware operations. It does not resolve the unobservable pre-marker legacy state and does not claim that the notes are already normatively aligned. SE/SA must propose a controlled note disposition and DAT-8 trace for later review.

### 10.8 Verification / rollback delta

Candidate verification trace remains `CT-ST-091..093` and `IT-DAT5-01`; all are proposed and **Not Run**. Update their setup before execution to include the exact state boundaries in §10.1; validation vectors in §10.2; shared/exclusive races and process death in §10.3; and Store-to-App outcome in §10.1. Keep process-crash and power-loss evidence in separate reports. Add a supported-filesystem/platform matrix and downgrade matrix to G3 evidence. Preserve byte/path manifests at each case. No test is run by this rework.

Rollback contract: before any marker can be written, ordinary binary rollback is unchanged. After marker creation is enabled, rollback is permitted only to a binary proven to honor the marker and lock contract, or when no pending marker exists and all stores are in a verified completed state. Never delete a pending marker, silently downgrade the format, or permit a binary known to ignore it. If the launch floor/backward-compatible signal cannot be enforced, disable marker-producing release or obtain Brian's explicit D3 risk decision. Keep a copy/backup procedure for recovery, but do not treat backup as proof of atomic recovery.

### 10.9 Finding disposition and G2 readiness

| Finding | v1.2 response | Status for G2 |
|---|---|---|
| FND-CR45-01 | Identifies macOS/internal APFS target and OQ-14 primitive evidence on one APFS machine; process-crash, OS-crash and power-loss claims separated; concrete evidence/prototype plan recorded. | **Open / partial evidence, persistence UNV**: supported volume matrix and CR-45-specific durability evidence still required before any power-loss claim. |
| FND-CR45-02 | Three policy options and recommendation stated; does not infer based on `missing-*`. | **Human decision required**: Brian must choose legacy scope/disposition. |
| FND-CR45-03 | Bounded schema, strict parsing, no-follow/root-relative access, allow-list, alias/collision handling, fail-closed outcomes and verification vectors defined. | **Specified; evidence UNV**: implementation-level primitive support and non-mutation tests remain G3 evidence. |
| FND-CR45-04 | Root-wide shared/exclusive protocol, lifetime, lock order, stale-owner behavior and race cases specified; cited OQ-14 primitive evidence partially supports the macOS/APFS lock mechanism. | **Specified; protocol evidence UNV**: existing primitive spike does not test root-wide integration or data-path coverage. |
| FND-CR45-05 | Three downgrade options and recommendation stated; no compatibility fact invented. | **Human decision required / evidence UNV**: establish enforceable floor or compatible signal, otherwise Brian chooses deferral or explicit risk disposition. |

**Clear readiness verdict: NOT READY TO PASS G2.** v1.2 is ready for PM acceptance as a rework artifact, but the architecture is not ready for Brian's G2 approval: FND-CR45-02 and FND-CR45-05 require Brian's decisions; FND-CR45-01 lacks supported-platform evidence; FND-CR45-04 lacks a verified primitive. FND-CR45-03 has a proposed contract but no implementation evidence. Do not open `.22.3`; keep `chess-45r` open. The next gate package should present the two human decisions and distinguish design acceptance from unresolved G3 evidence and release-risk disposition.

### 10.10 Questions for Brian at the next G2 review

1. For FND-CR45-02, choose L1, L2, or L3 (or return with another policy). Recommendation L1, with its explicit forward-only DAT-8 limitation.
2. For FND-CR45-05, choose D1, D2, or D3 (or defer marker-producing release pending evidence). Recommendation D1; if no guard exists, defer release until one is proven.
3. Is the proposed DAT-8 start/completion boundary and Store/App observable acceptable for controlled SDD/requirement reconciliation? If not, return the exact boundary/observable for revision.

### 10.11 Rework acceptance criteria

| Criterion | Result | Evidence / remaining disposition |
|---|---|---|
| Address FND-CR45-01..05 with evidence, explicit UNV, or human decision options | Met as rework | §10.2–10.6 and §10.9. Existing OQ-14 APFS primitive evidence is cited with its limits; persistence and protocol integration remain explicitly UNV; Brian's choices remain unresolved. |
| Reconcile candidate DAT-8 boundary, Store/App observable, verification and rollback | Met as proposal | §§10.1, 10.8 define these for proposal-to-proposal alignment. Controlled requirement/SDD/RVTM reconciliation and execution remain for later gates. |
| Include clear G2 readiness verdict | Met | §10.9: **NOT READY TO PASS G2**; Brian's decisions and evidence gaps are listed. |
| Avoid controlled edits, implementation, risk acceptance, or gate passage | Met | No controlled artifact, source, test or tracker gate was changed by this design rework. `chess-45r` remains open and `.22.3` remains blocked. |

**Unverified scope:** no source inspection beyond the cited shared-worktree observations and existing OQ-14 evidence was used to prove this proposed protocol; no code, test, filesystem experiment, multi-process protocol test, older-binary test, App integration test, power-loss test, or controlled change was performed. Assumptions ASM-CR45-01/02 remain subject to validation described in §1; the supported volume matrix is an open item.

**Revision guardrails:** no controlled edits, implementation, tests, gate passage, risk acceptance, marker selection, or compatibility-policy selection were made. `chess-45r` remains open and `.22.3` remains blocked.
