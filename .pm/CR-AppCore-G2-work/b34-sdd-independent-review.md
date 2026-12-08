# B34 App Core protocol schema independent re-review

**Date:** 2026-12-07 (America/Chicago)  
**Issue:** `chess-a0r.3.214.3`  
**Reviewed delta:** B32 + B33 + B34 GameDetails tag projection  
**Decision:** `chess-a0r.3.215.2`, Brian’s option A  
**Verdict:** **PASS** for SDD schema conformance; implementation remains gated on local B34 baseline.

## Review result

`docs/design/SDD-chess-app.md` §11.11.3 lines 1964–1965 and 1977 matches option A: app-owned `GameTag{name:String,value:String}`, required `GameDetails.tags:Vec<GameTag>`, required non-null string members, and a present non-null array even when empty. The JSON example and generated TypeScript interface/array are explicit. There are no `Option` tag members or optional `tags` field.

The ordering matches the accepted decision and the canonical PGN writer: seven roster pairs in `Event, Site, Date, Round, White, Black, Result` order, then remaining written header names in bytewise ascending UTF-8 order. The rules writer constructs its remaining set (including conditional `FEN`/`SetUp`, `TimeControl`, `Termination`, and extras) and sorts those names bytewise before writing (`crates/chess-rules/src/pgn/mod.rs:294–310, 532–565`). `ECO` and `Opening` are expressly excluded from `tags`; the existing separate `eco` and `opening_name` fields remain. The tag projection has no Store key.

IFP-APP-06 line 421 includes `GameTag` in the exact protocol root export list, with all three front ends as consumers. This allows the CLI to name the Rust DTO, the server to forward the protocol unchanged, and desktop/UI TypeScript to use the declared generated type. No Store row or rules type is exported for this choice. The B34 decision is traced in §11.11.7 line 2036; the changelog line 2119 records decision `.215.2`, the new DTO and export, and the absence of runtime/source changes. The B32/B33 schemas remain in the surrounding normative catalog; no B32/B33 decision was reopened or altered by the B34 text.

No unapproved schema or runtime behavior was found. `git diff --check -- docs/design/SDD-chess-app.md` passes. No tests were run because this is a document contract review and no implementation has been made.

## Baseline status

The schema review passes, but the local B34 baseline was not present at review time: `bd diff baseline-b34 HEAD` returned `branch not found: baseline-b34`, and no B34 baseline record was present under `.pm/`. The decision package and SDD both require local B34 before `.204.8` implementation. This is a PM baseline step, not an SDD conformance finding; do not treat this PASS as permission to implement before that baseline exists.

**Not analyzed:** Runtime code, generated TypeScript artifacts, and protocol serialization tests; these remain for implementation and its verification after B34 is baselined.
