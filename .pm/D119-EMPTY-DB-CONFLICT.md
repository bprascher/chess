# D-119 empty database recovery conflict

**Date:** 2026-11-30  
**Baseline:** B8  
**Related records:** `chess-a0r.3.36` (F-A07/D-119), `chess-a0r.3.12.2` (FIND-APP-A-002), D-126, D-127, D-137  
**State:** RESOLVED by Brian on 2026-11-30; implementation still awaits CR-43 approval and baseline recording.

## Decision recorded

Brian chose **Option B**. The D-127 empty-database exception is confirmed: `Store::create_fresh` may complete first launch when an empty `chess.db` exists; it refuses a schema-bearing or unreadable database. This supersedes only the earlier F-A07/D-119 detail that refused every existing `chess.db`. The other F-A07 Option A rules remain, including Store ownership and moving traces, backups, and related leftovers to a unique `missing-<date>/`. D-126/DAT-5 remain in force. Recorded on `chess-a0r.3.80`; implementation and SDD updates are controlled by CR-43.

## Decision needed

Please choose how `Store::create_fresh` handles an empty `chess.db` when recovery traces are present. This blocks completion of the App A missing-store recovery path and the separate Store implementation task. The user-approved Option A in `.pm/PHASE3-HUMAN-DECISIONS-B8.md` says `create_fresh` refuses whenever `chess.db` exists. That conflicts with the still-active D-126 recovery path.

## Evidence

- Brian confirmed all F-A04..F-A08 Option A recommendations on 2026-11-30; F-A07 says `Store::create_fresh(options)` refuses if `chess.db` exists and moves traces, backups, and related leftovers to a unique `missing-<date>/`.
- D-126, decided by Brian on 2026-11-22, says an empty or schemaless `chess.db` beside data traces is refused by `Store::open` with `Missing`, and `create_fresh` is offered.
- The Store SDD Addendum M note 14 proposed `StoreExists` for every existing database. Addendum M note 23 / D-127 proposed an exception for an empty database, but architecture §11.4.21 labels D-127 as the architect's reading “for his confirmation”; it is not recorded as Brian's decision. D-136 separately says `create_fresh` is confirmed apart from D-127.
- With the latest explicit F-A07 answer applied literally, the D-126 path reaches `CreateFreshStore` and receives `StoreExists` without moving the traces. The App SDD describes that result as an internal error. This leaves the recovery flow inconsistent.
- Evidence files: `docs/architecture.md` D-126/D-127/D-136/D-137; `docs/design/SDD-chess-store.md` 3.9.1 notes 14 and 23; `docs/design/SDD-chess-app.md` F-A07 and NF-4 notes; `.pm/PHASE3-HUMAN-DECISIONS-B8.md`.

## Options

| Option | Rule | Consequence |
|---|---|---|
| **A — Keep the latest literal F-A07 ruling** | `create_fresh` refuses any existing `chess.db`, including an empty one. Reconcile D-126 and the app recovery behavior through a controlled change so this state has a safe, explicit user path. | Preserves the just-confirmed F-A07 rule. Requires defining a different Store-owned operation or a revised recovery path; code work and baseline impact are larger and currently unknown. |
| **B — Confirm D-127's empty-database exception** | `create_fresh` may use an existing empty `chess.db` to complete first launch; it refuses a schema-bearing or unreadable database. Keep D-126's recovery offer. | Preserves the D-126/DAT-5 recovery flow and matches the app SDD, but changes the literal “refuse if `chess.db` exists” wording in the latest F-A07 package. |
| **C — Defer the fresh-start path** | Leave F-A07 implementation and the missing-store `CreateFreshStore` path blocked until a later controlled decision. | Avoids making an inconsistent change now; DAT-5 recovery remains incomplete and App A cannot close. |

## Recommendation

**Recommend B**, with medium confidence. It is the only current rule that makes D-126's `Missing` plus `CreateFreshStore` recovery sequence usable without changing the store ownership boundary or weakening DAT-5. Because it differs from the literal F-A07 Option A answer Brian just gave, the PM will not apply B without Brian's explicit confirmation.

## What happens next

- On **A**, raise a CR that reconciles D-126 and the app recovery behavior while keeping `chess.db` untouched; the architect must specify and review the Store-owned recovery mechanism before implementation.
- On **B**, record D-127 as Brian-confirmed, update the Store/App SDD and Decision Log under change control, then propose the bounded Store implementation and independent review tasks under a new baseline.
- On **C**, keep FIND-APP-A-002 open and leave only the dependent recovery work blocked. Independent Part A work continues.

No implementation or SDD edits for this conflict have been made. App A's independent work remains in progress under `chess-a0r.3.12`.
