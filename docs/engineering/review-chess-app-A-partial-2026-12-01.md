# Independent Review — Chess App Part A Partial Slices

## Review record

| Field | Value |
|---|---|
| Stance | Reviewer only; independent of the implementation author |
| Baseline | B10 as requested; source snapshot captured 2026-12-01 04:03:16 UTC |
| Status | Findings issued; no gate approval or completion claim |
| Scope | `lib.rs`, `convert.rs`, `gateway.rs`, `journal_codec.rs`, `recovery.rs`, `resume.rs`, `session.rs`, `setup.rs`, inline tests; corresponding reported evidence; App SDD and referenced Store contracts |
| Inputs | `docs/design/SDD-chess-app.md`; `docs/design/SDD-chess-store.md`; `docs/engineering/step-chess-app-A-evidence.md`; `docs/engineering/app-a-gateway-interface-trace-2026-12-01.md`; `.pm/FIND-APP-A-001-append-contract-assessment.md`; `.pm/FIND-APP-A-002-recovery-contract-assessment.md` |
| Standards | No MISRA, CERT, or AUTOSAR coding standard was identified as in force for this crate; no standards-conformance claim is made |

The tree was already broadly modified and uncommitted. I did not stage, edit, or revert source. SHA-256 hashes at capture time:

| File | SHA-256 |
|---|---|
| `crates/chess-app/src/lib.rs` | `ea3b477c6fc7666441651e147631571d785ac23018bf847202d6442c9aa148f1` |
| `crates/chess-app/src/convert.rs` | `9570826fa86271d3c02b333492a62099236451c37656567392dad8f666518aa3` |
| `crates/chess-app/src/gateway.rs` | `18310ae937a811151fd09074cbc4e2fe3c07dd64d01c217a628541e6fc6bdb8e` |
| `crates/chess-app/src/journal_codec.rs` | `b909721cb5d9e460d69f9fb088bf2ee9b8845cdfc911d4ddae4ea632d2463d6f` |
| `crates/chess-app/src/recovery.rs` | `f58392f1fb8144b786629efe3b94717616e40e1322c139790771d228a146aea0` |
| `crates/chess-app/src/resume.rs` | `d4f631914d395d0d39d76aa4056db893f8ccedd34a050b48a64542639f5ed7f3` |
| `crates/chess-app/src/session.rs` | `0e5c949b52e9cd027d2f47ecfd8cc959c63d08c19dc72b93823f98ce3854216d` |
| `crates/chess-app/src/setup.rs` | `06dbb9d574406a83aaf728482c8bb561d561dd99f06d9da6f9bdea62bf1f9588` |
| `docs/engineering/step-chess-app-A-evidence.md` | `0dba26e0f4e05ec22a8c81b187ca52e15e6015cb0f18698b828c3a7f95a566e5` |
| `docs/design/SDD-chess-app.md` | `84ec75a0f0160230f61d920482a05cc41534fa03d86d582c3aca6915448fa639` |
| `docs/engineering/app-a-gateway-interface-trace-2026-12-01.md` | `cb952c796c59a00b5ada1c482e09c6470627586f71dca377c76d14ffd2a1c7f6` |

The SA trace is useful for approved interface allocation, but its current-state statements about gateway pool/factory/cancel wiring are stale against the captured source: `gateway.rs` contains `EngineFactory`/`EnginePool`, active-search registration, and cancellation. I used source as the implementation evidence and the SDD as the behavioral contract. A hash comparison at 04:08:32 UTC matched all captured source, evidence, and SDD hashes; no concurrent content mutation was observed during this review window. Other worktree paths remained concurrently modified.

## [Reviewer] Findings

### FIND-APP-A-REV-001 — GameEnd records hard-code `analysis_used = false` (conditional contract concern)

- **Severity / confidence:** Major potential impact / Suspected as a design breach. The code behavior is direct; whether the cited design clause is authoritative is unresolved.
- **Location:** `crates/chess-app/src/session.rs:566-578` and `:673-683`.
- **Evidence:** Both live terminal persistence and terminal replay finalization pass `analysis_used: false` to `FinalizeInputs`. SDD §11.5 has a dated note saying the gateway should write the accumulated latch into `GameEnd` and the Store should OR it (lines 1588 and 1599), but that note explicitly says it is “not reviewed, not approved.” Therefore this review does **not** treat it as an approved requirement or decide whether it applies to B10. The Gateway implementation has a Store-backed latch (`gateway.rs:208-222`, `:331-349`), but no session read/transfer is present.
- **Impact:** If the dated D-138 note is adopted, an analyzed Training game can have a Store latch true but a `GameEnd` record false, so recovery can diverge from live state. Until its authority is resolved, this is a design-contract question rather than a confirmed defect against approved SDD text.
- **Reproduction / closure evidence:** The current evidence contains no test that grants analysis, ends or terminally replays that game, and compares the `GameEnd` payload with the Store latch. Have the SDD owner confirm whether D-138 applies to B10; if adopted, add/run the paired assertion for live and replay finalization. If not adopted, disposition the note and document the intended source of `GameEnd.analysis_used`.

