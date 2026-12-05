# Atomic first-launch roster (chess-a0r.3.184)

Date: 2026-12-05. Design: SDD-chess-store 7.5, SDD-chess-app 11.10 item 3. Gate: G2, Brian Prascher, relayed (`chess-a0r.3.175`). Independent review: pending.

## Change

- `Store::insert_roster_if_none`: checks for a computer Player and inserts the batch in one `BEGIN IMMEDIATE` transaction. No schema or stored-format change.
- Failpoint `roster.before_commit` (`test-support`), listed in the campaign's not-reached table.
- `ensure_roster` in `chess-app` calls the new method. It keeps the earlier read so a normal start takes no write transaction.
- Tests: UT-ST-094 (two tests in `players.rs`), CT-ST-094 (100 repeats), CT-APP-39 (`core/tests.rs`).

## Results

All `[RAN]` with `--offline`, `--features test-support`, a private target directory.

| Command | Result |
|---|---|
| `cargo test -p chess-store --test players --test fault_injection` | players 29 passed; fault_injection 23 passed; 0 failed |
| `cargo test -p chess-store --test campaign accounted` | 1 passed (2 filtered out) |
| `cargo test -p chess-app --lib core::tests` | 16 passed (90 filtered out), including CT-APP-39 and first launch |
| `cargo fmt --all --check` | clean |
| `cargo clippy -p chess-store --all-targets -- -D warnings` | clean |
| `cargo clippy -p chess-app --all-targets -- -D warnings -A dead_code` | fails on lints in files this change does not touch (`gateway.rs`, `session.rs`); none reported in `core.rs` or `core/tests.rs` |

Without `-A dead_code`, clippy on `chess-app` fails on unused items in files this change does not touch (for example `analysis/flags.rs`) `[RAN]`.

## Not run

The rest of both test suites, the full campaign, a build without `test-support`, UT-APP-52 and UT-APP-53 (not part of this task), and independent review. CT-APP-39 was run once.
