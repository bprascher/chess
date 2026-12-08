# B21 baseline record

Brian approved CR-60 in his December 5 option B response on `chess-a0r.3.188` and separately directed the requirements cleanup on `chess-a0r.3.188.4`. On December 6 he selected “Record B21 locally (Recommended)”, authorizing a local Dolt checkpoint of the pending Phase 3 tracker updates and release of the three deferred documentation tasks.

| Issue | Work released under B21 |
|---|---|
| `chess-a0r.3.188.2` | Refresh the current architecture description and extract change history. Verify decision trace, links, and diagrams. |
| `chess-a0r.3.188.4` | Refresh the requirements presentation and extract history. Preserve approved wording, verification status, and traceability. |
| `chess-a0r.3.188.3` | Build the project glossary from the current architecture and controlling documents. Start after the architecture wording needed by the glossary is settled. |

Phase 3 retains run-to-gate autonomy and the existing G-4 exit at `chess-a0r.3.25`. CR-60 stays open while its work is outstanding. `chess-a0r.3.188.5` stays open for residual inline notes and review. `chess-a0r.3.189` remains a separate CR-58 allocation finding. The three CR-60 task estimates and an estimate-based critical path are unrecorded. At the checkpoint, Beads reported 134 of 189 direct Phase 3 child issues closed.

The local Dolt checkpoint is `67dsgqdt`, with the `baseline-b21` pointer and a [574-issue snapshot](baseline-b21.jsonl). The baseline-to-HEAD check was empty, dependency-cycle and CR-60 template checks passed, and Beads listed all three tasks open with B21 metadata. The previous `baseline-b20` pointer is preserved. The 17-issue checkpoint delta also contains pending tracker records, including the closure of the [Stage 1 presentation task](DB-stage1-presentation-evidence-2026-12-06.md). Stage 1 design and verification remain pending.

The baseline record and snapshot are local. The [existing program plan](https://claude.ai/artifact/KGMbDsAvdDUnX9fAJzFmjQ) retains its original publication state. Git commits and remote sync were outside this checkpoint.