### FIND-APP-A-REV-002 — Normal package test/build is blocked by denied dead-code warnings

- **Severity / confidence:** Major / Confirmed.
- **Location:** `Cargo.toml:98-100` sets workspace `warnings = "deny"`; `crates/chess-app/src/lib.rs:4-10` declares the partial modules, while the unintegrated gateway/session types and methods are reported dead by the compiler.
- **Evidence:** `[RAN]` `cargo test -p chess-app --features test-support --no-fail-fast` exited during `chess-app` compilation with 35 dead-code errors (including `EngineGateway`, its traits and helpers, `SessionRegistry::shutdown`, `restore_and_open_store`, and conversion helpers); no tests ran. A second attempt with `RUSTFLAGS='--cap-lints allow'` was stopped during dependency compilation before tests ran, so it supplies no test evidence and is not a passing build.
- **Impact:** At this captured source state, the ordinary workspace lint policy prevents building the package, so the inline tests and reported focused test results cannot be independently rerun without changing the code or suppressing the required lint. Intentional incompleteness does not make the current package buildable.
- **Reproduction / closure evidence:** Run the normal package check/test command after the implementation is wired into reachable production paths (or after an explicitly reviewed scoped lint policy is established). Closure requires the unmodified policy command to compile and focused tests to execute; do not count the lint-capped attempt.

### FIND-APP-A-REV-003 — UUID reuse error does not preserve the specified validation shape

- **Severity / confidence:** Minor / Confirmed.
- **Location:** `crates/chess-app/src/setup.rs:24-25`, returned at `:85-90`.
- **Evidence:** DD-APP-08 specifies a different setup under an existing UUID as `ValidationFailed{field: game_uuid, reason: uuid_reused}` (SDD line 1052). The implementation returns the distinct unit variant `GameSetupError::GameIdReused`, which carries neither the field nor the reason code. No mapping adapter is implemented in the reviewed files.
- **Impact:** Callers cannot directly preserve the specified field/reason contract from this error; an unreviewed adapter would need to invent or reconstruct that mapping. The normal idempotent same-setup result is present as `StartOutcome::Existing`.
- **Reproduction / closure evidence:** Exercise an existing game UUID with a changed setup and assert the public error mapping is exactly `field=game_uuid`, `reason=uuid_reused`; trace the mapping through the eventual Core/front-end boundary.

### FIND-APP-A-REV-004 — Engine-pool acquisition failures bypass the gateway audit

- **Severity / confidence:** Minor / Confirmed by control flow; failure path not injected.
- **Location:** `crates/chess-app/src/gateway.rs:321-331`, `:426-434`, and `:505-516`.
- **Evidence:** The generic request path calls `self.engines.analysis(priority)?` before appending its Allowed audit entry. The computer-move and draw-decision paths similarly call `computer_side(...)?` before appending Allowed. If factory acquisition returns `EngineError` (including spawn/unavailable errors), `?` returns with no audit entry. DD-APP-11 requires an audit entry as part of the gateway’s spy/audit contract and defines `spawn_failed` as an EngineUnavailable failure (SDD lines 1117 and 1123).
- **Impact:** Failed engine acquisition is invisible to the gateway audit ring, so audit is not a complete record of authorized attempts or engine failures.
- **Reproduction / closure evidence:** Use a factory test double that fails `analysis` and `computer_side`; assert a single audit entry records the approved outcome/failure and that no search runs. The existing evidence lists no factory-acquisition failure test.

## Reviewed slice assessment

| Slice | Review result against design | Evidence / limits |
|---|---|---|
| `lib.rs` facade | Partial; not a complete App API | Exposes modules but no `Core` or `FrontEndSession`; the evidence correctly marks `Core::open/open_default` unimplemented. Current lint failure is FIND-002. |
| `convert.rs` | Design intent appears aligned | Conversion is isolated and validates permille before creating engine personality; evidence reports two focused tests, not rerun because package compilation fails and capped run did not finish. `[UNV]` current test result. |
| `journal_codec.rs` | Contract mapping inspected; no direct defect found in sampled paths | Maps Fact/record and replay items, carries supplemental terminal data, rejects partial clock pairs. Evidence claims field-key and round-trip tests; not rerun in this review due build blocker. Full UT-APP-16 property/conformance and CT-APP-04 remain unverified. FIND-001 concerns caller-supplied finalization data, not codec conversion. |
| `recovery.rs` | Explicit restore-only subset; consistent with stated partial scope | Requires a confirmation token and reopens before its helper returns. FIND-APP-A-002 remains open for fresh-store/import and Core transition; no finding here treats those unfinished functions as implemented. Current restore tests not rerun. |
| `resume.rs` | Partial crash-resume preparation | Uses Store `open_for_resume`, codec replay, and appends recovered suspend/resume facts before applying them. Evidence’s targeted resume test was not rerun. Whole-journal reconciliation and all interrupted failure modes remain unverified; do not claim full resume acceptance. |
| `setup.rs` | Slot reservation and append order are present; contract gap FIND-003 | Store `SlotTaken` maps to `UnfinishedGameExists`; journal creation follows successful row reservation, matching DD-APP-08 sequence. Same UUID/same setup returns Existing. Wider startup/retry and matchup/mode matrix not implemented/reviewed. |
| `session.rs` | Partial actor persistence and terminal paths; finding FIND-001 | The inspected flow appends before applying/finalizing and publishes the game snapshot after persistence. Shutdown primitive exists but is not Core-wired. No component/failure injection was run; EngineGateway and session integration is absent. |
| `gateway.rs` | Partial policy gate and engine-result checking; finding FIND-004 | Context lookup and policy check precede search, and search results are normalized/validated. Gateway-trace statements that no pool/factory/cancel support exists are stale. Request planning, caller-owned profile provenance, analysis update events, Core/session integration, and worker requeue remain unimplemented per evidence. Audit on factory failure is not covered. |

