# B33 App Core protocol schema independent review

**Date:** 2026-12-07 (America/Chicago)  
**Issue:** `chess-a0r.3.214.3`  
**Baseline:** B33  
**Stance:** Review Board only; independent of SDD authoring invocation.  
**Verdict:** **RETURN** — resolve FND-2143-01 before `.204.8` implementation.

## Scope and gate

Reviewed `docs/design/SDD-chess-app.md` §11.11.1–.8 and IFP-APP-03/06 against the approved B32 package, approved B33 package, B33 baseline record, decisions `.3.213.1` and `.3.214.1`, and relevant CLI, server, desktop/Tauri, UI, and Store SDD contracts. The B33 baseline record confirms implementation is sequenced after this independent review. No source or SDD edits were made.

`GATE-2143`: blast radius 2 (shared product contract), reversibility 1 (pre-implementation SDD correction), novelty 1, regulatory/safety 0, change cost 1, data sensitivity 0, cross-component coupling 2 = **7, R1**. This is a focused schema review, not a full architecture evaluation. Alternatives for resolving the finding are recorded without selecting a new contract.

## [Review Board] Findings

### FND-2143-01 | Severity: Blocker | Lens: Interface completeness / consumer usability

**Claim:** The accepted `GameDetails.tags` member has no defined type, members, or serialization shape, and there is no exported type that consumers can use to name it.

**Evidence:** SDD §11.11.3 line 1964 writes `tags` without a type and calls it “the existing PGN tag projection”; line 1976 repeats that reference but does not identify a projection type. IFP-APP-06 lines 420–423 lists the exact root protocol exports and domain/store value exports; neither `GameTag` nor `PgnTags` is present. The B33 package §B (GetGame reply) recommends `GameDetails{snapshot, tags, eco?, opening_name?, variations}` but does not specify the inner `tags` shape. The B32 package §D requires consumer-used protocol exports to be exact and warns against exporting persistence rows. The current Store `GameTagRow` is `{game, name, value}` (`crates/chess-store/src/rowio.rs:40–46`), while the PGN rules `PgnTags` has a different fixed-field-plus-extras shape (`crates/chess-rules/src/pgn/mod.rs:298–310`); neither is identified by the approved package as the public `tags` contract. Store rows are not an app-owned DTO. CLI/UI SDDs identify `GetGame` as the History details path (`docs/design/SDD-ui.md:466`; `docs/design/SDD-chess-cli.md:472`), and the server forwards protocol values unchanged per B32/B33 evidence. Thus the shared consumer contract cannot be implemented or generated exactly without inventing a type, leaking a lower-layer type, or omitting data.

**Required action:** Close the schema gap with an exact app-owned type/field/tag/nullability definition and include it in the exact IFP-APP-06 root export list, or explicitly define the field as a concrete existing exported type if that is the approved intent. Update the package/baseline trace if this requires a new cross-component shape. Do not start `.204.8` against the ambiguous field.

**Decision boundary:** The accepted packages do not select the missing shape. Candidate resolution paths include a new app-owned tag projection or a precisely identified existing exported representation; their compatibility and data semantics differ. Because the choice changes a shared public contract used by CLI, server, and desktop, Brian’s standing decision rule requires escalation if an author cannot resolve it within already-approved intent. This is a gap in the accepted package, not evidence that the author should silently pick a shape.

## Coverage result

The sampled B32/B33 request, query, reply, event, snapshot/projection, import/export, and root export decisions are represented in §11.11.1–.8. In particular, the B32-fixed all-data `ExportData`, latest-verified-backup `RestoreBackup`, and `Bytes`/`Saved` behavior remain stated; the B33 defaults are present for move delay, import plan/resolution, PGN export destination, fresh-store result, duplicate policy, query filters, analysis purpose/progress, and resolved event bodies. No additional runtime behavior was found in the amendment. The one conformance failure is the incomplete `tags` member and export surface above; therefore the acceptance criterion for exact consumer coherence is not met.

**Serialization review:** The SDD retains adjacent serde tags `{kind,body}`, UUID string IDs, optional-field convention, unknown inbound-field denial, and the no-`Option<Option<_>>` rule. B33’s adjacent-tagged unions are explicitly named. `WallMs` is an `i64` in the domain (`crates/chess-domain/src/types.rs:361`), consistent with the stated safe JavaScript integer range. `GameSnapshot.seq` remains `u64` as already established; no new mismatch introduced by this amendment was identified. The package’s TypeScript/serde compatibility assumption remains recorded in SDD ASM-APP-02 for implementation-time validation.

**Validation:** `git diff --check -- docs/design/SDD-chess-app.md` passed during review. No tests were run; this was a document/contract review and the schema is not yet implemented.

**Not analyzed:** Runtime behavior, implementation quality, generated TypeScript output, and serialization tests; those remain for `.204.8` and its integration verification after this finding is resolved.
