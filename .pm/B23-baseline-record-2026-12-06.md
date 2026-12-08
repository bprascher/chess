# B23 baseline record — App Core G2 lifecycle and protocol Part A

## Approval

Brian approved CR-AppCore-G2 v0.2 for a local B23 baseline on 2026-12-06 (America/Chicago): “I approve CR-AppCore-G2 v0.2 for a local B23 baseline.” The approval is recorded on program issue `chess-a0r` and CR issue `chess-a0r.3.204`.

B23 modifies B22. The prior `baseline-b22` pointer and `.pm/baseline-b22.jsonl` snapshot are preserved. B23 authorizes the exact approved issue set and the read-only diagnostic spike `.204.1`; implementation remains blocked pending human ownership/mapping decision `.204.18`.

## Scope included

- CR `chess-a0r.3.204` and children `.204.1`–`.204.18` (18 children).
- Affected legacy Core items: `.3.12.6`, `.3.182`, `.3.183`, `.3.12.11`, `.3.172`–`.3.175`.
- Existing human gate `chess-8zk` and Phase 3 epic `chess-a0r.3` receive B23 baseline metadata. Program `chess-a0r` now records `baseline_current=B23`. Gate `chess-8zk` was closed after the documented G1 pass and G2 change-control approval; `.204.18` remains the separate ownership/mapping hold before code.
- B22 stays preserved; no unrelated Phase 3 mismatches are restamped.

## Execution boundary and open decisions

- First authorized work: `.204.1`, a read-only build-diagnostic and reachability spike. No source edits or legacy status/assignee changes.
- After the spike, `.204.18` asks Brian to confirm the stale B20 assignments and exact legacy-to-B23 mapping. No implementation dispatch before that answer.
- `.3.12.6` and `.3.182` remain `in_progress`, assigned to SWE, with B23 metadata but unconfirmed ownership; `.3.183` remains open. Do not reclaim/reassign or supersede without the `.204.18` decision.
- `.3.12.11` and `.3.172`–`.3.175` remain open until their individual acceptance criteria are evidenced by the mapped implementation.
- `.3.141` Critical and `.3.159` Major remain open/out of scope. G1 pass condition remains: no finite shutdown-bound claim; preserve the SA liveness limit.
- Final human G2 pass/return remains `.204.17`. No release or Phase 3 exit is implied.

## Baseline mechanics and verification

- Local Beads commit: `anfn5vbo` (from `bd vc status`).
- Branch pointer: `baseline-b23`; previous `baseline-b22` preserved.
- Snapshot: `.pm/baseline-b23.jsonl`, exported 615 issues.
- Before execution started, `bd diff baseline-b23 HEAD` reported no changes.
- `bd dep cycles`: none detected.
- Targeted `bd lint` on the CR and 18 children: no template warnings (19 issues checked).
- Phase 3 autonomy remains `run-to-gate`.
- No remote Dolt sync, Git commit, or Git push was performed.

## Estimates and critical path

These remain low-confidence planning ranges from v0.2: implementation subtotal 32–50 hours including the spike; independent SWE review and PM package add 4–7 hours; with 20% contingency, approximately 43–68 agent hours plus human decision latency. The planned critical path is `.204.1` → `.204.18` → `.204.2`–`.204.13` → independent SWE review `.204.14` → SA review `.204.15` → PM package `.204.16` → human G2 gate `.204.17`. Phase autonomy is `run-to-gate`.
