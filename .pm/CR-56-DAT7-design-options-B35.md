# DAT-7 recovery design options for B35

**Status:** Proposal input only; not an approved design or implementation authorization.  
**Target:** Separate B35 change request after B34 is baselined.  
**Current work:** Beads `chess-w7n`; source assessment `chess-w7n.1`.  
**Authority:** DAT-7 and V54-05 remain binding. CR-56 G2 approval covers design items 1 and 3–6 in `.pm/CR-56-DAT7-design.md` v0.3; item 2 remains held. This package does not reopen or weaken the DAT-7 outcome.

## Engagement and evidence

Brownfield recovery in `chess-store`, `chess-app`/domain replay, restore, and front-end recovery handling. Data integrity is the dominant driver. Relevant requirements are DAT-7, NFR-2, RULE-5, and NFR-9; the observable recovery criteria are DAT-7/V54-05: choose the longest intact run held by the journal or Store, preserve the original journal bytes, exclude rejected/later records, report recovered move count, and make repeat resume idempotent. If neither source holds a readable game, offer the specified void outcome.

Current code evidence:

- `Store::open` runs startup journal recovery before returning the store: `crates/chess-store/src/store.rs:175-179`; the scan calls `recover_one` for each journal in `crates/chess-store/src/journal/recover.rs:1184-1218`.
- App semantic replay happens after `open_for_resume` has returned Store-recovered records: `crates/chess-app/src/resume.rs:50-70`.
- Store `StoreOptions::new(DataDir)` has no required semantic validator (`crates/chess-store/src/store.rs:41-61`); `RestoreService::new(DataDir)` independently opens/replays (`crates/chess-store/src/restore.rs:108-160`).
- CR-56 v0.3 says the journal prefix wins after semantic rejection and removes Store rows after that prefix (`.pm/CR-56-DAT7-design.md:99-115`). DAT-7 instead requires the longer intact journal-or-Store run (`docs/requirements.md:584-591`).
- Current Store projection does not preserve full source event history or per-row acknowledgment provenance (`docs/design/SDD-chess-store.md:1479-1485,1512`). Its later CR-51 draft already proposes inspection before mutation, an unresolved provenance oracle, a recovery-required state, and a whole-store barrier, but explicitly marks these as proposed/TBR rather than approved (`docs/design/SDD-chess-store.md:1443-1469,1473-1508`).
- Current review finds the old Store task is coupled to App and restore changes, with normal App compilation still blocked (`.pm/CR-56-current-baseline-impact.md:31-66`; Beads `.3.137.2.1`, `.3.12.11`, `.3.12.14`).

No build, test, or prototype was run for this proposal. Supported-filesystem lock and power-loss behavior, the exhaustive public Store opener inventory, and the presence of independent historical evidence in real user stores are unverified.

## [Architect] Options

### Option A — Whole-store quarantine with evidence-bound candidate admission (recommended for design investigation)

Before ordinary Store reads, writes, backup, export, restore, terminal finalization, or journal collection can use a store, a coordinator enumerates journal/recovery state and prevents generic apply. It takes a consistent read snapshot of source bytes and affected database projection. App/domain validates the journal candidate. A Store-derived candidate may extend it only when independent evidence identifies the same store/game and proves the ordered facts, acknowledgments, clocks, takebacks, and terminal context needed for complete domain replay. A matching ply or a longer `MOVE` projection alone is insufficient.

The coordinator freezes an exact candidate and old/target projection plan. Under exclusive guards, a transaction compares the captured prior state: exact old state permits applying the frozen plan; exact target state is an idempotent recovery; any third state is conflict. Preserve the complete original journal and prior projection evidence before mutation. A typed `RecoveryRequired` result with no writer and retained evidence handles missing/conflicting provenance; it is containment, not proof that DAT-7 recovery succeeded. Restore and every opener use the same protocol. Existing old binaries must reject a recovery marker/version before startup reconciliation or restore.

