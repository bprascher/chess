# CR-49 DAT-8 requirements and verification trace

**Artifact:** CR49-SE-RVTM-01 · **Version:** 1.1 · **Date:** 2026-12-02 · **Owner:** Systems Engineer · **Stance:** Engineer

Controlled reconciliation under approved CR-49 (`chess-a0r.3.101`, B13; carried into B14); independent review and CR-45 G2 remain pending. DAT-8 in `docs/requirements.md` is a child of DAT-5. Source: Brian's L1, D1 and boundary decisions `chess-a0r.22.7`–`.22.9`, and `.pm/CR-45-Store-recovery-design-B12.md` v1.2 §§10.1, 10.5, 10.8–10.10. DAT-5's original statement is retained in the requirements document and verbatim in `.pm/CR-45-DAT5-SE-proposal-B12.md`.

| Requirement | Parent / source | Allocation / solution trace | Verification method and level | Verification IDs | Status / evidence |
|---|---|---|---|---|---|
| DAT-8: incomplete marker-aware set-aside is not reported as initialized first launch | DAT-5; CR-45 decisions `.22.7`–`.22.9`; finding `.3.81.8` | System outcome: Store open / create-fresh recovery and App recovery presentation; proposed Store element DD-ST-005. Controlled Store/App interfaces are subject to separate SA alignment. | Test, Store component and Store–App integration; analysis of D1 release guard | CT-ST-091, CT-ST-092, CT-ST-093, IT-DAT5-01, A-DAT8-01 below | Defined for review; **Not Run**. No achievement evidence claimed. |

| ID | Method / level | Setup | Success criterion |
|---|---|---|---|
| CT-ST-091 | Test / Store component | Terminate the process at every approved v1.2 boundary from durable intent publication through durable intent removal; on restart invoke Store open before retry. Include the journal-moved/root-identity-remains case, invalid/truncated/future markers and source/destination conflict fixtures. | At every pending/invalid boundary open does not return an initialized first-launch store. Before/after manifests show each original file remains byte-identical at its original or designated archive path; no overwrite or deletion. Conflicting/invalid states retain evidence and do not mutate it. |
| CT-ST-092 | Test / Store component | Retry each valid recoverable interruption state; repeat after completion. Include competing open/create and process death while locks are held. | Retry reaches the specified completed state with all original bytes preserved; repeating it makes no additional archive or data mutation. Competing operations obey the root-lock contract or return Busy without mutation. |
| CT-ST-093 | Test / Store component | Exercise pristine first launch, valid completed set-aside, and pre-marker legacy controls under D-126/D-127. | Valid first launch and completed states retain their specified behavior; completed `missing-*` alone is not classified as pending. Pre-marker ambiguity is recorded, not claimed detected. |
| IT-DAT5-01 | Test / Store–App integration | Exercise representative pending and invalid states through the App, then retry a recoverable state. | No successful first-launch outcome is presented while pending; the App presents the approved recovery/failure outcome, and preserved prior data is not deleted or overwritten. |
| A-DAT8-01 | Analysis plus test / release | Inventory supported older binaries and demonstrate launch floor against marker-bearing stores, including downgrade attempts. | Every supported older binary is prevented from opening a marker-bearing store; if an enforceable floor is not demonstrated, marker-producing release is deferred. |

## Finite transition and fault inventory — CT-ST-091 / CT-ST-092

Execute each row with a fresh fixture and interruption immediately before and after each listed operation; inject an error at each fallible operation, including sync failure with uncertain outcome. Repeat rows E1–E4 for **every entry** in the approved fixed manifest, including `store.id` last when present. The implementation's final syscall/failpoint list must map every operation to a row; any additional persistence operation adds a row before execution. This inventory is a test design, not a claim that a particular link/rename implementation has been approved.