## Separately unimplemented — not reviewed as completed behavior

The evidence correctly leaves these out of completed acceptance: Core startup/reopen and `Core::open`/`open_default`; complete FrontEndSession and service ownership; recovery CreateFreshStore/import and recovery-to-Ready; full EnginePool request/cancel lifecycle integration; worker readiness, shutdown and preemption/requeue; analysis update delivery; complete resume orchestration; cross-boundary component and failure-injection tests. CR-44’s SDD lifecycle proposal at §11.6 is marked G2 pending, so this review does not treat it as approved design or pass that gate. FIND-APP-A-001’s append contract is recorded as dispositioned by the evidence; I did not re-review Store implementation as a separate change. FIND-APP-A-002 remains partly open as documented.

## Gate impact and verdict

**Verdict: Review findings remain open; no acceptance recommendation for the partial batch as a whole.** FIND-002 prevents normal package compilation; FIND-001 is a likely persistent-data discrepancy; FIND-003 and FIND-004 are narrower contract/audit gaps. This review does not pass GATE-114, approve G1/G2/G3, establish Systems Engineer acceptance, or claim `.3.12` complete. GATE-114 remains the applicable review gate and must be updated/handled by its owner after disposition; its current header still names baseline B8 and SDD v1.0 (`docs/engineering/gates/GATE-114-chess-app-A.md:6`), so its owner should reconcile that record to B10/current approved inputs before any gate decision. No source fix was made here.

## Test and analysis record

- `[RAN]` `cargo test -p chess-app --features test-support --no-fail-fast` — failed in compilation before tests: 35 denied dead-code warnings; exit status nonzero.
- `[UNV]` `RUSTFLAGS='--cap-lints allow' cargo test -p chess-app --features test-support --no-fail-fast` — stopped during dependency compilation before a test result; no pass is claimed.
- `[UNV]` Evidence-reported focused tests for gateway, codec, convert, recovery, resume, session, and setup were not rerun to completion in this review.
- Not run: clippy, formatting, mutation tests, sanitizers, fuzzing, SAST/SCA/secrets scans, SBOM checks, full Store integration, Core/worker/recovery integration, or failure injection.
- Not analyzed: full public protocol/error mapping beyond the setup UUID error shape; every `JournalCodec` enum case against generated property data; full multi-process slot races; complete crash/power-loss semantics; worker/Part B behavior.
- Assumptions: SDD DD-APP-08 and DD-APP-11 behavioral text remains the controlling contract for these partial slices; explicitly labeled unapproved G2 proposals are not treated as approved requirements.

## Acceptance criteria

| Criterion | Status | Evidence |
|---|---|---|
| Independent review covers each implemented slice against current SDD | **Met with limits** | Slice assessment above covers every requested source file; incomplete integration is separated explicitly. |
| Findings include exact location, severity, impact, and reproduction/closure evidence | **Met** | FIND-APP-A-REV-001 through 004 include these fields; the first and fourth are not reproduced through a complete application integration. |
| Relevant focused test claims rerun or clearly marked unverified | **Met** | Normal test command rerun and failed during compilation; focused results and lint-capped attempt are explicitly marked `[UNV]`. |
| Scope, limits, and gate impact stated | **Met** | Review record, unimplemented section, test/analysis record, and gate impact sections. |
| No fixes, human decisions, completion claim, or gate pass | **Met** | Read-only source review; no source edits; verdict explicitly withholds acceptance and all approvals. |

### Skills used

`swe-governance` (reviewer stance, evidence scheme, gate discipline); `code-review-conformance` (adversarial findings and confidence); `component-testing` (boundary/failure evidence gaps); `failure-mode-analysis` (partial persistence, error path and audit checks). No Mermaid was added, so Mermaid validation was not applicable.