**Benefits:** It prevents first-encounter startup mutation before semantic replay and protects shared ratings/statistics while candidate state is unknown. It has the best chance of meeting DAT-7 without discarding acknowledged moves. The Store SDD CR-51 draft sections 1453–1469 and 1483–1508 provide a starting proposal, not an approval.

**Costs/limits:** One unresolved journal may block the whole Store, including otherwise unrelated games. More importantly, current projection data may be unable to prove which Store-ahead moves were independently acknowledged. If no independent evidence exists for a legacy store, this option must preserve data and stop; it cannot claim the required longest-run recovery for that instance. A bounded evidence/reconstruction spike is required before detailed design is declared implementable.

### Option B — Per-game quarantine with bounded access to proven-independent games

The same read-only candidate admission and old/target/conflict rules apply, but only the affected game is quarantined. A coordinator may expose other games while the affected game remains unavailable. It must prove that every permitted operation is independent of the quarantined game: shared statistics, ratings, roster/list views, backup/export, restore, terminal ordering (D-72), and any Store writer or direct journal constructor must not expose or mutate contaminated state. If that independence proof fails, the barrier expands to the affected shared scope or the whole Store.

**Benefits:** Better availability when one game's data is damaged and isolation can be proved.

**Costs/limits:** More interfaces and interleavings; high risk of leaking contaminated projections through aggregate views or applying later terminal ratings out of order. Current evidence does not establish safe isolation. It requires a complete caller/view audit and cross-process race tests. It does not solve missing Store-ahead provenance by itself.

### Option C — Keep CR-56 v0.3 behavior (reject)

Continue generic Store startup reconciliation and choose the replayable journal prefix after App rejection, deleting later Store rows. This is smaller and can be implemented sooner, but current startup applies records before App validation and the prefix-only result can be shorter than the valid run DAT-7 requires from Store. It can therefore mutate or discard acknowledged data before the invalid record is detected. It fails the binding requirement and is not recommended or authorized.

### Containment if candidate provenance cannot be proved

Do not treat an ambiguous projection as “neither readable,” do not offer void, and do not return a playable writer. Preserve the journal bytes and a consistent database snapshot, then return an explicit recovery-required/support outcome. This is a temporary fail-closed state and leaves DAT-7 unfulfilled for that case. If the evidence spike proves that legacy Store-ahead history cannot be reconstructed, bring Brian a concrete, case-specific requirement/risk decision; do not silently downgrade DAT-7 or claim success.

## Proposed B35 decision record

**ADR-B35-01 (proposed, not accepted):** Require pre-mutation semantic inspection and evidence-bound candidate selection for journal recovery. The choice between whole-store and per-game quarantine is unresolved; recommend Option A unless an exhaustive proof demonstrates that Option B preserves D-72 ordering and hides all contaminated shared data. Do not select Option C.

**GATE-B35-01:** Human G2 is required before any implementation because the recovery contract changes behavior and interfaces across Store, App/domain, restore, and front-end recovery outcome. Brian must decide the approved design and how an actually unprovable legacy Store-ahead case is handled. No human approval is claimed here.

Decisions to present at G2 after the SE/SA evidence work:

1. **Isolation scope:** whole-store quarantine (A) or per-game/shared-scope quarantine (B), with evidence for all reads, writes, ratings, backup/export, restore, and D-72 terminal ordering.
2. **Candidate proof:** what independent source evidence is sufficient to extend the journal prefix from Store, and what exact conflict oracle binds that evidence to the captured projection. A longer row count or replayable synthesized sequence alone is insufficient.
3. **Unprovable legacy state:** preserve and block for manual/support recovery, or return with an explicitly scoped requirement/risk decision. No silent truncation, void, or loss of acknowledged moves.
4. **Recovery outcome interface:** exact typed Store/App result and user action for transient contention, unresolved provenance, preservation I/O failure, and neither-readable cases. Public error/UI shape remains TBR.
5. **Intent, migration, and rollback:** exact durable intent/candidate schema and version fence must be approved before any emitter is enabled. Every supported old binary and every open/restore/journal entrypoint must reject unknown in-flight state before reconciliation. Rollback is only to a recovery-capable build after intents are drained; no manual marker deletion or downgrade to an unaware binary.

