# B34 local baseline record — App Core `GameDetails.tags`

**Status:** BASELINED B34 on 2026-12-07 (America/Chicago). **Approver:** Brian Prascher, decision `chess-a0r.3.215.2`. **Baseline modified:** B33.

## Approved contract

Brian approved Option A: app-owned `GameTag { name: String, value: String }`; required, non-null `GameDetails.tags: Vec<GameTag>`; non-null string members; canonical PGN header ordering (Seven Tag Roster order, then remaining written tag names in bytewise ascending UTF-8 order); `ECO` and `Opening` stay in their separate fields; root-export `GameTag`. No Store row type, persistence change, or additional runtime behavior is authorized.

## Review and baseline evidence

- Decision package: `.pm/CR-AppCore-G2-game-details-tags-delta-2026-12-07.md`.
- SDD amendment: `docs/design/SDD-chess-app.md` §11.11.3 and IFP-APP-06; change trace and log cite CR-215/B34.
- Independent review: `.pm/CR-AppCore-G2-work/b34-sdd-independent-review.md`, PASS for schema conformance.
- Finding `.3.214.4` is closed with the approval, SDD and review evidence. Re-review `.3.214.3` is closed.
- Local Dolt branch: `baseline-b34`; snapshot: `.pm/baseline-b34.jsonl` (653 issues). `bd diff baseline-b34 HEAD` was clean immediately after recording the branch and snapshot.
- `bd dep cycles` is clean. Repository-wide `bd lint` still reports 35 pre-existing template-warning issues; no B34/B35 changed task appears in those warnings.
- `git diff --check` passes. No Git commit/push or remote Dolt sync was made.

## Implementation path

- `.3.204.8` implements the B32+B33+B34 protocol types and serialization/contract tests; it remains blocked until the B34 CR closes.
- `.3.204.11` assembles the accepted `GetGame` tag projection and tests canonical order without exposing Store keys.
- `.3.204.13` verifies the protocol contract and the `GetGame` projection through supported integration profiles.
- No implementation task is claimed complete by this baseline record.

## Separate recovery work

Draft B35 recovery analysis is tracked under `chess-w7n`. It is not part of B34's approved design scope. Current read-only evidence says the old CR-56 prefix-wins prescription conflicts with DAT-7 and current Store/App ordering; no recovery implementation is authorized by B34.