| Row | Transition / injection boundary | Restart observation and retry oracle |
|---|---|---|
| P0 | Exclusive lock, preflight and archive reservation, before intent publication | No provenance move permitted. Failed lock/preflight causes no mutation; retry rechecks under exclusive lock. |
| P1 | Intent create/write, file sync, publish/no-replace and parent directory sync, including partial write and failed/uncertain sync | Stop without provenance moves on uncertainty. Valid published marker routes to pending recovery; absent marker with all source entries intact may retry from preflight. Partial/invalid/unknown marker fails closed and retains bytes; never infer absence from invalidity. |
| E1 | For each entry, before destination link/rename or equivalent no-replace move | Source-only: resume the same manifest and destination; no replacement. |
| E2 | For each entry, destination creation/link/rename and destination-directory sync | Source-only retries move; destination-only advances after identity/content verification. Both names present, including link-before-unlink, are treated as conflict under v1.2; preserve both and require recovery disposition, never overwrite. |
| E3 | For each entry, source unlink/removal if a multi-step move is used, and source-directory sync | Source-only and destination-only use E2 oracle; both or neither where the manifest requires one are conflicts. A failed/uncertain sync does not permit a successful completion claim. |
| E4 | After each entry and before next entry, including the final `store.id` move | Validate every entry against the fixed manifest; retry uses the same operation/archive, never creates a second archive or moves an unlisted entry. |
| V1 | Final source/destination manifest verification and each required directory durability operation | Mismatch or failed/uncertain sync preserves intent and all evidence, returns no first-launch success. A fully matching state can repeat verification idempotently. |
| C1 | Intent unlink/removal and its parent-directory sync, including failure or uncertain result | If valid intent remains, repeat V1 and removal; if absent, accept completion only when the completed manifest and required durability state are verified. Invalid/inconsistent remnants fail closed. After successful completion, a second retry leaves the same archive and bytes. |
| C2 | Subsequent D-127 schema/first-launch steps after durable intent removal | A failure uses the existing D-127 recovery path; the completed archive remains byte-identical and is never erased. |

At every pending/invalid/conflicting state call `Store::open` before retry and assert no opened first-launch store; compare full before/after path and byte manifests. Test invalid marker vectors (truncated, duplicate, unknown version/field, aliases, symlinks, collisions), lock contention, and concurrent open/journal creation under CT-ST-091/092. The exact error and safe App commands are controlled-interface work under FND-CR49-R01; IT-DAT5-01 cannot be executed until that contract is reviewed.

Process-kill/fault-injection results establish only process interruption behavior and reported filesystem call outcomes. Device power loss requires separate target-specific experiments and evidence of persistence ordering; a passing row above does not satisfy that evidence. macOS/internal APFS is the expected deployment, but the supported-volume matrix and CR-45-specific power-loss evidence are unverified. Accepted risks `.22.11` (power loss), `.22.12` (volume coverage), and `.22.13` (root-lock integration) remain open through G3/release review. Legacy ambiguity `.22.14` remains open and is not risk-accepted by L1.

Trace scope is limited to DAT-8: one child has a parent, a proposed Store/App allocation and planned verification links; zero of its five verification items have execution evidence. DD-ST-005's controlled element table and App interface allocation require SA correction under FND-CR49-R03. Project-wide coverage and orphans were not audited. **Registration gap:** the Store SDD §4 provides the existing CT-ST case catalog, but no authoritative project-wide catalog/ID allocator for all component, integration and analysis cases has been identified. The proposed CT-ST-091–093 and IT-DAT5-01 originated in `.pm/CR-45-DAT5-SE-proposal-B12.md`; A-DAT8-01 was introduced here. A scoped search of `docs` and `crates` found no competing definitions, which does not prove global uniqueness. The verification owner must identify the authoritative catalog and register/confirm all five IDs before execution; until then these IDs are provisional and the cases are not executable as controlled cases. No test, platform experiment, implementation, gate approval or risk acceptance is asserted.

## Change log

| Version | Date | Change |
|---|---|---|
| 1.0 | 2026-12-02 | CR-49 controlled DAT-8 trace and planned verification; preserves L1/D1 boundaries and evidence limitations. |
| 1.1 | 2026-12-02 | Added finite transition/fault inventory and retry oracles for FND-CR49-R02; identified registration and allocation gaps for R03. |
