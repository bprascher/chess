# GATE-115 compatibility alternatives

**Baseline:** B10  
**Bead:** `chess-a0r.21.1`  
**Purpose:** Independent architecture analysis for Brian's selected Option B. This is decision support only: it neither approves GATE-115 nor accepts a risk.

## Scope and evidence

The proposed correction denies c–c `RespondDraw` at `Policy::check` and rejects c–c `Fact::DrawOffer` during `Game::apply_fact`. The proposal says the public types, error shape, journal format and version stay unchanged. The c–c branch in the policy table already says draw offers are unavailable (`docs/architecture.md` §4.4); the table distinguishes this from valid h–h and h–c offers.

Evidence inspected:

- `docs/engineering/gates/GATE-115-chess-domain-c-c-draw.md`: proposed guards, G2 classification, implementation evidence and identified legacy journal risk.
- `docs/architecture.md` §4.4: c–c draw offers are disallowed; valid h–h and h–c flows remain.
- `docs/design/SDD-chess-domain.md` §3.11.1, §3.11.5 and interface card for `Game::replay`: one reducer interprets the `Fact` stream; `ReplayOutcome` reports applied prefix and error; public `Policy::check` returns a `Denied` reason.
- `docs/design/SDD-chess-app.md` §5.7, SEQ-APP-09, SessionRegistry and recovery error catalog: app converts recovered journal records to replay items; domain replay errors bubble from `resume_game`; current user-facing unreadable handling is described for store reconciliation damage.
- `crates/chess-domain/src/game.rs`: `DrawOffer` replay gate requires `AwaitingMove`, then rejects `ComputerComputer` with `ReplayError::WrongState`; replay stops at first bad fact and retains the game prefix.
- `crates/chess-app/src/resume.rs`: `open_for_resume` returns a writer and recovered records; codec conversion and `Game::replay` follow; replay error returns `ResumeAppError::Replay` before any suspend/resume append.
- `crates/chess-app/src/session.rs`: `SessionRegistry::resume` exposes only `Active`, `Terminal`, or `Final` plans; errors propagate.
- `crates/chess-store/src/journal/recover.rs`: store-level damaged journals are rebased and reported; this store routine does not interpret domain matchup semantics.
- `crates/chess-app/src/recovery.rs`: `CoreRecovery` handles missing/corrupt store restoration, not domain replay incompatibility.

**Current behavior implication:** a c–c legacy `DrawOffer` causes `Game::replay` to return an error with a valid prefix. `resume_game` returns that error. From inspected callers, no app-level path is shown to preserve/export/quarantine that intact journal or to offer the existing `VoidUnreadableGame` flow for this specific domain error. The store may already have reconciled its records before the app detects the domain error. The journal is not appended by this failing app path. Whether the UI/core turns this error into a recoverable user-facing state is **UNV-1**.

## Decision drivers and assumptions

- **DRV-1 — New-state correctness:** after the change, no normal public app command can create a new c–c draw offer or answer event.
- **DRV-2 — Legacy continuity:** pre-existing journal evidence remains available and a user gets a defined outcome rather than a stuck, silently discarded, or rewritten game.
- **DRV-3 — Data integrity:** journal bytes and the corresponding store state are not silently made inconsistent.
- **DRV-4 — Valid modes:** h–h and h–c draw behavior remains unchanged.
- **DRV-5 — Reversibility:** rollback and downgrade behavior is explicit.

Assumptions requiring validation:

- **ASM-1:** c–c `DrawOffer` is not emitted by any current supported application command after the proposed policy and command guards are applied. Validate with command-path/code search and a test at the command decision boundary.
- **ASM-2:** the legacy facts of concern are syntactically valid records that store reconciliation accepts; this is a domain-semantic incompatibility, not byte/CRC damage. Validate with a fixture using the journal codec and store recovery path.
- **ASM-3:** the existing persistent store schema has no app/domain replay compatibility marker or journal generation that can reliably distinguish records written before versus after the behavior change. Validate against store schema and all supported released formats before choosing a cutoff strategy.
- **ASM-4:** a human-visible preservation path can be added at the app boundary without requiring store schema change. Validate in Core/UI command and error mapping review.

