//! Wire value types for the approved Part A protocol schemas.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Typed move accepted by the protocol reply contract (D-51, D-52).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParsedMove {
    pub uci: String,
    pub san: String,
}

/// App-owned projection of a canonical PGN header pair (B34, SDD §11.11.3).
///
/// Both fields are required JSON strings. This carries no persistence key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameTag {
    pub name: String,
    pub value: String,
}

/// File input is in-frame bytes or a local path for the in-process CLI only (D-49).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "body", deny_unknown_fields)]
pub enum FileRef {
    Bytes { base64: String },
    Path { path: PathBuf },
}

/// Content returned by PGN/data export (D-55).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "body", deny_unknown_fields)]
pub enum ExportedFileContent {
    Bytes { base64: String },
    Saved { path: PathBuf },
}

/// File returned by `ExportPgn` and `ExportData` (D-55).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportedFile {
    pub name: String,
    pub media_type: String,
    pub content: ExportedFileContent,
}

/// The first transport frame carries the protocol version (IFP-APP-03).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hello {
    pub protocol_version: u32,
}

/// Fixed reason strings for a frame that cannot be decoded (D-54).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MalformedFrameReason {
    BadJson,
    UnknownKind,
    UnknownField,
    BeforeHello,
}

#[cfg(test)]
mod tests {
    use super::{
        ExportedFile, ExportedFileContent, FileRef, GameTag, Hello, MalformedFrameReason,
        ParsedMove,
    };

    #[test]
    fn ut_app_13_parsed_move_serializes_only_uci_and_san() {
        let parsed = ParsedMove {
            uci: "e2e4".to_owned(),
            san: "e4".to_owned(),
        };

        let value = serde_json::to_value(&parsed).expect("serialize protocol move");
        assert_eq!(value, serde_json::json!({"uci":"e2e4", "san":"e4"}));
        assert_eq!(
            serde_json::from_value::<ParsedMove>(value).expect("deserialize protocol move"),
            parsed
        );
    }

    #[test]
    fn ut_app_13_game_tag_has_required_non_null_string_fields() {
        let tag = GameTag {
            name: "Event".to_owned(),
            value: "Club Championship".to_owned(),
        };
        let value = serde_json::to_value(&tag).expect("serialize game tag");
        assert_eq!(
            value,
            serde_json::json!({"name":"Event", "value":"Club Championship"})
        );
        assert_eq!(serde_json::from_value::<GameTag>(value).unwrap(), tag);

        for invalid in [
            serde_json::json!({"value":"x"}),
            serde_json::json!({"name":"Event"}),
            serde_json::json!({"name":null,"value":"x"}),
            serde_json::json!({"name":"Event","value":null}),
        ] {
            assert!(serde_json::from_value::<GameTag>(invalid).is_err());
        }
    }

    #[test]
    fn ut_app_13_hello_has_the_protocol_version_field() {
        let hello = Hello {
            protocol_version: 7,
        };

        let value = serde_json::to_value(hello).expect("serialize hello");
        assert_eq!(value, serde_json::json!({"protocol_version":7}));
    }

    #[test]
    fn ut_app_13_file_reference_and_export_content_use_the_adjacent_tag() {
        let input = FileRef::Bytes {
            base64: "Y2hlc3M=".to_owned(),
        };
        let input_value = serde_json::to_value(&input).expect("serialize file reference");
        assert_eq!(
            input_value,
            serde_json::json!({"kind":"Bytes", "body":{"base64":"Y2hlc3M="}})
        );
        assert_eq!(
            serde_json::from_value::<FileRef>(input_value).expect("deserialize file reference"),
            input
        );

        let export = ExportedFile {
            name: "game.pgn".to_owned(),
            media_type: "application/x-chess-pgn".to_owned(),
            content: ExportedFileContent::Saved {
                path: std::path::PathBuf::from("/tmp/game.pgn"),
            },
        };
        let export_value = serde_json::to_value(&export).expect("serialize export reply");
        assert_eq!(export_value["name"], "game.pgn");
        assert_eq!(export_value["media_type"], "application/x-chess-pgn");
        assert_eq!(export_value["content"]["kind"], "Saved");
        assert_eq!(export_value["content"]["body"]["path"], "/tmp/game.pgn");
    }

    #[test]
    fn ut_app_13_malformed_frame_reasons_match_the_wire_tokens() {
        let cases = [
            (MalformedFrameReason::BadJson, "bad_json"),
            (MalformedFrameReason::UnknownKind, "unknown_kind"),
            (MalformedFrameReason::UnknownField, "unknown_field"),
            (MalformedFrameReason::BeforeHello, "before_hello"),
        ];

        for (reason, token) in cases {
            assert_eq!(serde_json::to_value(reason).unwrap(), token);
            assert_eq!(
                serde_json::from_value::<MalformedFrameReason>(serde_json::json!(token))
                    .expect("deserialize malformed frame reason"),
                reason
            );
        }
    }
}
