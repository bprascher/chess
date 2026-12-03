# CR-55: re-plan CR-53 work for the retry design

**Status:** DRAFT. Modifies B16, proposes B17. Tracker chess-a0r.3.127, gate chess-4r9.

**Why:** Brian's retry design and "wait for the engine" answer (chess-a0r.3.126, relayed) replace the reviewed contract (no retry, reply without waiting). Both earlier CR-53 reviews covered the old design; review finding CR53R-01 showed a retry does not fit with a 5 s database wait. The G2 line approves the new contract; changing tasks, acceptance and estimates is a plan change and needs approval.

| Task | Change | Min (B16 -> B17, PM estimate) |
|---|---|---:|
| .108.4 requirements | v0.3: up to 5 retries within 10 s (analysis-mark save only), about 1.5 s per attempt and 0.2 s apart, busy message and manual retry, unconfirmed outcome, reply waits for engine, about 25 s screen limit | 30 -> 75 |
| .108.5 design | Redesign, first confirming: (1) this one save can use a shorter database wait; (2) moves are not held up between retries. If either fails, stop and return to Brian. Apply CR53R-10 to 12; drop the "leave items 13 and 14 open" acceptance | 20 -> 120 |
| .108.6 | Full fresh re-review of both | 30 -> 60 |
| .108.7, .108.8 | Controlled edits | 45, 60 -> 60, 90 |
| .108.9 | Check of edits | 30 -> 30 |
| new | chess-store change for the shorter per-save wait, only if .108.5 shows it is needed | 0 -> 60 |
| .108.10 | Build on a branch and measure; no merge | 120 -> 180 |
| .108.11 | Review | 60 -> 75 |

Total about 395 -> 750 min. All figures are estimates and untested.

**Options:** approve (recommended); return; defer CR-53 (chess-19w.7 stays open).
**Reply wanted:** "Approve CR-55 and B17: yes / no".
