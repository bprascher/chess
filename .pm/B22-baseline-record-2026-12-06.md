# B22 baseline record

## Approval

Brian Prascher approved [.pm/CR-AppCore-G1-2026-12-06.md](CR-AppCore-G1-2026-12-06.md) v0.1 with the response: “Approve CR-AppCore-G1 v0.1 and Option B for B22 baseline.” The approval is recorded on program issue `chess-a0r` and CR issue `chess-a0r.3.190`.

Option B is applied: the B22 scope is targeted to the private App Core shutdown/test slice plus B21 work still open at baseline time. The other 50 legacy mismatch items are excluded; no Phase 3-wide metadata restamp was performed.

## Scope included

| Issue | B22 treatment |
|---|---|
| `chess-a0r.3.190` | Approved CR; closed after baseline creation |
| `.190.1` | Private App Core shutdown mutation coverage, SWE, 240 minutes |
| `.190.2` | Fresh independent SWE review, 90 minutes |
| `.190.3` | SA G1 desk review, 60 minutes |
| `.190.4` | PM G1 package, 30 minutes |
| `.190.5` | Human G1 pass/return decision record |
| `.188.3` | Carried B21 glossary task; still open |
| `.188.4` | Carried B21 requirements cleanup; in progress |
| `.188.2` | Closed before B22; retained under B21 |

The G1 sequence estimate is 420 minutes nominal plus 25% contingency (105 minutes). The carried documentation tasks have no recorded estimates; no total effort or completion projection is claimed for the full B22 set.

## Human gate and exclusions

Human gate `chess-8zk` blocks `chess-a0r.3.12.6` public Core/G2 work until Brian explicitly passes the G1 review package and the required G2 change control exists. The G1 pass does not approve public Core, protocol, dependency, persistence, or G2/G3 scope. `chess-a0r.3.182`, `.3.188.5`, and the other 50 legacy mismatch items are outside B22 and are not authorized for re-dispatch by this baseline.

## Baseline mechanics and verification

- Local Dolt commit: `m9g5ep5l` (`Baseline B22: targeted App Core shutdown G1`)
- Branch pointer: `baseline-b22`; previous `baseline-b21` preserved
- Snapshot: [baseline-b22.jsonl](baseline-b22.jsonl), 588 issues
- `bd diff baseline-b22 HEAD`: no changes
- Targeted `bd lint` for the eight included task/CR issues: no template warnings
- `bd dep cycles`: none detected
- Phase 3 autonomy remains `run-to-gate`; G-4 remains unchanged
- Full repository `bd lint` reported 36 legacy issues with 42 template warnings, all outside the targeted B22 task set; no unrelated issues were edited
- No remote Dolt sync, Git commit, or Git push was performed

## Execution started

## G1 decision recorded

On 2026-12-06 Brian said, “I approve the G1 review of .190.5”. The decision is recorded as **PASS WITH CONDITION** at `.190.5`: retain the SA liveness limitation, make no finite shutdown-bound claim, and keep Major finding `.3.159` open. Finding `.3.180` was closed from the B22 test/mutation evidence. Public Core remains held by `chess-8zk` until the separate G2 CR is approved and baselined; the G1 pass does not authorize public Core implementation.

SWE claimed `.190.1` at `2026-12-06T16:09:01Z`. The task is to add mutation-killing private lifecycle tests, verify failing suspension/reporting and journal recovery, and run the supported `test-support` profile. The issue comment contains the work order; the implementation evidence will be added at `.pm/CR-AppCore-G1-test-evidence-2026-12-06.md`.

