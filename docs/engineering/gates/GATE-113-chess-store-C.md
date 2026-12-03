# GATE-113: chess-store part C (backup, restore and row IO)

| Field | Value |
|---|---|
| Gate | **GATE-113** |
| Baseline | B7; SDD-chess-store v1.0 and CR-A3 (`chess-a0r.20`) |
| Tier | **G3.** Q1 no (one crate). Q2 yes: `BackupManager`, `RestoreService`, and `RowIo` are new consumer-facing surfaces under IFP-ST-04/05. Q3 no. Q4 no. Q5 no schema change proposed. Q6 no. Q7 no when implementation follows the baseline. Q8 yes: restore replaces the live database after replay; import can irreversibly replace stored rows. Highest tier G3. |
| Approver | Brian Prascher (human; G2/G3 authority) |
| Status | **APPROVED by Brian Prascher on 2026-11-30.** See Human decision below and Beads gate record linked from `chess-a0r.3.8`. |
| Scope | `crates/chess-store` Part C: DD-ST-020 BackupManager, DD-ST-021 RestoreService, DD-ST-022 RowIo, CT-ST-070, failure-mode campaign, and the Part C failpoint callsites `backup.after_copy` and `restore.*`. |

## CHG-113 Implement Part C within the baselined SDD

- **Goal and driver:** `chess-a0r.3.8`, acceptance as written: automatic backup cadence/retention (D-35), restore replays retained journals, and FaultPlan kill/power-loss/store-unavailable tests establish no completed move loss (NFR-2).
- **Authority:** SDD-chess-store v1.0 G2 baseline (`chess-cdb`); GATE-109 G3 approval with conditions covers D2 only. Its condition 3 separately requires the `backup.after_copy` and `restore.*` callsites/tests before first release (`chess-a0r.3.60`), but does not approve Part C behavior. GATE-112 covers D4 only. No Part C implementation approval was found.
- **Design boundary:** retain the SQLite schema, journal bytes/version, directory layout and crate dependency edges. Implement the SDD sequence as written: automatic backups after startup only with no other live process; any verified backup copy satisfies the 24-hour cadence; retain three automatic `backups/chess-*.db` files and preserve `bak-v*` / `pre-import-*`; collect a done journal only after a verified copy contains its terminal row at the matching journal sequence. Restore stages a copy, migrates it before replay when needed, replays retained journals, re-finalizes in `ended_at` then UUID order, inserts unfinished slots last, moves unrecoverable/slot-conflicting journals to `unrestored/`, and only then replaces the active database. Row IO uses typed UUID-based rows, export waits for `sync_backlog`, import makes a verified pre-import copy, applies one exclusive transaction, and returns `ImportInvariant` if affected-player checks fail so the transaction rolls back.
- **Options considered:** (1) Implement all Part C behavior under this gate, then hold it pending Brian's G3 decision and the required independent review; (2) implement and gate backup only, defer restore and import to later human gates. Option 1 is the task allocation and avoids leaving consumers without the recovery/data-transfer path; option 2 reduces immediate irreversible behavior but extends the blocked consumer path. Changes are uncommitted in the main working tree; no commit or release has occurred.
- **Consumer impact:** `chess-app::Core` consumes backup and restore services; `ImportExportService` consumes export, import apply and five lookups. Their SDDs already name these consumers. No consumer implementation is changed here.
- **Stored format / migration:** no DDL, row shape, or journal format/version change. Restore/import write existing schema rows. Restore replacement is staged and atomic per the SDD; rollback is to keep `chess.db` untouched on every pre-rename error. No release or runtime migration has occurred.
- **Riskiest assumption / spike:** a completed journaled move remains represented in the staged backup/replay path across process kill and unavailable-store errors. The `backup.after_copy` child kill regression and restore failure-injection tests are the required spike evidence; simulated process kill is not a power-loss test.
- **Rollback plan:** before release, remove Part C modules/tests and additive callsites in `store.rs`, `lib.rs`, and `fault.rs`; restore `backup.rs` to the pre-Part-C implementation. No database rollback or schema migration is required because no schema changes are proposed.
- **Dependencies:** none added. FaultPlan implementation stays in D1; this change only uses its existing registry/harness.
- **Conditional item:** `CreateFreshStore` is omitted from this change. Although the tracker has a stale note calling it unblocked, the task instruction says to wait for the Brian ruling; the implementation does not rely on that action.
- **GATE-109 condition:** `chess-a0r.3.60` remains open until all required callsites and kill tests (including D2 and D3 owners' `finalize.*`, `reset.*`, and `apply.*`) are present and the registry test passes. Part C work alone cannot close it.
- **Evidence:** `docs/engineering/step2-store-C-evidence.md` (Engineer stance; incomplete until implementation and verification finish).
- **Reviewer findings / disposition:** pending a fresh Reviewer invocation. No self-approval is claimed.

## Human decision

**Approved by Brian Prascher on 2026-11-30.** Brian's direct instruction was: “GATE 113 option A was explicitly approved by me yesterday. Please proceed with GATE 113 approved”. This approves GATE-113 (G3), including the Part C public surface and restore/import stored-data effects described in this package. The approval follows his 2026-11-29 Option A decision (`chess-a0r.3.68`), which authorized implementation within B7/SDD/CR-A3. Approval decision issue: `chess-a0r.3.69`; resolved human gate: `chess-e80`.

The Beads gate record is linked from `chess-a0r.3.8`. GATE-113 approval does not close the implementation task, approve a release, or close GATE-109 condition `chess-a0r.3.60`. Those require their own completion evidence and decisions.

## Engineer record, second pass (appended; **GATE-113 remains OPEN, NOT APPROVED, PENDING Brian Prascher**)

Engineer stance only. No gate is approved, no issue is closed, nothing is committed. `CreateFreshStore` (F-A07) was not implemented.

- **Built (uncommitted, `crates/chess-store`):** DD-ST-021 `RestoreService`, DD-ST-022 `RowIo` (export snapshot, `apply_import`, five lookups, pre-import copy, `ImportInvariant`), CT-ST-070 (in-crate part), the failure-mode campaign, failpoints `restore.after_replay`, `restore.before_rename` (GATE-109 condition 3, part C names) and six more registered names. Details, assumptions ASM-C-1..9, mutants and coverage: [step2-store-C-evidence.md](../step2-store-C-evidence.md).
- **New public surface (G2 items for Brian):** listed in the evidence record, section "New public items". The SDD names the entities but gives no signatures for restore or row IO; the signatures are the engineer's proposal.
- **Needs a Brian ruling:** (1) FIND-C-02, no automatic backup in the open that creates the store; (2) the aside and pre-import names (ASM-C-1, ASM-C-2); (3) ASM-C-3, the restored copy drops process and lease rows; (4) ASM-C-6, a restore refuses on an ELO-1 failure; (5) ASM-C-7, no restore without `store.id` (F-A-FIND-007 is open).
- **Findings:** FIND-C-02 (Minor, fixed, awaiting confirmation): first-launch backup broke `first_launch` test. FIND-C-03 (Minor, open, SA/SDD): seven `StoreError` variants are absent from the SDD 3.8 table. FIND-C-04 (Minor, open, owner chess-a0r.3.60): three failpoints (`finalize.after_journal_end`, `finalize.after_commit_before_rename`, `reset.after_commit_before_voided_record`) have no call site in the crate; GATE-109 condition 3 stays open. FIND-C-05 (Info): `finalize.before_commit` exists only on the live `finalize_game` path.
- **Not done / not independent:** no Reviewer pass has happened; power loss is not simulated; Intel macOS is not tested; MC/DC not measured.
