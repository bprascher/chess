# FIND-APP-A-002 — Recovery contract assessment

| Field | Value |
|---|---|
| Artifact | FIND-APP-A-002 |
| Version / date | 1.0 / 2026-11-30 |
| Owner / stance | Systems engineer / Reviewer |
| Baseline context | B8; review of the approved app/store designs and current source |
| Scope | Recovery after `Store::open` reports `Missing` or `Corrupt`; no design or source changes proposed here |

## Finding

**Disposition: Accept with comments; implementation contract needs explicit recovery orchestration and verification.** The reported mismatch is a real interface/lifecycle seam, but the evidence does not establish a conflict with the system requirements. `Store::open` returns an error without a `Store` handle for a missing or corrupt database; the app design nevertheless requires `Core` to exist in `NeedsRecovery`. This is implementable if `Core` retains the resolved `DataDir` and store options independently of an optional live `Store`, and uses recovery services that operate on `DataDir` or establish a usable store before import. The app SDD does not specify that ownership shape, so it is an implementation-design question.

There is, however, a material verification gap for **import after open failure**. DAT-5 requires import from a user-selected file when a previously existing store is missing. The app SDD admits `PreviewDataImport` and `ApplyDataImport` while in recovery, but its ordinary import path calls `RowIo` on a `Store` and performs a merge. The sources do not define or verify how a corrupt database is replaced, or how a missing store is initialized before applying that merge. The Store SDD explicitly leaves the empty-database restore/import behavior unverified. Resolve this in implementation design and add end-to-end verification; if no supported sequence can satisfy the existing requirement, raise a change request rather than silently narrowing the recovery command set.

## Trace to authoritative sources

| Source | Evidence | Assessment |
|---|---|---|
| `docs/requirements.md` §DAT-5, lines 673–685 | Integrity failure requires a user message, restore offer, and unchanged damaged file. Q51 says a previously existing but missing store prompts start-empty or import-from-file. Verification calls for corrupt-file bytes unchanged and missing-store fresh/import choices to work. | Authoritative system requirement. It explicitly establishes the missing-store import path; it does not explicitly require import as an alternative for a corrupt store. |
| `docs/requirements.md` §DAT-2, §IF-5 | Import merges with existing data and requires user collision choice; DAT-5 refers to DAT-2 for import from file. | Import semantics assume a target store; no target-creation/replacement behavior is stated here. |
| `docs/design/SDD-chess-app.md` DD-APP-01, §4.12 and SEQ-APP-07; UF-APP-09 | `StoreMissing`/`StoreCorrupt` produce a `Core` in `NeedsRecovery`; accepted commands include `CreateFreshStore`, `RestoreBackup`, `PreviewDataImport`, `ApplyDataImport`. Successful recovery reruns startup. UF-APP-09 records the design resolution that recovery mode is needed because open can fail before commands are dispatched. | Approved design is consistent with a Core that has no live Store handle, but does not define the internal representation or the complete missing/corrupt import sequence. The `StoreCorrupt` import option is broader than the explicit DAT-5 minimum. |
| `docs/design/SDD-chess-store.md` §§3.7.1, 3.9.1, 3.9.2 | `Store::open` returns typed `StoreError`; `Missing` and `Corrupt` map to app protocol problems. `RestoreService::new(DataDir)` is independent of `Store`. §3.9.1 note 14 specifies `Store::create_fresh(options)` for the missing-store case. | Restore and fresh-store paths can be called without an opened `Store`, per the design. `create_fresh` is a specified interface but is not present in current `crates/chess-store/src` (see implementation evidence below). |
| `crates/chess-store/src/store.rs` lines 102–160; `crates/chess-store/src/open.rs` | `OpenedStore` owns `Store` and `OpenReport`; `Store::open` returns `Result<OpenedStore, StoreError>`, and propagates `open_blocking` errors before constructing the `Store`. | For `Missing`/`Corrupt`, caller receives no `OpenedStore` and therefore no `Store` handle. This confirms the seam; it does not preclude Core from existing without one. |
| `crates/chess-store/src/restore.rs` lines 117–160 | `RestoreService::new(DataDir)` and `restore(path)` construct/run the restore job from the directory. | Restore does not require a `Store` handle. |
| `docs/design/SDD-chess-app.md` ALG-APP-11 and `docs/design/SDD-chess-store.md` §3.9.1 note 24 / architecture Addendum N | Archive import previews independently parse input, but apply uses store import. The current design note says whether restore/import can replace an existing empty `chess.db` is `[UNV]`. | The import-after-open-error transaction and corrupt-target treatment are not demonstrated by the reviewed evidence. |