Unverified items:

- **UNV-1:** how the production Core/UI presents `ResumeAppError::Replay` today and whether the caller retains an accessible game/journal handle after error.
- **UNV-2:** whether old c–c `DrawOffer` streams can contain later `DrawDeclined`, `DrawDropped`, `Suspend`, `GameEnd`, or other records, and which suffix patterns exist in real data. Inspect sample journals if available; do not infer prevalence.
- **UNV-3:** whether appending a store-side `Voided` marker while retaining an original journal is currently supported for a domain replay failure, and whether it can be done atomically without rebasing/replacing source bytes.
- **UNV-4:** compatibility expectations for opening a journal written by a newer build after downgrade; no build-version barrier was found in the inspected replay API.

## Option A — Strict writers, legacy-tolerant replay

**Mechanism.** Deny c–c `RespondDraw` at the public policy boundary and prevent `Game::decide` from emitting `DrawOffer` for c–c (the latter protects non-policy callers). Keep replay able to apply a c–c historical `DrawOffer` under the old reducer semantics. Optionally add a replay warning identifying the legacy-invalid fact; warning addition is an additive public result semantic and needs interface review. Do not translate or remove the fact. Continue to interpret following facts by existing replay rules.

This separates write validity from read compatibility: the command side enforces the invariant while the reducer remains able to read old event history. Because replay itself is a public domain interface, retaining old behavior means callers can still construct a synthetic fact stream and obtain `DrawOffered`; this is deliberate read compatibility, not permission for app commands to create the event.

**Interfaces and state.** `Policy::check` changes the supplied c–c `DrawOffered` response result to `DrawNotAvailable` as proposed. `Game::decide` gains an invariant check; exact error should reuse an existing denial only if semantically correct, otherwise a new error variant/type is an API change. `Game::replay` signature can remain stable. An additive `ReplayWarning` is a public enum change and downstream exhaustive matches may break; avoid it or classify as G2 interface impact. `Game` runtime state can be `DrawOffered` after replay, potentially with an offer to a computer in c–c. The existing recovery flow then treats it as active/interrupted and may suspend/resume it, retaining its legacy pending-offer state. This preserves history but risks a non-actionable state; must specify whether session startup automatically drops this legacy offer, and if so append an explicit `DrawDropped` with a reason only if the domain contract supports such a fact for c–c. Never synthesize/remove the old `DrawOffer` record.

**Journal/store effect.** No format/version migration. Old record bytes remain and replay applies them. New command paths cannot append them. If normalization is chosen, it adds new records after the legacy fact; it does not rewrite past bytes. Store reconciliation and journal CRC semantics remain unchanged.

**Migration and rollback.** No bulk migration. Rollback of the new writer guard could re-enable creation of invalid facts; rollback of the replay compatibility code could make already accepted legacy records unopenable again. An executable release rollback therefore must retain the compatibility reducer (or disable the affected resume path) even if the policy correction is reverted. A downgrade to a build with the strict replay rejection will fail on such journals; compatibility needs to be carried across supported downgrade window or downgrade must be blocked for affected journals.

**Failure modes.** A malformed legacy suffix can still fail for its original error. Unexpected fact following `DrawOffer` remains governed by replay rules. If the legacy pending offer has no valid consumer, the game can appear stuck or crash recovery can preserve a state that no command resolves. A future developer could accidentally re-enable writing if only policy is guarded. Test both policy and `decide`/fact emission. Warning-enum expansion could break exhaustive consumers.