## Data ownership and interface boundaries

| Data/contract | Owner | B35 rule to specify |
|---|---|---|
| Original journal bytes, physical scan boundary, source identity | Store | Read-only inspection first; immutable identity/lease binds any later action. Preserve full bytes before replacement. |
| Game semantics and first invalid fact | App/domain | Decode and replay candidates using the approved legacy rules. Store must not depend on chess rules. |
| Store projection and terminal/rating state | Store | Capture consistent old snapshot; apply only a frozen validated plan via old/target/conflict compare inside transaction. |
| Recovery intent/evidence | Store coordinator, reviewed with App validator | Bind store/game, source identity, candidate, prior/target projection, evidence, and version. Unknown or incomplete intent is retained and blocks ordinary access. |
| User notice and next action | App/front-end | Report recovered move count only after an admitted recovery; recovery-required must provide retry/support and must not imply success. Exact wire/UI contract is unresolved. |
| Restore input and outcome | Restore + Store coordinator | Apply the same inspection/admission and candidate oracle; no bypass via `RestoreService`, `done/`, backup, or direct constructors. |

The interface must not hand the ordinary App a general Store handle, read pool, or writable journal while an affected projection is unvalidated. The exact capability/lease types, lock ownership/cancellation behavior, API errors, and supported-platform guarantees remain design work; names in the current Store SDD's CR-51 draft are not accepted signatures.

## Startup and recovery sequence to design

1. Acquire root/open coordination and enumerate journals, intents, and staging state before generic reconciliation. Enumeration/identity/lock uncertainty fails closed for the affected scope.
2. Capture exact source bytes and structural scan result plus a consistent SQLite snapshot of all affected game, move, clock, terminal, rating/statistic, and cursor data. Do not mutate during inspection.
3. App/domain replays the journal candidate. Admit a longer Store candidate only with independent provenance for every needed ordered event and complete semantic replay. Otherwise retain evidence and enter recovery-required.
4. Freeze candidate and old/target/conflict plan; preserve original source and projection evidence. For an intent, validate it before any legacy settlement.
5. Under the same root/game guards, compare projection to exact old/target state in one transaction. Apply only from old; accept exact target as idempotent; third state is conflict and no mutation.
6. Publish the selected recovered game/notice and writer only after success. Preserve D-72 terminal ordering. Restore follows the same sequence. Release quarantine only after all relevant games and intents are resolved.

Every failure between these steps must leave the original source and projection available for retry or support. A timeout, cancellation, or unknown worker outcome is not rollback evidence and must not release a guard while a write may still run.

## Migration, downgrade, rollback

The candidate intent/manifest may become persistent state. Before any marker or candidate is emitted, a migration/version fence must make every older supported binary reject it before startup recovery, restore, backup, migration, or journal settlement. Audit all openers, direct `MoveJournal` constructors, public `DataDir` mutators, restore paths, and live-process behavior; the current SDD itself says this inventory is incomplete (`docs/design/SDD-chess-store.md:1496-1506,1518`). Specify canonical encoding, limits, unknown-field handling, exact identity fields, and durable write order before implementation. Roll forward only to a recovery-capable version. Rollback requires all intents drained or a reviewed compatible recovery route. This crosses a G3/durable-format boundary and needs a separate approved design if the current B35 authorization does not already include it.

## Lightweight ATAM and fitness functions

Top scenarios and proposed tests (not yet implemented or run):

