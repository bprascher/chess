//! DD-APP-18: pure conversion between domain facts and the store journal format.

use std::str::FromStr;

use chess_domain::{
    ClockValues, DropCause, EndReason, Fact, GameResult, GameSetup, Matchup, Mode, MoveCheck,
    Outcome, PlayerId, PlayerKind, ReplayItem, Seat, Stamp, StartPosition, SuspendCause,
    VoidReason, WallMs,
};
use chess_rules::{Fen, Move, Side};
use chess_store::journal::format as jf;
use chess_store::journal::format::{JournalRecord, Payload};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CodecError {
    #[error("journal record is invalid for the domain: {0}")]
    Invalid(String),
    #[error("a move record requires post-state SAN and FEN")]
    MissingMoveCheck,
    #[error("record is not a {0} fact")]
    WrongFact(&'static str),
}

/// Supplemental data not carried by `Fact` but required by the journal format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordCtx {
    pub stamp: Stamp,
    pub move_check: Option<MoveCheck>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartFields {
    pub rated: bool,
    pub self_play: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinalizeInputs {
    pub ended_at: i64,
    pub eco: Option<String>,
    pub opening_name: Option<String>,
    pub analysis_used: bool,
    pub content_hash: String,
    pub white_time_used_ms: u64,
    pub black_time_used_ms: u64,
    pub total_active_ms: u64,
}

/// Convert a fact that is self-contained (or whose extra data is in `RecordCtx`).
/// Start and terminal facts use their dedicated assemblers below.
pub fn fact_to_record(fact: &Fact, ctx: &RecordCtx) -> Result<JournalRecord, CodecError> {
    let payload = match fact {
        Fact::Start { .. } => {
            return Err(CodecError::Invalid("Start requires assemble_start".into()));
        }
        Fact::Move {
            ply,
            mv,
            think_ms,
            clocks_after,
            ..
        } => {
            let check = ctx
                .move_check
                .as_ref()
                .ok_or(CodecError::MissingMoveCheck)?;
            let (white_ms, black_ms) = clock_pair(*clocks_after);
            Payload::Move(jf::MovePayload {
                ply: *ply,
                uci: mv.to_uci(),
                think_ms: think_ms.unwrap_or(0),
                white_ms,
                black_ms,
                san: check.san.clone(),
                fen_after: check.fen_after.clone(),
            })
        }
        Fact::Takeback { to_ply } => Payload::Takeback(jf::TakebackPayload { to_ply: *to_ply }),
        Fact::Clock { clocks, running } => {
            let (white_ms, black_ms) = clock_pair(*clocks);
            Payload::Clock(jf::ClockPayload {
                white_ms,
                black_ms,
                running_side: running.map(side_out),
            })
        }
        Fact::DrawOffer { by } => Payload::DrawOffer(jf::DrawByPayload { by: side_out(*by) }),
        Fact::DrawDeclined { by } => Payload::DrawDeclined(jf::DrawByPayload { by: side_out(*by) }),
        Fact::DrawDropped { by, cause } => Payload::DrawDropped(jf::DrawDroppedPayload {
            by: side_out(*by),
            cause: match cause {
                DropCause::EngineFailure => jf::DropCause::EngineFailure,
                DropCause::Suspend => jf::DropCause::Suspend,
            },
        }),
        Fact::Suspend { cause } => Payload::Suspend(jf::SuspendPayload {
            cause: match cause {
                SuspendCause::Detach => jf::SuspendCause::Detach,
                SuspendCause::Shutdown => jf::SuspendCause::Shutdown,
                SuspendCause::Recovered => jf::SuspendCause::Recovered,
            },
        }),
        Fact::Pause => Payload::Pause,
        Fact::PlayResume => Payload::Resume,
        Fact::SuspendResume => Payload::SuspendResume,
        Fact::Ended { .. } => {
            return Err(CodecError::Invalid(
                "Ended requires assemble_game_end".into(),
            ));
        }
        Fact::Aborted => {
            return Err(CodecError::Invalid(
                "Aborted requires assemble_abort".into(),
            ));
        }
        Fact::Voided { .. } => {
            return Err(CodecError::Invalid(
                "Voided requires assemble_voided".into(),
            ));
        }
    };
    Ok(JournalRecord {
        seq: 0,
        wall_ms: ctx.stamp.wall.0,
        payload,
    })
}

pub fn assemble_start(
    setup: &GameSetup,
    started_at: WallMs,
    fields: StartFields,
) -> Result<JournalRecord, CodecError> {
    let clock_spec = setup
        .clock
        .map(|clock| {
            jf::ClockText::parse(&clock.to_spec_text()).ok_or_else(|| {
                CodecError::Invalid("domain clock was rejected by journal format".into())
            })
        })
        .transpose()?;
    Ok(JournalRecord {
        seq: 0,
        wall_ms: started_at.0,
        payload: Payload::Start(jf::StartPayload {
            game: jf::UuidText(setup.game_id.as_uuid()),
            white: jf::UuidText(setup.white.player.as_uuid()),
            black: jf::UuidText(setup.black.player.as_uuid()),
            white_kind: seat_kind(setup.white.kind),
            black_kind: seat_kind(setup.black.kind),
            matchup: setup.matchup.as_str().to_owned(),
            mode: setup.mode.as_str().to_owned(),
            custom_start: setup.start.is_custom(),
            start_fen: setup.start.fen().map(|fen| fen.as_str().to_owned()),
            clock_spec,
            rated: fields.rated,
            self_play: fields.self_play,
        }),
    })
}

pub fn assemble_game_end(
    outcome: Outcome,
    inputs: FinalizeInputs,
) -> Result<JournalRecord, CodecError> {
    let reason = match outcome.reason {
        EndReason::Checkmate => jf::EndReason::Checkmate,
        EndReason::Stalemate => jf::EndReason::Stalemate,
        EndReason::InsufficientMaterial => jf::EndReason::InsufficientMaterial,
        EndReason::ThreefoldRepetition => jf::EndReason::ThreefoldRepetition,
        EndReason::FiftyMoveRule => jf::EndReason::FiftyMoveRule,
        EndReason::TimeForfeit => jf::EndReason::TimeForfeit,
        EndReason::TimeoutOpponentCannotMate => jf::EndReason::TimeoutOpponentCannotMate,
        EndReason::Resignation => jf::EndReason::Resignation,
        EndReason::DrawAgreed => jf::EndReason::DrawAgreed,
        EndReason::Aborted | EndReason::VoidedByReset | EndReason::VoidedUnreadable => {
            return Err(CodecError::Invalid(
                "non-GameEnd reason passed to assemble_game_end".into(),
            ));
        }
    };
    Ok(JournalRecord {
        seq: 0,
        wall_ms: inputs.ended_at,
        payload: Payload::GameEnd(jf::GameEndPayload {
            result: outcome.result.as_str().to_owned(),
            reason,
            ended_at: inputs.ended_at,
            eco: inputs.eco,
            opening_name: inputs.opening_name,
            analysis_used: inputs.analysis_used,
            content_hash: inputs.content_hash,
            white_time_used_ms: inputs.white_time_used_ms,
            black_time_used_ms: inputs.black_time_used_ms,
            total_active_ms: inputs.total_active_ms,
        }),
    })
}

pub fn assemble_abort(ended_at: i64, content_hash: String) -> JournalRecord {
    JournalRecord {
        seq: 0,
        wall_ms: ended_at,
        payload: Payload::Abort(jf::AbortPayload {
            ended_at,
            content_hash,
        }),
    }
}

pub fn assemble_voided(
    fact: &Fact,
    content_hash: String,
    ended_at: i64,
) -> Result<JournalRecord, CodecError> {
    let Fact::Voided {
        reason,
        reset_player,
    } = fact
    else {
        return Err(CodecError::WrongFact("Voided"));
    };
    Ok(JournalRecord {
        seq: 0,
        wall_ms: ended_at,
        payload: Payload::Voided(jf::VoidedPayload {
            reason: match reason {
                VoidReason::Reset => jf::VoidReason::Reset,
                VoidReason::Unreadable => jf::VoidReason::Unreadable,
            },
            reset_player: reset_player.map(|id| jf::UuidText(id.as_uuid())),
            content_hash,
            ended_at,
        }),
    })
}

pub fn record_to_fact(record: &JournalRecord) -> Result<Fact, CodecError> {
    let wall = WallMs(record.wall_ms);
    let fact = match &record.payload {
        Payload::Start(p) => {
            let mode = Mode::from_str(&p.mode).map_err(invalid)?;
            let matchup = Matchup::from_str(&p.matchup).map_err(invalid)?;
            let white = Seat {
                player: PlayerId::from_uuid(p.white.0),
                kind: player_kind(p.white_kind),
            };
            let black = Seat {
                player: PlayerId::from_uuid(p.black.0),
                kind: player_kind(p.black_kind),
            };
            let start = match &p.start_fen {
                None => StartPosition::Standard,
                Some(text) => StartPosition::from_fen(Fen::parse(text).map_err(invalid)?),
            };
            let clock = p
                .clock_spec
                .as_ref()
                .map(|text| chess_domain::ClockSpec::from_spec_text(text.as_str()).map_err(invalid))
                .transpose()?;
            Fact::Start {
                setup: GameSetup {
                    game_id: chess_domain::GameId::from_uuid(p.game.0),
                    matchup,
                    mode,
                    white,
                    black,
                    start,
                    clock,
                },
                started_at: wall,
            }
        }
        Payload::Move(p) => Fact::Move {
            ply: p.ply,
            mv: Move::from_uci(&p.uci).map_err(invalid)?,
            think_ms: Some(p.think_ms),
            clocks_after: clock_values(p.white_ms, p.black_ms)?,
            played_at: wall,
        },
        Payload::Takeback(p) => Fact::Takeback { to_ply: p.to_ply },
        Payload::Clock(p) => Fact::Clock {
            clocks: clock_values(p.white_ms, p.black_ms)?,
            running: p.running_side.map(side_in),
        },
        Payload::DrawOffer(p) => Fact::DrawOffer { by: side_in(p.by) },
        Payload::DrawDeclined(p) => Fact::DrawDeclined { by: side_in(p.by) },
        Payload::DrawDropped(p) => Fact::DrawDropped {
            by: side_in(p.by),
            cause: match p.cause {
                jf::DropCause::EngineFailure => DropCause::EngineFailure,
                jf::DropCause::Suspend => DropCause::Suspend,
            },
        },
        Payload::Pause => Fact::Pause,
        Payload::Resume => Fact::PlayResume,
        Payload::Suspend(p) => Fact::Suspend {
            cause: match p.cause {
                jf::SuspendCause::Detach => SuspendCause::Detach,
                jf::SuspendCause::Shutdown => SuspendCause::Shutdown,
                jf::SuspendCause::Recovered => SuspendCause::Recovered,
            },
        },
        Payload::SuspendResume => Fact::SuspendResume,
        Payload::GameEnd(p) => Fact::Ended {
            outcome: Outcome {
                result: GameResult::from_str(&p.result).map_err(invalid)?,
                reason: EndReason::from_journal_code(p.reason.as_str()).map_err(invalid)?,
            },
        },
        Payload::Abort(_) => Fact::Aborted,
        Payload::Voided(p) => Fact::Voided {
            reason: match p.reason {
                jf::VoidReason::Reset => VoidReason::Reset,
                jf::VoidReason::Unreadable => VoidReason::Unreadable,
            },
            reset_player: p.reset_player.map(|id| PlayerId::from_uuid(id.0)),
        },
    };
    Ok(fact)
}

pub fn record_to_replay_item(record: &JournalRecord) -> Result<ReplayItem, CodecError> {
    let fact = record_to_fact(record)?;
    let check = match &record.payload {
        Payload::Move(p) => Some(MoveCheck {
            san: p.san.clone(),
            fen_after: p.fen_after.clone(),
        }),
        _ => None,
    };
    Ok(ReplayItem { fact, check })
}

fn clock_pair(value: Option<ClockValues>) -> (Option<u64>, Option<u64>) {
    value.map_or((None, None), |c| (Some(c.white_ms), Some(c.black_ms)))
}
fn clock_values(white: Option<u64>, black: Option<u64>) -> Result<Option<ClockValues>, CodecError> {
    match (white, black) {
        (None, None) => Ok(None),
        (Some(white_ms), Some(black_ms)) => Ok(Some(ClockValues { white_ms, black_ms })),
        _ => Err(CodecError::Invalid("clock pair is partially null".into())),
    }
}
fn side_out(side: Side) -> jf::Side {
    match side {
        Side::White => jf::Side::White,
        Side::Black => jf::Side::Black,
    }
}
fn side_in(side: jf::Side) -> Side {
    match side {
        jf::Side::White => Side::White,
        jf::Side::Black => Side::Black,
    }
}
fn seat_kind(kind: PlayerKind) -> jf::SeatKind {
    match kind {
        PlayerKind::Human => jf::SeatKind::Human,
        PlayerKind::Computer => jf::SeatKind::Computer,
    }
}
fn player_kind(kind: jf::SeatKind) -> PlayerKind {
    match kind {
        jf::SeatKind::Human => PlayerKind::Human,
        jf::SeatKind::Computer => PlayerKind::Computer,
    }
}
fn invalid(error: impl std::fmt::Display) -> CodecError {
    CodecError::Invalid(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chess_domain::{ClockSpec, GameId, MonoMs, Stamp};
    use std::collections::BTreeSet;

    #[test]
    fn facts_keep_one_record_kind_and_move_replay_check() {
        let ctx = RecordCtx {
            stamp: Stamp {
                mono: MonoMs(5),
                wall: WallMs(42),
            },
            move_check: Some(MoveCheck {
                san: "e4".into(),
                fen_after: "post-fen".into(),
            }),
        };
        let facts = [
            (Fact::Takeback { to_ply: 0 }, jf::Kind::Takeback),
            (
                Fact::Clock {
                    clocks: None,
                    running: None,
                },
                jf::Kind::Clock,
            ),
            (Fact::DrawOffer { by: Side::White }, jf::Kind::DrawOffer),
            (
                Fact::DrawDeclined { by: Side::Black },
                jf::Kind::DrawDeclined,
            ),
            (
                Fact::DrawDropped {
                    by: Side::Black,
                    cause: DropCause::Suspend,
                },
                jf::Kind::DrawDropped,
            ),
            (
                Fact::Suspend {
                    cause: SuspendCause::Recovered,
                },
                jf::Kind::Suspend,
            ),
            (Fact::Pause, jf::Kind::Pause),
            (Fact::PlayResume, jf::Kind::Resume),
            (Fact::SuspendResume, jf::Kind::SuspendResume),
        ];
        for (fact, kind) in facts {
            let record = fact_to_record(&fact, &ctx).unwrap();
            assert_eq!(record.kind(), kind);
            assert_eq!(record_to_fact(&record).unwrap(), fact);
        }
        for cause in [DropCause::EngineFailure, DropCause::Suspend] {
            let fact = Fact::DrawDropped {
                by: Side::White,
                cause,
            };
            assert_eq!(
                record_to_fact(&fact_to_record(&fact, &ctx).unwrap()).unwrap(),
                fact
            );
        }
        for cause in [
            SuspendCause::Detach,
            SuspendCause::Shutdown,
            SuspendCause::Recovered,
        ] {
            let fact = Fact::Suspend { cause };
            assert_eq!(
                record_to_fact(&fact_to_record(&fact, &ctx).unwrap()).unwrap(),
                fact
            );
        }
        let timed = Fact::Clock {
            clocks: Some(ClockValues {
                white_ms: 1200,
                black_ms: 900,
            }),
            running: Some(Side::Black),
        };
        assert_eq!(
            record_to_fact(&fact_to_record(&timed, &ctx).unwrap()).unwrap(),
            timed
        );
        let move_fact = Fact::Move {
            ply: 0,
            mv: Move::from_uci("e2e4").unwrap(),
            think_ms: Some(0),
            clocks_after: None,
            played_at: WallMs(42),
        };
        let record = fact_to_record(&move_fact, &ctx).unwrap();
        assert_eq!(record.kind(), jf::Kind::Move);
        let replay = record_to_replay_item(&record).unwrap();
        assert_eq!(replay.fact, move_fact);
        assert_eq!(replay.check, ctx.move_check);

        let no_check_ctx = RecordCtx {
            move_check: None,
            ..ctx
        };
        assert_eq!(
            fact_to_record(&move_fact, &no_check_ctx),
            Err(CodecError::MissingMoveCheck)
        );
        assert!(fact_to_record(&Fact::Aborted, &no_check_ctx).is_err());
        assert!(assemble_voided(&Fact::Pause, String::new(), 1).is_err());
    }

    #[test]
    fn ut_app_16_round_trips_every_fact_variant_supported_by_current_context() {
        let white = PlayerId::from_uuid(uuid::Uuid::from_u128(201));
        let black = PlayerId::from_uuid(uuid::Uuid::from_u128(202));
        let make_setup = |game, clock| GameSetup {
            game_id: GameId::from_uuid(uuid::Uuid::from_u128(game)),
            matchup: Matchup::HumanHuman,
            mode: Mode::Strict,
            white: Seat {
                player: white,
                kind: PlayerKind::Human,
            },
            black: Seat {
                player: black,
                kind: PlayerKind::Human,
            },
            start: StartPosition::Standard,
            clock,
        };
        let outcome = Outcome {
            result: GameResult::WhiteWins,
            reason: EndReason::Checkmate,
        };
        let facts = vec![
            Fact::Start {
                setup: make_setup(203, None),
                started_at: WallMs(1_700_000_000_101),
            },
            Fact::Start {
                setup: make_setup(204, Some(ClockSpec::from_seconds(300, 2).unwrap())),
                started_at: WallMs(1_700_000_000_102),
            },
            Fact::Move {
                ply: 0,
                mv: Move::from_uci("e2e4").unwrap(),
                think_ms: Some(17),
                clocks_after: None,
                played_at: WallMs(1_700_000_000_103),
            },
            Fact::Move {
                ply: 2,
                mv: Move::from_uci("g1f3").unwrap(),
                think_ms: Some(0),
                clocks_after: Some(ClockValues {
                    white_ms: 287_000,
                    black_ms: 291_000,
                }),
                played_at: WallMs(1_700_000_000_104),
            },
            Fact::Takeback { to_ply: 2 },
            Fact::Clock {
                clocks: None,
                running: None,
            },
            Fact::Clock {
                clocks: Some(ClockValues {
                    white_ms: 120_000,
                    black_ms: 90_000,
                }),
                running: Some(Side::Black),
            },
            Fact::DrawOffer { by: Side::White },
            Fact::DrawDeclined { by: Side::Black },
            Fact::DrawDropped {
                by: Side::White,
                cause: DropCause::EngineFailure,
            },
            Fact::DrawDropped {
                by: Side::Black,
                cause: DropCause::Suspend,
            },
            Fact::Suspend {
                cause: SuspendCause::Detach,
            },
            Fact::Suspend {
                cause: SuspendCause::Shutdown,
            },
            Fact::Suspend {
                cause: SuspendCause::Recovered,
            },
            Fact::Pause,
            Fact::PlayResume,
            Fact::SuspendResume,
            Fact::Ended {
                outcome: outcome.clone(),
            },
            Fact::Aborted,
            Fact::Voided {
                reason: VoidReason::Reset,
                reset_player: Some(white),
            },
            Fact::Voided {
                reason: VoidReason::Unreadable,
                reset_player: None,
            },
        ];

        for fact in facts {
            // Start and terminal records require external assembler inputs. The Move context
            // carries the post-state check; its stamp is derived from the fact-owned time.
            let wall = match &fact {
                Fact::Start { started_at, .. } => *started_at,
                Fact::Move { played_at, .. } => *played_at,
                _ => WallMs(1_700_000_000_999),
            };
            let ctx = RecordCtx {
                stamp: Stamp {
                    mono: MonoMs(5),
                    wall,
                },
                move_check: Some(MoveCheck {
                    san: "e4".into(),
                    fen_after: "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1".into(),
                }),
            };
            let record = match &fact {
                Fact::Start { setup, started_at } => assemble_start(
                    setup,
                    *started_at,
                    StartFields {
                        rated: true,
                        self_play: false,
                    },
                )
                .unwrap(),
                Fact::Ended { outcome } => assemble_game_end(
                    outcome.clone(),
                    FinalizeInputs {
                        ended_at: wall.0,
                        eco: Some("C20".into()),
                        opening_name: Some("King's Pawn".into()),
                        analysis_used: true,
                        content_hash: "sha256:v1:ut-app-16".into(),
                        white_time_used_ms: 1_000,
                        black_time_used_ms: 2_000,
                        total_active_ms: 3_000,
                    },
                )
                .unwrap(),
                Fact::Aborted => assemble_abort(wall.0, "sha256:v1:abort".into()),
                Fact::Voided { .. } => {
                    assemble_voided(&fact, "sha256:v1:void".into(), wall.0).unwrap()
                }
                _ => fact_to_record(&fact, &ctx).unwrap(),
            };

            assert_eq!(
                record_to_fact(&record).unwrap(),
                fact,
                "UT-APP-16 round trip for {}",
                fact.journal_kind()
            );
            assert_eq!(
                record.wall_ms,
                wall.0,
                "record timestamp for {}",
                fact.journal_kind()
            );
            let replay = record_to_replay_item(&record).unwrap();
            assert_eq!(replay.fact, fact);
            if matches!(fact, Fact::Move { .. }) {
                assert_eq!(replay.check, ctx.move_check);
                assert_eq!(record.kind(), jf::Kind::Move);
            } else {
                assert_eq!(replay.check, None, "non-Move facts have no MoveCheck");
            }
        }

        let pause = fact_to_record(
            &Fact::Pause,
            &RecordCtx {
                stamp: Stamp {
                    mono: MonoMs(0),
                    wall: WallMs(1),
                },
                move_check: None,
            },
        )
        .unwrap();
        let play_resume = fact_to_record(
            &Fact::PlayResume,
            &RecordCtx {
                stamp: Stamp {
                    mono: MonoMs(0),
                    wall: WallMs(1),
                },
                move_check: None,
            },
        )
        .unwrap();
        let suspend_resume = fact_to_record(
            &Fact::SuspendResume,
            &RecordCtx {
                stamp: Stamp {
                    mono: MonoMs(0),
                    wall: WallMs(1),
                },
                move_check: None,
            },
        )
        .unwrap();
        assert_eq!(pause.kind(), jf::Kind::Pause);
        assert_eq!(play_resume.kind(), jf::Kind::Resume);
        assert_eq!(suspend_resume.kind(), jf::Kind::SuspendResume);
        assert_ne!(play_resume.kind(), suspend_resume.kind());
    }

    #[test]
    fn ut_app_16_move_without_think_time_is_a_known_non_round_tripping_counterexample() {
        // Finding chess-a0r.3.12.23: the SDD's strict equality property has no result for
        // `think_ms: None` because the journal format stores an integer and the codec
        // canonicalizes None to zero. This records the exact current result without deciding
        // whether the contract or representation should change.
        let fact = Fact::Move {
            ply: 0,
            mv: Move::from_uci("e2e4").unwrap(),
            think_ms: None,
            clocks_after: None,
            played_at: WallMs(42),
        };
        let ctx = RecordCtx {
            stamp: Stamp {
                mono: MonoMs(0),
                wall: WallMs(42),
            },
            move_check: Some(MoveCheck {
                san: "e4".into(),
                fen_after: "post-state-fen".into(),
            }),
        };
        let record = fact_to_record(&fact, &ctx).unwrap();
        let decoded = record_to_fact(&record).unwrap();
        assert!(matches!(record.payload, Payload::Move(payload) if payload.think_ms == 0));
        assert!(matches!(
            decoded,
            Fact::Move {
                think_ms: Some(0),
                ..
            }
        ));
        assert_ne!(decoded, fact);
    }

    #[test]
    fn assemblers_preserve_supplemental_record_data() {
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(1));
        let white = PlayerId::from_uuid(uuid::Uuid::from_u128(2));
        let black = PlayerId::from_uuid(uuid::Uuid::from_u128(3));
        let setup = GameSetup {
            game_id,
            matchup: Matchup::HumanComputer,
            mode: Mode::Strict,
            white: Seat {
                player: white,
                kind: PlayerKind::Human,
            },
            black: Seat {
                player: black,
                kind: PlayerKind::Computer,
            },
            start: StartPosition::Standard,
            clock: Some(ClockSpec::from_seconds(300, 2).unwrap()),
        };
        let start = assemble_start(
            &setup,
            WallMs(123),
            StartFields {
                rated: true,
                self_play: false,
            },
        )
        .unwrap();
        let Payload::Start(start_payload) = &start.payload else {
            panic!("Start assembler kind")
        };
        assert_eq!(start.wall_ms, 123);
        assert_eq!(start_payload.start_fen, None);
        assert_eq!(
            record_to_fact(&start).unwrap(),
            Fact::Start {
                setup,
                started_at: WallMs(123)
            }
        );

        let finalize_inputs = FinalizeInputs {
            ended_at: 456,
            eco: Some("C20".into()),
            opening_name: Some("King's Pawn".into()),
            analysis_used: true,
            content_hash: "sha256:v1:hash".into(),
            white_time_used_ms: 100,
            black_time_used_ms: 200,
            total_active_ms: 300,
        };
        let end = assemble_game_end(
            Outcome {
                result: GameResult::WhiteWins,
                reason: EndReason::Checkmate,
            },
            finalize_inputs.clone(),
        )
        .unwrap();
        let Payload::GameEnd(payload) = &end.payload else {
            panic!("GameEnd assembler kind")
        };
        assert_eq!(
            (
                payload.ended_at,
                payload.eco.as_deref(),
                payload.opening_name.as_deref(),
                payload.analysis_used,
                payload.content_hash.as_str(),
                payload.white_time_used_ms,
                payload.black_time_used_ms,
                payload.total_active_ms
            ),
            (
                finalize_inputs.ended_at,
                finalize_inputs.eco.as_deref(),
                finalize_inputs.opening_name.as_deref(),
                finalize_inputs.analysis_used,
                finalize_inputs.content_hash.as_str(),
                finalize_inputs.white_time_used_ms,
                finalize_inputs.black_time_used_ms,
                finalize_inputs.total_active_ms
            )
        );
        assert_eq!(
            record_to_fact(&end).unwrap(),
            Fact::Ended {
                outcome: Outcome {
                    result: GameResult::WhiteWins,
                    reason: EndReason::Checkmate
                }
            }
        );

        let void_fact = Fact::Voided {
            reason: VoidReason::Reset,
            reset_player: Some(white),
        };
        let voided = assemble_voided(&void_fact, "sha256:v1:void".into(), 789).unwrap();
        let Payload::Voided(payload) = &voided.payload else {
            panic!("Voided assembler kind")
        };
        assert_eq!(payload.ended_at, 789);
        assert_eq!(payload.content_hash, "sha256:v1:void");
        assert_eq!(record_to_fact(&voided).unwrap(), void_fact);
        let abort = assemble_abort(321, "sha256:v1:abort".into());
        let Payload::Abort(payload) = &abort.payload else {
            panic!("Abort assembler kind")
        };
        assert_eq!((abort.wall_ms, payload.ended_at), (321, 321));
        assert_eq!(payload.content_hash, "sha256:v1:abort");
        assert_eq!(record_to_fact(&abort).unwrap(), Fact::Aborted);
    }

    #[test]
    fn payload_field_names_match_the_sdd_record_kind_table() {
        let ctx = RecordCtx {
            stamp: Stamp {
                mono: MonoMs(7),
                wall: WallMs(42),
            },
            move_check: Some(MoveCheck {
                san: "e4".into(),
                fen_after: "post-fen".into(),
            }),
        };
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(101));
        let white = PlayerId::from_uuid(uuid::Uuid::from_u128(102));
        let black = PlayerId::from_uuid(uuid::Uuid::from_u128(103));
        let setup = GameSetup {
            game_id,
            matchup: Matchup::HumanComputer,
            mode: Mode::Strict,
            white: Seat {
                player: white,
                kind: PlayerKind::Human,
            },
            black: Seat {
                player: black,
                kind: PlayerKind::Computer,
            },
            start: StartPosition::Standard,
            clock: None,
        };
        let move_fact = Fact::Move {
            ply: 0,
            mv: Move::from_uci("e2e4").expect("valid UCI move"),
            think_ms: Some(12),
            clocks_after: None,
            played_at: WallMs(42),
        };
        let records = vec![
            (
                assemble_start(
                    &setup,
                    WallMs(42),
                    StartFields {
                        rated: true,
                        self_play: false,
                    },
                )
                .expect("assemble Start"),
                &[
                    "game",
                    "white",
                    "black",
                    "white_kind",
                    "black_kind",
                    "matchup",
                    "mode",
                    "custom_start",
                    "start_fen",
                    "clock_spec",
                    "rated",
                    "self_play",
                ][..],
            ),
            (
                fact_to_record(&move_fact, &ctx).expect("assemble Move"),
                &[
                    "ply",
                    "uci",
                    "think_ms",
                    "white_ms",
                    "black_ms",
                    "san",
                    "fen_after",
                ][..],
            ),
            (
                fact_to_record(&Fact::Takeback { to_ply: 0 }, &ctx).unwrap(),
                &["to_ply"][..],
            ),
            (
                fact_to_record(
                    &Fact::Clock {
                        clocks: None,
                        running: None,
                    },
                    &ctx,
                )
                .unwrap(),
                &["white_ms", "black_ms", "running_side"][..],
            ),
            (
                fact_to_record(&Fact::DrawOffer { by: Side::White }, &ctx).unwrap(),
                &["by"][..],
            ),
            (
                fact_to_record(&Fact::DrawDeclined { by: Side::Black }, &ctx).unwrap(),
                &["by"][..],
            ),
            (
                fact_to_record(
                    &Fact::DrawDropped {
                        by: Side::Black,
                        cause: DropCause::Suspend,
                    },
                    &ctx,
                )
                .unwrap(),
                &["by", "cause"][..],
            ),
            (
                fact_to_record(
                    &Fact::Suspend {
                        cause: SuspendCause::Shutdown,
                    },
                    &ctx,
                )
                .unwrap(),
                &["cause"][..],
            ),
            (fact_to_record(&Fact::Pause, &ctx).unwrap(), &[][..]),
            (fact_to_record(&Fact::PlayResume, &ctx).unwrap(), &[][..]),
            (fact_to_record(&Fact::SuspendResume, &ctx).unwrap(), &[][..]),
            (
                assemble_game_end(
                    Outcome {
                        result: GameResult::WhiteWins,
                        reason: EndReason::Checkmate,
                    },
                    FinalizeInputs {
                        ended_at: 99,
                        eco: Some("C20".into()),
                        opening_name: Some("opening".into()),
                        analysis_used: true,
                        content_hash: "sha256:v1:test".into(),
                        white_time_used_ms: 10,
                        black_time_used_ms: 20,
                        total_active_ms: 30,
                    },
                )
                .unwrap(),
                &[
                    "result",
                    "reason",
                    "ended_at",
                    "eco",
                    "opening_name",
                    "analysis_used",
                    "content_hash",
                    "white_time_used_ms",
                    "black_time_used_ms",
                    "total_active_ms",
                ][..],
            ),
            (
                assemble_abort(99, "sha256:v1:test".into()),
                &["ended_at", "content_hash"][..],
            ),
            (
                assemble_voided(
                    &Fact::Voided {
                        reason: VoidReason::Reset,
                        reset_player: Some(white),
                    },
                    "sha256:v1:test".into(),
                    99,
                )
                .unwrap(),
                &["reason", "reset_player", "content_hash", "ended_at"][..],
            ),
        ];

        for (record, expected_fields) in records {
            let actual_fields = payload_field_names(&record.payload);
            assert_eq!(
                actual_fields,
                expected_fields
                    .iter()
                    .map(|field| (*field).to_owned())
                    .collect::<BTreeSet<_>>(),
                "payload fields for {:?}",
                record.kind()
            );
        }

        let start = assemble_start(
            &setup,
            WallMs(42),
            StartFields {
                rated: true,
                self_play: false,
            },
        )
        .unwrap();
        let start_json = String::from_utf8(start.payload.to_json().unwrap()).unwrap();
        assert!(start_json.contains("\"start_fen\":null"));
        assert!(!start_json.contains("started_at"));
        assert_eq!(start.wall_ms, 42);
    }

    #[test]
    fn game_end_reason_codes_map_one_to_one_to_domain_termination() {
        let cases = [
            (EndReason::Checkmate, jf::EndReason::Checkmate, "checkmate"),
            (EndReason::Stalemate, jf::EndReason::Stalemate, "stalemate"),
            (
                EndReason::InsufficientMaterial,
                jf::EndReason::InsufficientMaterial,
                "insufficient material",
            ),
            (
                EndReason::ThreefoldRepetition,
                jf::EndReason::ThreefoldRepetition,
                "threefold repetition",
            ),
            (
                EndReason::FiftyMoveRule,
                jf::EndReason::FiftyMoveRule,
                "fifty-move rule",
            ),
            (
                EndReason::TimeForfeit,
                jf::EndReason::TimeForfeit,
                "time forfeit",
            ),
            (
                EndReason::TimeoutOpponentCannotMate,
                jf::EndReason::TimeoutOpponentCannotMate,
                "time forfeit, opponent cannot mate",
            ),
            (
                EndReason::Resignation,
                jf::EndReason::Resignation,
                "resignation",
            ),
            (
                EndReason::DrawAgreed,
                jf::EndReason::DrawAgreed,
                "draw agreed",
            ),
        ];
        for (domain_reason, record_reason, termination) in cases {
            let record = assemble_game_end(
                Outcome {
                    result: GameResult::WhiteWins,
                    reason: domain_reason,
                },
                FinalizeInputs {
                    ended_at: 99,
                    eco: None,
                    opening_name: None,
                    analysis_used: false,
                    content_hash: "hash".into(),
                    white_time_used_ms: 0,
                    black_time_used_ms: 0,
                    total_active_ms: 0,
                },
            )
            .unwrap();
            let Payload::GameEnd(payload) = &record.payload else {
                panic!("GameEnd assembler kind")
            };
            assert_eq!(payload.reason, record_reason);
            assert_eq!(
                record_to_fact(&record).unwrap(),
                Fact::Ended {
                    outcome: Outcome {
                        result: GameResult::WhiteWins,
                        reason: domain_reason
                    }
                }
            );
            assert_eq!(domain_reason.termination_text(), termination);
            assert_eq!(
                EndReason::from_termination_text(termination).unwrap(),
                domain_reason
            );
        }
    }

    #[test]
    fn record_to_fact_rejects_partially_null_clock_pairs() {
        let half_clock = |payload| JournalRecord {
            seq: 1,
            wall_ms: 42,
            payload,
        };
        for record in [
            half_clock(Payload::Clock(jf::ClockPayload {
                white_ms: Some(1),
                black_ms: None,
                running_side: None,
            })),
            half_clock(Payload::Move(jf::MovePayload {
                ply: 0,
                uci: "e2e4".into(),
                think_ms: 0,
                white_ms: Some(1),
                black_ms: None,
                san: "e4".into(),
                fen_after: "post-fen".into(),
            })),
        ] {
            assert!(matches!(
                record_to_fact(&record),
                Err(CodecError::Invalid(message))
                    if message == "clock pair is partially null"
            ));
        }
    }

    fn payload_field_names(payload: &Payload) -> BTreeSet<String> {
        let json = String::from_utf8(payload.to_json().expect("serialize fixture payload"))
            .expect("payload JSON is UTF-8");
        let body = json
            .strip_prefix('{')
            .and_then(|text| text.strip_suffix('}'))
            .expect("payload is a JSON object");
        if body.is_empty() {
            return BTreeSet::new();
        }
        body.split(',')
            .map(|field| {
                field
                    .split_once(':')
                    .expect("JSON field has a value")
                    .0
                    .trim_matches('"')
                    .to_owned()
            })
            .collect()
    }
}