**Verification.** Replay fixtures for c–c `DrawOffer` alone and each observed suffix; assert source journal bytes unchanged, `ReplayOutcome` applied count/state, warnings if specified, and that no new offer fact is produced via every public command path. Verify h–h/h–c flows; stop/restart recovery for a pending legacy offer; repeat resume idempotence; run current-build → downgrade behavior explicitly.

## Option B — Strict writers, quarantine incompatible journal at app boundary

**Mechanism.** Keep proposed strict c–c replay rejection and add an app-level typed compatibility outcome when replay returns the specific c–c DrawOffer violation. Do not expose a writable session and do not append recovery facts. Preserve the original journal bytes in place or make a verified, no-overwrite copy into a quarantine location before any user-directed resolution. Surface a dedicated `JournalCompatibilityRequired`/recovery state containing game ID, failing sequence, valid prefix count and safe actions. This is distinct from raw corruption: bytes are valid but incompatible with current domain policy.

Possible user choices after preservation: (1) export/inspect and leave quarantined for a compatible build; (2) explicitly void as unreadable/incompatible if the existing void workflow can preserve the original bytes and maintain store consistency; (3) use an offline compatibility conversion tool that creates a separate derived journal while retaining source. Do not silently truncate to the replay prefix and continue.

**Interfaces and state.** Public `Policy::check` gets proposed `DrawNotAvailable`; domain replay continues to return its existing `WrongState` unless a typed error is added for clearer matching. The app’s error/recovery protocol changes: new recovery state/error/action and UI/CLI messages are required. SessionRegistry must distinguish this condition from generic `ResumeAppError::Replay`, and retain stable source identity. No Game is spawned. Store’s current `open_for_resume` reconciles/applies the whole journal before returning, so app detection happens after that operation; any quarantine/void resolution must account for the store already reflecting the journal. A quarantine that merely copies bytes preserves source but does not by itself resolve the unfinished DB row/slot. The design must define a store-supported atomic park/void operation or leave the row locked/unavailable pending user action.

**Journal/store effect.** Preferred initial behavior makes no change to journal bytes or format. Quarantine metadata should be separate, versioned app metadata (or a filename/location convention) and must not be mistaken for a live journal. If the original is moved, the operation needs durable no-replace semantics and app/store coordination; copy-first plus hash verification is safer for preservation but needs collision handling and space/error behavior. A derived converted journal must have an explicit new format/version or provenance marker; never overwrite the source.

**Migration and rollback.** No bulk migration; affected games are handled on demand. Rollback can restore the original live journal from quarantine only after taking the game lock and confirming no replacement journal exists. Preserve a hash and exact copy; failure to create/verify quarantine must leave original in place and block destructive resolution. Downgrade requires either restoring the original and using an older compatible build or carrying the new quarantine-aware app forward; do not let an older build create a new journal for the same game. If a void marker is written, rollback must not erase it or restore a playable row without transactionally reconciling store and journal.

**Failure modes.** Disk full or permission failure while copying; collision or symlink/path confusion; crash between copy and metadata/row state update; app/store disagree on whether a game is active; the journal may already have been rebased by store before app sees the domain error; user may void and later discover original evidence inaccessible; repeated startup may repeatedly present the condition. Define idempotence, locking, alert/logging and no-overwrite behavior. Do not route to existing `VoidUnreadableGame` until confirming it preserves readable source and handles post-reconciliation store state.

**Verification.** End-to-end fixture through `MoveJournal::open_for_resume`, `JournalCodec`, `Game::replay` and app recovery UI/core. Assert exact source bytes/hash preserved, store row/slot outcome explicit, no writer/session or appended record on detection, retry is idempotent, failed quarantine leaves source and state untouched, collision/permission/disk-full paths are safe, and restore/backup includes quarantined source. Verify valid h–h/h–c replay unaffected and downgrade cannot silently resume/overwrite.

## Comparison