| Scenario | Design response | Fitness function / evidence |
|---|---|---|
| Semantically rejected journal suffix; Store behind/equal/ahead | Read-only inspect and evidence-bound candidate admission; no prefix-only truncation | V54-05 variants: verify exact selected moves/clocks, no rejected/later facts, exact original byte equality, and repeat-resume identity. For unprovable Store-ahead, assert no write, writer, void, or success outcome. |
| Startup sees invalid journal before any App request | Quarantine before generic recovery/finalization | Inject invalid first-open journal; assert no journal-derived DB/rating mutation before App/domain validation. |
| Restore sees rejected `done/` or live journal | Same recovery coordinator and candidate oracle | Restore matrix: backup behind/equal/ahead, final/unfinished, failure during swap; compare source bytes and projection before/after. |
| Crash/cancel/timeout during recovery intent and apply | Owned guards, immutable intent, idempotent old/target/conflict transaction | Fault injection at each publish/sync/transaction/install boundary; two-process lock/race tests; restart must retain evidence and converge or fail closed. |
| Older build opens store with in-flight marker | Durable version fence before all entrypoints | Compatibility test each supported older opener against marker/version; prove rejection precedes recovery/migration/backup. |

No latency or availability target is claimed. Option A's whole-store availability impact should be measured with an adversarial multi-game fixture; current evidence is insufficient to quantify it.

## [Review Board] R2 pass

**Gate score:** blast radius 2, reversibility 2, novelty 2, regulatory 0, cost 1, data sensitivity 1, cross-component coupling 3 = **11 / R2**. Source: `.pm/CR-56-current-baseline-impact.md:10-14`. Human G2 is required; the current design option package is not approved.

- **Data lens — FND-B35-01 (Major):** Current projection lacks event provenance needed to distinguish independent Store-ahead acknowledgments from state applied from the rejected suffix. Evidence: Store SDD 1479–1485 and 1512; current `MOVE`/`GAME` source. Required: independent candidate oracle or preserve/block and return for human disposition. Do not implement row deletion or inferred event reconstruction.
- **Quality/consistency lens — FND-B35-02 (Major):** Existing startup applies journals before App semantic replay. Evidence: Store 175–179 and recovery 1184–1218 versus App resume 53–70. Required: prove inspection precedes every mutating path, including startup, restore, backup/export, finalization, and direct openers.
- **Evolution/security/operability lens — FND-B35-03 (Major):** A new intent or coordinator is bypassable unless old binaries, direct constructors, and all restore/open paths reject or share it. Current SDD says full caller inventory and old-client fence remain open (1496–1506,1518). Required: complete inventory, version-fence evidence, rollback plan, and explicit support/retry outcome before enablement.
- **Simplicity/availability lens — FND-B35-04 (Major):** Whole-store quarantine can block unaffected games and delayed backups while one history is ambiguous; per-game isolation can leak contaminated state through aggregate views or violate D-72. Required: choose the smallest scope whose independence is proven and measure the availability cost; no current measurement exists.

**Review verdict:** Rework before implementation. The options identify a viable investigation path, not a verified design. The current CR-51 draft is useful input but is not an approved contract. No risk, requirement waiver, G2/G3 gate, or source change is approved.

## Assumptions and limits

- `ASM-B35-01`: DAT-7/V54-05 remain binding. Validate against the approved requirement and Brian's CR-54 ruling before B35 baseline.
- `ASM-B35-02`: some independent evidence may exist for some historical Store-ahead states. Validate via a bounded, read-only evidence spike; do not assume projections prove themselves.
- Not analyzed: real user-store distribution, supported-volume power-loss behavior, exhaustive frontend copy/actions, full cross-process lock implementation, or measured startup/availability impact.

**Recommendation confidence:** Medium for Option A as the design investigation path, based on direct code-order evidence and binding DAT-7. Low that current DB rows can prove every legacy Store-ahead history; this needs the evidence spike. No human sign-off is claimed.
