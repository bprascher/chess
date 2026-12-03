# Human Disposition: App A UT-APP-16 `think_ms` Round-Trip

**Status:** Brian selected Option B on 2026-12-01. PM is authorized to draft CR-48 defining canonicalization of `think_ms: None` to `Some(0)` and revising UT-APP-16/SDD verification wording. This does not approve the SDD change, baseline, or implementation; strict round-trip acceptance remains open until the CR is approved and verified. Recorded on `chess-a0r.3.12.23`.

- **Package ID:** FIND-APP-A-UT-APP-16-HDP-2026-12-01
- **Version:** 1.0
- **Date:** 2026-12-01
- **Baseline:** B10
- **Finding:** `chess-a0r.3.12.23`
- **Status:** Option B selected by Brian; CR-48 draft authorized only

## Decision rationale (resolved)

The selected contract is canonicalization of a Move fact with `think_ms: None` to `Some(0)`. Full UT-APP-16 acceptance remains blocked until CR-48 is approved, controlled, and verified.

## Evidence

- The SDD requires `record_to_fact(fact_to_record(f, ctx)) == f` for every Fact variant (`docs/design/SDD-chess-app.md` §4.7 and §8 UT-APP-16).
- The encoder writes `think_ms.unwrap_or(0)` (`crates/chess-app/src/journal_codec.rs:72`). The decoder always returns `Some(p.think_ms)` (`crates/chess-app/src/journal_codec.rs:278`).
- Counterexample: `Fact::Move { think_ms: None, ... }` encodes the value `0` and decodes as `think_ms: Some(0)`.
- The domain states that missing `think_ms` counts as zero in time-total seeding (`crates/chess-domain/src/game.rs:34-35`), but that statement does not explicitly authorize codec equality to normalize `None` to `Some(0)`.
- The software engineer made no production, API, SDD, or requirement change. Further representable UT-APP-16 vectors are being completed separately; they do not close this finding.

## Options

| Option | Decision | Consequence, cost, and risk |
|---|---|---|
| **A. Preserve `None` versus `Some(0)`** | Require the journal conversion to retain the distinction. | Would require a journal representation or version change because the current payload stores an integer. Highest compatibility and migration risk: journals are persisted data. Requires formal change control and the applicable human design/release gate before implementation. |
| **B. Define canonicalization to `Some(0)` (recommended)** | Accept the current normalization as intended and amend UT-APP-16/codec design under change control to specify equality after this canonicalization. | Keeps the existing journal representation and matches the domain's stated time-total meaning. Requires an SDD/change-control update and verification of the revised contract; it does not make the current strict equality statement true as written. |
| **C. Defer** | Keep UT-APP-16 strict acceptance open and make no design or implementation change now. | No immediate format or SDD change; App A acceptance remains partial and the finding continues to block the strict property claim. |

## PM recommendation

**Recommend Option B**, with medium confidence. The domain already treats absent think time as zero, while the journal's integer payload cannot distinguish absence from zero. Canonicalization documents the observed behavior and avoids a persisted-format change. This recommendation does not approve a change request or amend the baseline; if selected, PM will prepare the required change-control delta and route it through review before editing the SDD.

## What happens next

- **A:** PM prepares a change request for preserving the distinction, including journal-format compatibility analysis and required design gate; no implementation starts before approval.
- **B:** PM prepares a change request to clarify the canonicalization and verification criterion; no SDD edit occurs until the change is reviewed and approved.
- **C:** PM records the deferral and keeps UT-APP-16 / App A acceptance open.

