#!/usr/bin/env bash
# Run only from the session that received Brian's approval lines directly (or by Brian).
# Records: chess-a0r.3.125 and chess-a0r.3.126. No commit, push or sync.
set -euo pipefail
cd /Users/brianprascher/Projects/chess
export BEADS_ACTOR=program-manager
bd close chess-a0r.3.124 --reason "Answered: chess-a0r.3.125, chess-a0r.3.126."
bd gate resolve chess-ama --reason "Brian, own words: 'I pass G2 at chess-ama for items 5, 6 and 7: yes' (chess-a0r.3.125). Does not close .3.96; no corrective acceptance."
bd gate resolve chess-53c --reason "Brian, own words: G2 for CR-53 items 12 to 15 with the retry design, build on a branch and measure, no merge (chess-a0r.3.126). Returns to him if either architect confirmation fails."
bd close chess-i82.6 --reason "Closure authorized by Brian (chess-a0r.3.125). Evidence: .pm/CR-48-SA-G1-review-2026-12-02.md; G2 gate chess-zhn added and decided."
S="Superseded by CR-54: Brian replaced his earlier set-aside choice (chess-a0r.3.125). Not completed, passed or verified."
bd dep remove chess-a0r.22.3 chess-45r
bd dep remove chess-a0r.3.81.8 chess-kn0
bd dep remove chess-a0r.3.81.8 chess-a0r.22.5
bd dep add chess-a0r.3.81.8 chess-a0r.3.114.6
for t in chess-a0r.3.101.5 chess-a0r.3.101 chess-a0r.3.107.1 chess-a0r.3.107 chess-a0r.22.3 chess-a0r.22.4 chess-a0r.22.5; do
  bd update $t -s open >/dev/null; bd close $t --force --reason "$S"
done
for g in chess-45r chess-kn0; do bd close $g --force --reason "CLOSED AS SUPERSEDED, NOT PASSED. $S"; done
bd dep cycles
bd ready --exclude-type epic -n 100
