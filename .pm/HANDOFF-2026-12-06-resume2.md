# Phase 3 handoff · 2026-12-06 · G2 proposal draft

## Verified state

- Beads epic is `chess-a0r.3`; B22 is the current approved baseline for the scoped G1 work. Preserve the modified worktree; do not commit, push, or sync Dolt without explicit authority.
- G1 decision `.190.5` is still **OPEN**. Brian approved the CR-AppCore-G1 v0.1 / Option B B22 baseline, but has not passed/returned the G1 review package. The package is `.pm/CR-AppCore-G1-human-review-package-2026-12-06.md`.
- `.204` is the deferred G2 CR. Its complete deferred task breakdown is `.204.1` diagnostic spike, `.204.2`–`.204.13` implementation/integration, `.204.14` independent SWE review, `.204.15` SA review, `.204.16` PM package, `.204.17` human G2 gate. No G2 work is authorized or dispatched pending explicit G1 pass and separate G2 approval.
- `.3.182` remains stale `in_progress`; `.3.183` remains open. Do not force-claim or re-dispatch. `.3.184` is closed and only a prerequisite. `.3.187` records approved factory-owned engine shutdown design.

## Work in this session

- Answered user question: SHA-256 fingerprints canonical PGN content for stored `content_hash` duplicate detection; it is not encryption/authentication. CI separately verifies pinned ECO dataset checksums.
- Wrote deferred proposal `.pm/CR-AppCore-G2-draft-2026-12-06.md` and commented on `.204`.
- Verified SDD §4.3 event-stream semantics: global stream carries `ServerStopping` and can gap after lag (client re-queries); game stream begins with snapshot and is gap-free per subscription. No dependency change authorized.
- Proposal estimates 32–50h directional implementation effort including the 1–2h diagnostic spike, plus 4–7h reviewer/PM preparation; low confidence pending current reachability analysis.
- `bd dep cycles` reports none. No code tests run in this session.
- Targeted `bd lint` passed with no warnings across the CR and 17 children. The current B22 ready queue has no authorized code task; `.190.5` is the pending human G1 decision. `.3.12.6`/`.182` are stale B20 claims and must not be re-dispatched, and `.188.5` was excluded from B22.

## Next action

Wait for Brian's explicit decision on `.190.5`. If passed, present the exact G2 deferred proposal for separate approval; only then baseline/dispatch. If returned, process the requested G1 rework first. Do not treat the CR approval as gate passage.
