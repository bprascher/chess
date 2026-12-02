# CR-52 independent systems engineering review

**Artifact:** CR52-SE-REV-01 · **Version:** 1.0 · **Date:** 2026-12-02 · **Task:** `chess-a0r.3.107.4` · **Baseline:** B15  
**Stance:** Independent Reviewer · **Disposition:** **Reject and rework for controlled interface and verification readiness**

## Scope and authority

Reviewed `.pm/CR-52-DAT8-trace.md` v0.1 and `.pm/CR-52-recovery-guard-architecture.md` v0.1 against DAT-8 in `docs/requirements.md`, the CR-49 independent SE and SA findings, decisions `chess-a0r.22.7`–`.22.10`, and risk issues `.22.11`–`.22.14`. Evidence consists of document and scoped current-source inspection; the shared working tree is **TBC** by the configuration owner before use as verification baseline. No test or platform measurement was performed. This review does not pass G2/G3, approve an interface, accept a risk, or waive a requirement.

## Findings

| ID | Severity / characteristic | Evidence | Impact and required action |
|---|---|---|---|
| SE-CR52-01 | **Major — interface completeness / verifiability** | E5/E6 and V52-04 in `.pm/CR-52-DAT8-trace.md` identify public standalone `MoveJournal::new` and `DataDir` mutators as potential bypasses. `crates/chess-store/src/journal/writer.rs:58-59,74-80` allows standalone construction followed by file creation, and `crates/chess-store/src/datadir.rs:109-122,140-154,174-180` exposes root/layout/identity mutation. Architecture OQ-CR52-01 and FND-CR52-01 leave enforcement and public error/visibility implications unresolved. | A guard retained solely by `Store` cannot establish the proposed system invariant. Complete the public and transitive mutation/ownership graph, define an enforceable guard capability and error behavior for each path, and classify any interface change. V52-04 is correctly Not Run and cannot establish complete coverage while its own inventory remains TBR. FND-CR49-R04 and SE-CR49-01 remain open. |
| SE-CR52-02 | **Major — consistency / correct pass oracle** | Trace E2 says a validated pending marker may resume the same operation; V52-02 and V52-03b repeat that allowance. V52-01 says pending/invalid/uncertain states never return a writable Store **or mutate evidence**, without distinguishing the authorized successful `create_fresh` resume. | As written, a correct valid-pending resume that moves the designated original bytes and completes the same archive can violate V52-01, while a blanket exception could hide mutation of invalid/conflicting evidence. Define separate per-entry, per-state pre/post path-and-byte oracles for valid pending resume versus denied, invalid, unknown and conflict states; preserve the accepted DAT-8 pending boundary through durable intent removal. Update procedure and trace before execution. |
| SE-CR52-03 | **Major — interface / NFR-9** | Architecture §4 and trace E1–E4 say existing `Missing`/`Corrupt` values cover multiple causes; `crates/chess-app/src/recovery.rs:45-50,69-95` exposes recovery routing and independent restore, while exact transport/frontend conversion, allowed-command behavior and actionable support guidance remain TBR-52-SE-02. | No reviewed end-to-end user outcome proves DAT-8/NFR-9 across supported frontends or prevents a recovery path from relying on an ambiguous cached error. Specify supported consumers, result/error conversion, safe command authorization and next-step behavior under retained marker/lock checks; obtain required interface classification and independent review. SE-CR49-01 and FND-CR49-R01 remain open. |
| SE-CR52-04 | **Major — feasibility / concurrency** | Trace V52-03c–e and architecture OQ-CR52-03/04 acknowledge unresolved stable lock identity, ownership across detached jobs and Store drop, alias/root replacement and exclusive-to-shared handoff. Current `Store::create_fresh` calls `spawn_blocking` and later `Store::open` (`crates/chess-store/src/store/fresh.rs:25-53`); `RestoreService::restore` independently spawns a blocking job (`crates/chess-store/src/restore.rs:153-162`). | A sequence and verification proposal is not evidence that a single guard remains held across the actual handoff or caller cancellation. Define the ownership/drop and handoff mechanism and no-mutation failure outcomes, including concurrent marker publication, then demonstrate on declared supported targets with deterministic process barriers. The accepted root-lock risk does not establish the contract. |
| SE-CR52-05 | **Minor — verification configuration / trace currency** | V52-01–09 and five prior CR-49 keys are provisional; trace §“Verification ID registration” identifies no authoritative cross-level allocator and calls for registration. V52-03 leaves trial count, targets, barriers and tolerances TBD, and V52-05 requires mapping P0–C2 rows to actual syscall/failpoints. The historical CR-49 trace still states the Store DAT-8 allocation needs correction although `docs/design/SDD-chess-store.md:141` now lists DAT-8. | Verification owner and configuration owner must be named; register/check IDs, reconcile current authoritative trace, fix target configuration, schedules, failpoints, bounds and pass/fail procedures before controlled execution. Keep each case Not Run until evidence exists; the scoped search is not global ID uniqueness proof. |

