# Protocol type implementation evidence — `.204.8`, B34

**Status:** Partial. B34 added the approved `GameTag` schema and root export. The B32/B33 command/query/reply/event catalog remains unimplemented; this task remains open.

## Implemented from fixed SDD shapes

- `ParsedMove { uci, san }` (D-51/D-52).
- `FileRef::{Bytes, Path}` and `ExportedFile { name, media_type, content }`, including `ExportedFileContent::{Bytes, Saved}` (D-49/D-55).
- `Hello { protocol_version }` and the four `MalformedFrameReason` tokens (D-54).
- Serialization/deserialization unit contract test sources are in `crates/chess-app/src/protocol/contract.rs`.
- B34 `GameTag { name: String, value: String }` is app-owned, rejects unknown fields, and is re-exported from the crate root. Its test source checks the exact JSON object and rejects missing or null string members.

The existing `crates/chess-app/src/protocol.rs` private LegalMoves query route remains intact. The new contract types are separated into a child module pending completion of the exact public root export list.

## Verification

| Check | Result |
|---|---|
| `cargo fmt --all` and `cargo fmt --all -- --check` | `[RAN]` passed |
| `git diff --check` | `[RAN]` passed |
| `cargo check --offline -p chess-app` | `[RAN]` exit 101; compilation stopped at the 100-error cap on `dead_code` diagnostics, including the not-yet-connected protocol types. No other diagnostic class appeared. Log: `/private/tmp/b31-protocol-normal-full.log`. |
| `cargo check --offline -p chess-app --features test-support` | `[RAN]` exit 101; compilation stopped at the 100-error cap on `dead_code` diagnostics, including the not-yet-connected protocol types. No other diagnostic class appeared. Log: `/private/tmp/b31-protocol-support-full.log`. |
| `cargo test --offline -p chess-app --features test-support --no-run` | `[RAN]` exit 101; test bodies were not executed. The supported test build reports denied `dead_code` diagnostics only (101 library diagnostics, then 4 library-test diagnostics); no unresolved imports or other error class appeared. Log: `/private/tmp/b31-protocol-test-support-no-run.log`. |
| `cargo test --offline -p chess-app --no-run` | `[RAN]` exit 101; unsupported no-feature test compilation reports unresolved `chess_engine::FakeEngine` imports in `session.rs:969` and `setup.rs:742`; it is not the supported external test API path. Log: `/private/tmp/b31-protocol-test-no-run.log`. |
| `cargo test --offline -p chess-app --features test-support ut_app_13_game_tag_has_required_non_null_string_fields --no-run` | `[RAN]` exit 101; blocked by 91 lib and 4 lib-test denied `dead_code` diagnostics in the existing app crate. The compiler reported no protocol type/import/schema diagnostic. The test body did not execute. |
| Test execution | `[NOT RUN]`; required in `.204.13` after integration. |

The manifest uses the existing workspace-pinned `serde` for the approved protocol serialization contract and `serde_json` as a test-only dependency. No crate or version was added. No lint caps, allow attributes, or broad visibility changes were introduced.

## Remaining implementation gaps

The approved B32/B33/B34 SDD now fixes these shapes, but the current source has not implemented them. Existing implementation gaps include:

1. `GameSnapshot` semantics are stated, but exact player DTO and ply DTO fields/nesting are not specified.
2. `DeleteVariation` payload remains an explicit design choice in the SDD.
3. The one-to-one `Reply` variant rule is stated, but several reply payload fields are not fixed.
4. The exact IFP-APP-06 root export closure for standalone wire helper types used by public command/reply fields (for example `ParsedMove`, `FileRef`, and export-content types) needs reconciliation before publishing those names.
5. The catalog-wide `ProtocolError.details` and error code implementation needs to follow the accepted DD-APP-03 contract.

These are no longer unresolved decisions: the approved exact contract is in SDD §11.11. Implementing it will require the full schema surface and root exports. No test result is claimed as passing.