## Contract interpretation and options

| Option | Description | Assessment |
|---|---|---|
| A — preserve current contract (recommended) | Core stores `DataDir`/recovery context separately from `Option<Store>`. On missing store, establish a fresh store through `create_fresh` and then apply the confirmed import; on corrupt store, use `RestoreService` for restore and define a safe, evidence-backed route for file import (for example, explicit set-aside followed by fresh-store creation), preserving the damaged file/traces. Reopen and rerun startup after successful recovery. | Best fit to DAT-5 and the approved SDD. Requires explicit transaction/failure semantics, especially whether a failed import may leave a fresh empty store and how the corrupt original is preserved. Add tests before claiming closure. |
| B — change Store API | Add a recovery-capable open result or DataDir-based import operation so Core can execute recovery without first creating an ordinary Store. | Consider only if A cannot meet the existing behavior safely. Public API and Store SDD change may require change control; assess downstream callers and tests. |
| C — narrow app recovery behavior | Remove import from one or both recovery states or restrict corrupt-store recovery to restore. | Not recommended absent evidence that the system requirement cannot be met. Removing missing-store import would conflict with DAT-5; narrowing only corrupt-store import may be compatible with DAT-5 but changes approved app behavior and needs a reviewed change request. |

## Verification impact

The current DAT-5 verification text covers a corrupt-file restore offer with byte preservation and a missing-store import choice, but does not fully state the transition mechanics. Add/confirm app integration cases that prove:

1. `Store::open` returns `Missing`/`Corrupt` with no handle while `Core::state()` is `NeedsRecovery`, and non-recovery commands return the retained problem.
2. Missing-store `PreviewDataImport` works before a store exists; confirmed apply imports expected data, runs startup, and reaches `Ready`.
3. Corrupt-store restore leaves the damaged file unchanged until atomic replacement; failed restore leaves it unchanged and reports a useful next step.
4. If corrupt-store import remains an offered action, it preserves the corrupt file/traces, handles apply failure without silent data loss, and reaches `Ready` only after successful import and startup.
5. Create-fresh behavior and import setup are tested together, including a failure between fresh-store creation and import completion.

Do not claim the existing code verifies these flows: current `crates/chess-store/src` has `Store::open` and a DataDir-based `RestoreService`, but no `create_fresh` symbol was found. This assessment did not run tests.

## Reviewer self-check

- Confirmed source behavior from implementation for `Store::open` error propagation and the `RestoreService` constructor/restore entry point.
- Distinguished the system requirement (missing-store import) from the app SDD’s additional corrupt-store import affordance.
- No requirement, SDD, architecture, source, or tracker state was modified. No tests, commit, push, or Dolt sync were performed.
- The reviewer did not approve a gate, accept risk, or close the finding.

## Assumptions

- B8 is the controlling baseline context supplied by the work order. The app SDD includes dated notes beyond its declared baseline; this review treats the specifically cited approved design and user-authorized decisions as controlling, and flags unverified notes rather than treating them as implementation proof.
- The `DataDir` passed to `Store::open` can be retained by Core or reconstructed from the same resolved configuration; the implementation has not yet demonstrated this.

## Open items (TBD/TBR/TBC)

- **TBD / app implementation owner:** define Core’s recovery-context ownership when `Store::open` fails; before recovery implementation is accepted.
- **TBD / app and store owners:** specify and test missing-store import sequencing and failed-apply behavior; before DAT-5 verification is claimed complete.
- **TBD / Brian via change control if needed:** decide whether `StoreCorrupt` should expose import in addition to restore; only if the app owner cannot safely implement the approved affordance.
- **TBD / store owner:** implement or identify the scheduled `Store::create_fresh` work before relying on it; the current source search found no implementation.

## Questions for you

None required to complete this assessment. A human decision/change request is **not currently necessary** if Option A can satisfy the approved requirements. If it cannot, present a concrete change request with impact analysis before changing the contract.

## Next step

Hand this assessment to the app implementation owner for a concrete recovery lifecycle design and verification cases, then independently review that design before implementation is accepted.
