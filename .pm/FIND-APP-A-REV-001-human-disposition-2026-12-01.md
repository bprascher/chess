# Human Disposition — FIND-APP-A-REV-001

## Decision recorded — Option A

Brian selected Option A on 2026-12-01 and authorized a CR draft to carry the accumulated `analysis_used` latch into both live and replay `GameEnd` finalization, with App SDD/traceability and tests. The decision is recorded on `chess-a0r.3.12.10`. It does not approve the design, baseline change, or implementation; the finding stays open until the CR is approved and the contract is verified.

## Decision rationale (resolved)

The selected disposition is Fix through change control. App A review acceptance remains blocked until CR-47 is approved, controlled, and verified.

## Evidence

- Independent review: `docs/engineering/review-chess-app-A-partial-2026-12-01.md`, FIND-APP-A-REV-001.
- Current code passes `analysis_used: false` from both live terminal persistence and terminal replay finalization in `crates/chess-app/src/session.rs`.
- `EngineGateway` sets the Store-backed latch when granting live analysis or what-if analysis.
- Beads decision `chess-a0r.3.52` records Brian's approval that Store finalization ORs the stored latch with the request. That approval settles Store behavior; it does not explicitly approve the separate App SDD note requiring the accumulated value in `GameEnd`.
- The App SDD's dated consumer note says the gateway should put the accumulated value in `GameEnd`, but labels the note unreviewed and unapproved. The current independent review therefore identifies an unresolved application contract and a replay/rebuild verification gap.

## Options

**A. Fix the App A handoff through change control (recommended).** Authorize the PM to draft a CR that makes the accumulated latch available to both live and replay terminal finalization, updates the approved App SDD and traceability, and adds tests proving `GameEnd` and Store state agree. No design change or implementation is authorized until the CR is reviewed and baselined.

**B. Confirm the Store latch is the only required authority.** Treat a false `GameEnd.analysis_used` as acceptable when the Store latch is already true, and explicitly accept that journal-only reconstruction may not preserve an earlier analysis grant. Authorize a documentation/test reconciliation CR to state this behavior.

**C. Defer the disposition.** Keep FIND-APP-A-REV-001 open and block App A acceptance until a later review. No implementation or requirement change proceeds.

## Recommendation

Choose A. The journal is replayed into Store state, and carrying the accumulated flag in `GameEnd` avoids a mismatch between the journal and the stored latch after replay or reconstruction. Confidence: medium, because the App SDD note that states this behavior has not itself been approved.

## Consequences

- A: PM drafts a CR and presents it for approval; implementation waits for an approved baseline and any required design gate.
- B: PM drafts a CR recording the confirmed behavior and its replay/reconstruction limit; no code change is presumed.
- C: no further action on this finding; App A acceptance remains blocked.

Related Beads: `chess-a0r.3.12.10` (finding), `chess-a0r.3.12.9` (independent review, closed), `chess-a0r.3.12.14` (REV-002 through REV-004 fixes in progress), `chess-a0r.3.52` (approved Store latch decision).