## Review coverage and prior findings

| Area | Assessment |
|---|---|
| DAT-8 and L1 | DAT-8 remains the no-successful-first-launch observable while a marker-aware operation is incomplete. L1 `.22.7` is forward-only; the trace does not claim detection of pre-marker ambiguity, and risk `.22.14` remains open without inferred acceptance. Negative-condition verification requires the differentiated state oracle in SE-CR52-02. |
| D1 and rollback | `.22.8` requires an enforceable launch floor or marker-producing release is deferred. V52-08 makes that a release qualification, not a demonstrated result; exact supported binary inventory and floor remain open. |
| Prior CR-49 findings | R01/R04 and SE-CR49-01 are not closed: proposed error and retained guard are not yet established end-to-end (SE-CR52-01, -03, -04). R02 has a finite design-level interruption inventory but actual failpoints and the V52-01 state oracle remain open (SE-CR52-02, -05). R03's Store allocation is present; current trace/ID registration remain open (SE-CR52-05). |
| Trace and coverage | One scoped DAT-8 requirement has a stated parent, suggested allocation and proposed V52-01–09 verification. Zero cases have run. Seven entry categories are proposed, not a demonstrated exhaustive public-call graph. This is not a project-wide orphan or ID audit. |
| Evidence and risks | Risk issues `.22.11`–`.22.13` are open with Brian's recorded acceptance of the specified power-loss, volume and root-lock evidence gaps; acceptance is not verification. Process-kill evidence does not demonstrate device power-loss ordering, and the supported-volume matrix is unverified. No additional risk acceptance is inferred. |

## Assumptions and open items

**Assumption TBC:** The inspected shared worktree represents the intended source configuration; PM/configuration owner to establish before design approval or verification. No released-binary, complete frontend, transitive caller, filesystem, kernel-lock, device power-loss, or runtime audit was performed. No standards clause or legal compliance assertion is made.

**Open:** SE-CR52-01–04 are Major; SE-CR52-05 is Minor. Owners are System Architect/interface owner for guard and mappings, Systems Engineer/verification owner for oracles and IDs, and configuration/release owners for baselines, target matrix and D1 evidence. Resolve contract issues before human G2 packaging; resolve procedures/IDs before execution and target/downgrade evidence at the applicable G3/release review.

**Questions for human:** None from this review alone. Any public interface change, G2/G3 disposition, waiver or new risk acceptance is human-only.

**Next step:** Return the design and verification trace for coordinated correction, then obtain fresh independent SA/SE review. If the necessary guard requires an unapproved public interface or requirements change, present a controlled change decision instead of assuming authority.

## Change log

| Version | Date | Change |
|---|---|---|
| 1.0 | 2026-12-02 | Independent SE review of CR-52 proposed guard and DAT-8 trace; evidence is inspection, all proposed cases Not Run. |
