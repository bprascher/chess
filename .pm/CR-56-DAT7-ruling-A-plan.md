# CR-56: plan the DAT-7 ruling A build

**Status:** APPROVED (Brian, answers 8 and 9, chess-a0r.3.138), applied in B18. Text below is as offered. Tracker `chess-a0r.3.137`; finding `chess-a0r.3.136`. Nothing dispatched.

**Why:** DAT-7 ruling A (resume the moves that can be replayed) is a binding requirement. It is not built, no task existed, and its check (V54-05) is Not Run.

| Task | Owner | Estimate (min, PM guess, no measured basis) |
|---|---|---:|
| `.3.137.1` design: App resume, UT-APP-30 / D-79, whether the store must change, gate class | system-architect | 90 |
| `.3.137.2` build and tests | software-engineer | 180 |
| `.3.137.3` independent review and V54-05 | systems-engineer | 90 |

**Placement proposed:** Phase 3. Design may start on approval. Build waits for `chess-app` to compile (`.3.12.11`). `.3.137.3` blocks gate G-4 (`.3.25`). Any G2 or G3 item in the design comes to you.

**Also offered:** widen `.3.84` to take in the four D4 tests of `.3.129` (same cause; about 45 min more). Without approval they stay two tasks sent to one engineer.

**Impact:** about +360 min (+405 with the fold). No closed work is reopened. Critical-path effect not analysed.

Reply: `Approve CR-56 and B18: yes / no` and `Fold .3.129 into .3.84: yes / no`
