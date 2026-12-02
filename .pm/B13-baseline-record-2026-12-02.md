# Chess B13 baseline record

**Status:** Recorded locally in Beads on 2026-12-01 (America/Chicago)  
**Source baseline:** B12  
**Approver:** Brian Prascher  
**Approval:** “I approve CR-49 option A” and authorization for local B13 Beads baseline recording  
**Baseline pointer:** `baseline-b13`  
**Snapshot:** `.pm/baseline-b13.jsonl`  
**Current program baseline:** B13

## Approved change

CR-49 (`chess-a0r.3.101`) adds controlled DAT-5/DAT-8 requirements and RVTM alignment, controlled Store/App SDD and decision-log alignment, separate independent reviews, and a detailed-design readiness assessment. Its five tasks total 510 estimated minutes (8.5 hours), excluding gate waits and contingency. The tasks are open in Beads with dependencies intact.

The approval gate `chess-9fd` was resolved only for CR-49 approval. CR-45 G2 `chess-45r` remains open and blocks implementation `.22.3`. CR-45 G3 `chess-kn0` and accepted risks `.22.11`–`.22.13` remain unchanged. No implementation or G2/G3 approval is inferred.

## Baseline recording

- B12-stamped issues in the approved scope were advanced to B13; the Phase 3 epic and program baseline metadata now identify B13 as current.
- CR-49 root and children `.101.1`–`.101.5`, decision `.3.104`, and gate `chess-9fd` are recorded at B13.
- The local Beads version-control commit and `baseline-b13` pointer were created. `.pm/baseline-b13.jsonl` is a local snapshot.
- `.pm/CR-49-CR45-controlled-alignment.md` now records `BASELINED B13`.
- CR-50 is a separate GATE-115 draft and remains deferred behind `chess-y84`; it is not part of the approved CR-49 scope.

## Constraints and synchronization

No Git commit, Git push, or remote Dolt sync was performed. The passive `.beads/issues.jsonl` export was refreshed locally. Local Beads history and the named baseline pointer are not remote synchronization.
