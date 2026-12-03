# FIND-CR43-REV-03 — Human disposition package

**Status:** Option A selected by Brian on 2026-12-01; CR-45 draft authorized, no design or implementation approval  
**Baseline context:** B10  
**Decision issue:** `chess-a0r.3.81.8.3`  
**Finding:** `chess-a0r.3.81.8`  
**Systems Engineering trace:** `.pm/FIND-CR43-REV-03-SE-trace-2026-12-01.md`  
**Architecture options:** `.pm/FIND-CR43-REV-03-design-options-2026-12-01.md`

## Decision requested

Brian: choose whether an interrupted Store set-aside must remain distinguishable from a valid first launch until the operation is safely resumed. This decision controls whether CR-43 Store implementation `.3.81.3` may proceed and what behavior App Core can rely on.

## Context

FIND-CR43-REV-03 describes a rename interruption after `journal/` has moved into `missing-*` but before the valid root `store.id` moves. The current root may then look like an accepted first-launch layout. Systems Engineering found that DAT-5 does not explicitly specify this intermediate state; D-126/D-137 and SDD note 22 permit the root-only classification, while older SDD note 14 says `Store::open` answers `Missing` while any trace remains.

The available tests cover root-level traces and retry behavior, but do not call `Store::open` after a real partial move and before retry. No requirement, SDD, RVTM, or implementation change has been made for this finding.

## Options

| Choice | Consequence | Cost and risk |
|---|---|---|
| **A. Require interrupted set-aside to remain non-openable (recommended)** | Authorize the PM to draft a CR that clarifies the requirement/verification basis, reconciles the SDD, and develops the Architect's durable marker as a candidate design. G2/G3 review remains required before implementation and stored-state acceptance. | Adds requirements/design/test work and delays `.3.81.3`; reduces the chance that an interrupted recovery is treated as a clean first launch. Marker durability, concurrency, corruption, and downgrade behavior still need engineering evidence and review. This choice does not itself approve the marker design or authorize implementation. |
| **B. Preserve the D-137 first-launch classification** | Treat the state as permitted first launch even when a `missing-*` archive exists; disposition the finding as not a DAT-5 violation. Reconcile the older note 14 wording through change control and add a test that proves the selected behavior while confirming the archived files remain unchanged. | Avoids a new marker format, but a newly opened store may not surface the prior archive to the user. The archive is not deleted, but recovery visibility is weaker. Requires clear SDD text and verification so the behavior is deliberate. |
| **C. Defer** | Leave `.3.81.3` and dependent App Core recovery/integration work blocked; revisit before the first release. | No immediate design or implementation cost; Phase 3 recovery work remains stalled and the conflicting design text and test gap stay open. |

## PM recommendation

Choose **A**, with moderate confidence. The trace shows a real verification gap and conflicting approved design text. Requiring an interrupted operation to remain distinguishable better protects the recovery path. The durable marker is only the Architect's candidate; exact requirements, interface behavior, filesystem guarantees, and verification must be resolved through the CR and human gates.

## Evidence and process status

- SE trace: `.pm/FIND-CR43-REV-03-SE-trace-2026-12-01.md`; its task `.3.81.8.2` is closed after PM acceptance review.
- SA options: `.pm/FIND-CR43-REV-03-design-options-2026-12-01.md`; its task `.3.81.8.1` is closed after PM acceptance review.
- Source records: `docs/requirements.md` DAT-5 and dated decisions; `docs/architecture.md` D-126/D-137; `docs/design/SDD-chess-store.md` notes 14, 22, and 27; `docs/engineering/store-rework-specs.md` NF4 cases; `docs/engineering/step2-store-CR43-evidence.md` CT-ST-016 evidence.
- The finding `.3.81.8` remains open and blocks `.3.81.3`. No implementation is authorized by this package.
- The separate CR-44 G2 gate `chess-4wb` remains open; this decision does not resolve it.
- No commit, push, or remote Beads sync was performed.

## What happens next

- **A (selected):** CR-45 is drafted at `.pm/CR-45-interrupted-store-set-aside.md` (`chess-a0r.22`). Brian must separately approve that CR and its baseline before any implementation task is opened.
- **B:** Not selected.
- **C:** Not selected.

**Recorded decision:** Brian selected **A**. The decision is recorded in `chess-a0r.3.81.8.3`; PM prepared the CR-45 draft at `.pm/CR-45-interrupted-store-set-aside.md` (`chess-a0r.22`). The finding remains open pending approval of CR-45, baseline control, and verified implementation. The original CR-43 B9 approval is a separate, previously resolved decision recorded in `.pm/CR-43-D119-empty-database-reconciliation.md`.

**Current execution constraint:** the active project instruction prohibits commits. A new approved CR would normally require recording a new local Beads baseline before its tasks are opened. No Git commit, push, or remote Beads sync is authorized.