| Criterion | Option A: tolerant replay | Option B: strict replay + quarantine |
|---|---|---|
| Stops new invalid c–c events | Yes, if both policy and command emitter are guarded | Yes, with same dual guard |
| Old journal preservation | Leaves original intact and readable | Explicit preservation workflow; stronger operator visibility, more machinery |
| User continuity | Can resume, but legacy `DrawOffered` may be non-actionable | Blocks session until explicit recovery choice |
| Public/API impact | Policy semantics and command error; optional warning enum; replay remains compatible | Policy semantics plus new app recovery contract; domain error can remain existing |
| Journal format | Unchanged | Unchanged initially; quarantine metadata/derived conversion needs a defined format |
| Store consistency | Existing flow naturally reconciles records; app may continue from legacy state | Hard problem: store reconciliation occurs before replay; quarantine alone does not resolve row/slot |
| Migration | None; compatibility code needed in all supported builds | On-demand quarantine; no bulk migration; operational workflow needed |
| Rollback/downgrade | Must preserve tolerant reader or block downgrade | Must restore/use source safely; strict old/new build interoperability still needs explicit policy |
| Complexity | Lower, but semantics of invalid legacy state need careful containment | Higher, explicit and safer when state is truly unplayable; atomicity/preservation work required |

## Recommendation

**Recommend Option A as the first compatibility design, with a required containment rule:** legacy replay may recognize and preserve the old fact, but app recovery must not expose a permanent, non-actionable c–c `DrawOffered` session. Before choosing it, determine whether historical suffixes exist and define one deterministic resolution that appends auditable facts without rewriting prior journal bytes. If no safe deterministic continuation exists, Option B is preferable, but only after the Store/app boundary can park the reconciled row and preserve the exact source atomically.

**Confidence: Medium-low.** Option A aligns with event-log compatibility and avoids destructive migration, and current APIs already replay a single fact vocabulary. Confidence is limited because real legacy suffix distributions and downstream UI behavior are unknown, and replaying an invalid state may create a frozen game. Option B appears more explicit but current store recovery mutates/rebases before app semantic replay and no evidence establishes an atomic quarantine/park path.

This recommendation is not approval of either design and does not satisfy the human G2 gate by itself. Brian should choose a direction only after UNV-1 through UNV-4 are resolved or accepted as explicit assumptions.

## Open validation items

- **OQ-1:** What user-visible state should an affected c–c game enter: resume under a legacy compatibility rule, remain quarantined/read-only, or be explicitly voided? Proposed default: preserve and quarantine if no valid continuation can be shown.
- **OQ-2:** Can the Store mark/park a reconciled game as non-resumable while retaining its journal bytes and preventing slot reuse until a user resolves it?
- **OQ-3:** What downgrade window is supported, and can release tooling block downgrades when journals contain post-cutover events?
- **OQ-4:** Are there known released journals with this fact, and what suffixes follow it?

## Acceptance criteria evidence

- **Two technically distinct alternatives:** satisfied by strict-writer/legacy-tolerant reducer versus strict reducer with app-level quarantine.
- **New invalid-event prevention:** both alternatives guard policy and the domain command emitter; prevention at all app entry points remains to be verified (ASM-1).
- **Existing journal preservation/recovery:** Option A retains the event stream; Option B requires copy/hash/no-overwrite quarantine and defined resolution. Current app behavior for replay errors is documented as an evidence gap (UNV-1).
- **Consumer behavior:** policy, replay, SessionRegistry, app recovery state and user-facing outcome are described for each.
- **Journal/API impacts:** public semantic changes, possible additive warning/recovery contract, and no-format versus metadata/derived-format effects are described.
- **Migration/rollback:** on-demand/no-migration and downgrade/rollback constraints are described for both.
- **Failure cases:** replay suffix/state issues, quarantine and partial-operation failures, store consistency and retry behavior are listed.
- **Verification:** unit, replay, integration, failure-injection, preservation and downgrade cases are listed.
- **Recommendation/confidence:** stated above. No implementation or gate approval is claimed.
