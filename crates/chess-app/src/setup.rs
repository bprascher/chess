//! DD-APP-08: validate and durably reserve a new game before session creation.

use std::sync::Arc;

use chess_domain::{
    Denied, GameId, GameSetup, PlayerAction, PlayerContext, Policy, SetupError, SetupField,
    SetupReason, Stamp, TimeSource,
};
use chess_store::journal::JournalWriter;
use chess_store::{Entity, GameRecord, JournalError, NewGame, PlayerRecord, Store, StoreError};
use thiserror::Error;

use crate::journal_codec::{self, StartFields};

#[derive(Debug, Error)]
pub enum GameSetupError {
    #[error(transparent)]
    Invalid(#[from] SetupError),
    #[error("player is not allowed as a game side")]
    PlayerDenied {
        player: chess_domain::PlayerId,
        denied: Denied,
    },
    #[error("a game UUID cannot be reused with a different setup")]
    GameIdReused,
    #[error("an unfinished game already holds the requested slot")]
    UnfinishedGameExists {
        game_id: GameId,
        mode: chess_domain::Mode,
        player_id: chess_domain::PlayerId,
    },
    #[error(transparent)]
    Journal(#[from] JournalError),
    #[error(transparent)]
    Codec(#[from] journal_codec::CodecError),
    #[error(transparent)]
    Store(#[from] StoreError),
}

#[derive(Debug)]
pub enum StartOutcome {
    /// The UUID already names this exact setup; the registry should route to resume.
    Existing(GameRecord),
    /// The Store row and durable Start record exist; the registry must still create the actor
    /// before the caller acknowledges start.
    Prepared(PreparedStart),
}

#[derive(Debug)]
pub struct PreparedStart {
    pub record: GameRecord,
    pub setup: GameSetup,
    pub stamp: Stamp,
    pub writer: JournalWriter,
}

pub struct GameSetupService {
    store: Store,
    time: Arc<dyn TimeSource>,
}

impl GameSetupService {
    pub fn new(store: Store, time: Arc<dyn TimeSource>) -> Self {
        Self { store, time }
    }

    /// Validate the supplied identities against current Store rows, atomically reserve slots,
    /// then create and durably append the Start record. The returned PreparedStart is not an
    /// acknowledgement; SessionRegistry must acquire the actor and return only after spawn.
    pub async fn start(
        &self,
        setup: GameSetup,
        active_player: Option<chess_domain::PlayerId>,
    ) -> Result<StartOutcome, GameSetupError> {
        let white = self.store.get_player(setup.white.player).await?;
        validate_player(&setup, &white, active_player)?;
        let black = if setup.black.player == setup.white.player {
            white.clone()
        } else {
            self.store.get_player(setup.black.player).await?
        };
        validate_player(&setup, &black, active_player)?;
        Policy::check_setup(&setup)?;

        match self.store.get_game(setup.game_id).await {
            Ok(existing) => {
                if same_setup(&existing, &setup) {
                    return Ok(StartOutcome::Existing(existing));
                }
                return Err(GameSetupError::GameIdReused);
            }
            Err(StoreError::NotFound {
                entity: Entity::Game,
                ..
            }) => {}
            Err(error) => return Err(GameSetupError::Store(error)),
        }

        let stamp = self.time.stamp();
        let custom_start = setup.start.is_custom();
        let self_play = setup.is_self_play();
        let rated = !custom_start && !self_play;
        let new_game = NewGame {
            id: setup.game_id,
            white: setup.white.player,
            black: setup.black.player,
            matchup: setup.matchup,
            mode: setup.mode,
            rated,
            start_fen: setup.start.fen().map(|fen| fen.as_str().to_owned()),
            clock: setup.clock,
            started_at: stamp.wall,
        };
        let record = match self.store.start_game(new_game).await {
            Ok(record) => record,
            Err(StoreError::SlotTaken {
                game_id,
                mode,
                player_id,
            }) => {
                return Err(GameSetupError::UnfinishedGameExists {
                    game_id,
                    mode,
                    player_id,
                });
            }
            Err(error) => return Err(GameSetupError::Store(error)),
        };

        let writer = self.store.journal()?.create(&setup.game_id)?;
        let start =
            journal_codec::assemble_start(&setup, stamp.wall, StartFields { rated, self_play })?;
        writer.append(start).await?;
        Ok(StartOutcome::Prepared(PreparedStart {
            record,
            setup,
            stamp,
            writer,
        }))
    }
}

fn validate_player(
    setup: &GameSetup,
    player: &PlayerRecord,
    active_player: Option<chess_domain::PlayerId>,
) -> Result<(), GameSetupError> {
    let seat = if player.id == setup.white.player {
        setup.white
    } else {
        setup.black
    };
    if player.kind != seat.kind {
        return Err(GameSetupError::Invalid(SetupError {
            field: SetupField::Players,
            reason: SetupReason::PlayersWrongKind,
        }));
    }
    Policy::check_player_action(
        PlayerAction::UseAsSide,
        &PlayerContext {
            kind: player.kind,
            active: active_player == Some(player.id),
            archived: player.archived,
        },
    )
    .map_err(|denied| GameSetupError::PlayerDenied {
        player: player.id,
        denied,
    })
}

fn same_setup(existing: &GameRecord, setup: &GameSetup) -> bool {
    let rated = !setup.start.is_custom() && !setup.is_self_play();
    existing.white == Some(setup.white.player)
        && existing.black == Some(setup.black.player)
        && existing.matchup == Some(setup.matchup)
        && existing.mode == Some(setup.mode)
        && existing.rated == rated
        && existing.start_fen.as_deref() == setup.start.fen().map(chess_rules::Fen::as_str)
        && existing.clock == setup.clock
}

#[cfg(test)]
mod tests {
    use super::*;
    use chess_domain::{
        Category, Game, GameState, Matchup, Mode, MonoMs, PlayerId, PlayerKind, Seat,
        StartPosition, WallMs,
    };
    use chess_rules::Move;
    use chess_store::{DataDir, NewComputer, NewPlayer, StoreOptions};
    use std::time::Duration;
    use tempfile::TempDir;

    struct FixedTime(Stamp);

    impl TimeSource for FixedTime {
        fn mono(&self) -> MonoMs {
            self.0.mono
        }

        fn wall(&self) -> WallMs {
            self.0.wall
        }
    }

    async fn fixture() -> (TempDir, Store, Arc<dyn TimeSource>, [PlayerId; 3]) {
        let directory = TempDir::new().expect("temporary data directory");
        let store = Store::open(StoreOptions::new(DataDir::new(directory.path())))
            .await
            .expect("open test Store")
            .store;
        let ids = [1_u128, 2, 3].map(|value| PlayerId::from_uuid(uuid::Uuid::from_u128(value)));
        for (index, id) in ids.iter().enumerate() {
            let ordinal = index + 1;
            let _ = store
                .register_player(NewPlayer {
                    id: *id,
                    name: format!("human-{ordinal}"),
                    start_category: Category::Novice,
                    strict_elo: Category::Novice.baseline(),
                    training_elo: Category::Novice.baseline(),
                    preferences_json: "{}".into(),
                })
                .await
                .expect("register test human");
        }
        let time = Arc::new(FixedTime(Stamp {
            mono: MonoMs(10),
            wall: WallMs(1_700_000_000_000),
        }));
        (directory, store, time, ids)
    }

    fn setup(game: u128, white: PlayerId, black: PlayerId) -> GameSetup {
        GameSetup {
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
            clock: None,
        }
    }

    fn setup_with(
        game: u128,
        matchup: Matchup,
        mode: Mode,
        white: PlayerId,
        white_kind: PlayerKind,
        black: PlayerId,
        black_kind: PlayerKind,
    ) -> GameSetup {
        GameSetup {
            game_id: GameId::from_uuid(uuid::Uuid::from_u128(game)),
            matchup,
            mode,
            white: Seat {
                player: white,
                kind: white_kind,
            },
            black: Seat {
                player: black,
                kind: black_kind,
            },
            start: StartPosition::Standard,
            clock: None,
        }
    }

    async fn register_computers(store: &Store, count: u8) -> Vec<PlayerId> {
        let generated = chess_domain::RosterGen::new(
            chess_domain::RosterSeed::new(456),
            chess_domain::UciEloRange { min: 0, max: 3500 },
        )
        .generate(Category::Novice, 0, count, &|_| false)
        .expect("generate computer fixtures");
        let ids = generated
            .iter()
            .map(|player| PlayerId::from_uuid(player.uuid))
            .collect();
        store
            .insert_computers(generated.iter().map(NewComputer::from).collect())
            .await
            .expect("store computer fixtures");
        ids
    }

    fn assert_no_journal(directory: &TempDir, game: u128) {
        let journal_path = directory
            .path()
            .join("journal")
            .join(format!("{}.jnl", uuid::Uuid::from_u128(game).hyphenated()));
        assert!(
            !journal_path.exists(),
            "rejected game {game} must not create a journal"
        );
    }

    #[tokio::test]
    async fn a_second_game_reports_the_slot_holder_without_starting_a_journal() {
        let (directory, store, time, players) = fixture().await;
        let service = GameSetupService::new(store.clone(), time);
        let first = service
            .start(setup(11, players[0], players[1]), None)
            .await
            .expect("reserve first game");
        let StartOutcome::Prepared(first) = first else {
            panic!("first game must be prepared");
        };
        assert_eq!(first.record.started_at, Some(first.stamp.wall));
        drop(first);

        let error = match service.start(setup(12, players[0], players[2]), None).await {
            Err(error) => error,
            Ok(_) => panic!("same player/mode must keep the first slot"),
        };
        assert!(matches!(
            error,
            GameSetupError::UnfinishedGameExists {
                player_id,
                mode: chess_domain::Mode::Strict,
                ..
            } if player_id == players[0]
        ));
        let journal_path = directory
            .path()
            .join("journal")
            .join(format!("{}.jnl", uuid::Uuid::from_u128(12).hyphenated()));
        assert!(
            !journal_path.exists(),
            "conflicting game must not create a journal"
        );
    }

    #[tokio::test]
    async fn app_slot_mapping_vectors_cover_matchups_modes_and_self_play() {
        let (directory, store, time, humans) = fixture().await;
        let service = GameSetupService::new(store.clone(), time);

        // h-h Strict: both humans hold slots; a conflict reports the first holder in seat order.
        let started = service
            .start(
                setup_with(
                    101,
                    Matchup::HumanHuman,
                    Mode::Strict,
                    humans[0],
                    PlayerKind::Human,
                    humans[1],
                    PlayerKind::Human,
                ),
                None,
            )
            .await
            .expect("start h-h Strict");
        assert!(matches!(started, StartOutcome::Prepared(_)));
        let error = service
            .start(
                setup_with(
                    102,
                    Matchup::HumanHuman,
                    Mode::Strict,
                    humans[0],
                    PlayerKind::Human,
                    humans[2],
                    PlayerKind::Human,
                ),
                None,
            )
            .await
            .expect_err("h-h must reject an occupied human slot");
        assert!(matches!(
            error,
            GameSetupError::UnfinishedGameExists {
                game_id,
                mode: Mode::Strict,
                player_id,
            } if game_id.as_uuid() == uuid::Uuid::from_u128(101) && player_id == humans[0]
        ));
        assert_no_journal(&directory, 102);

        // h-h self-play occupies one slot, and is mapped back through the same app error.
        let self_play = service
            .start(
                setup_with(
                    103,
                    Matchup::HumanHuman,
                    Mode::Strict,
                    humans[2],
                    PlayerKind::Human,
                    humans[2],
                    PlayerKind::Human,
                ),
                None,
            )
            .await
            .expect("start h-h self-play");
        assert!(matches!(self_play, StartOutcome::Prepared(_)));
        let error = service
            .start(
                setup_with(
                    104,
                    Matchup::HumanHuman,
                    Mode::Strict,
                    humans[2],
                    PlayerKind::Human,
                    humans[1],
                    PlayerKind::Human,
                ),
                None,
            )
            .await
            .expect_err("h-h self-play must reserve the human slot");
        assert!(matches!(
            error,
            GameSetupError::UnfinishedGameExists {
                game_id,
                mode: Mode::Strict,
                player_id,
            } if game_id.as_uuid() == uuid::Uuid::from_u128(103) && player_id == humans[2]
        ));
        assert_no_journal(&directory, 104);

        // Use an independent Store so each matchup vector starts with no unrelated occupied slots.
        let (directory, store, time, humans) = fixture().await;
        let computers = register_computers(&store, 3).await;
        let service = GameSetupService::new(store.clone(), time);

        // h-c Training and Strict reserve only the human. Reusing the computer succeeds;
        // reusing the human is mapped to UnfinishedGameExists with no journal side effect.
        for (first_game, second_game, rejected_game, mode) in [
            (105, 106, 107, Mode::Training),
            (108, 109, 110, Mode::Strict),
        ] {
            let training_or_strict = |game, human, computer| {
                setup_with(
                    game,
                    Matchup::HumanComputer,
                    mode,
                    human,
                    PlayerKind::Human,
                    computer,
                    PlayerKind::Computer,
                )
            };
            let first = service
                .start(
                    training_or_strict(first_game, humans[0], computers[0]),
                    None,
                )
                .await
                .expect("start h-c game");
            assert!(matches!(first, StartOutcome::Prepared(_)));
            let reused_computer = service
                .start(
                    training_or_strict(second_game, humans[1], computers[0]),
                    None,
                )
                .await
                .expect("h-c must not reserve or check the computer slot");
            assert!(matches!(reused_computer, StartOutcome::Prepared(_)));
            let error = service
                .start(
                    training_or_strict(rejected_game, humans[0], computers[1]),
                    None,
                )
                .await
                .expect_err("h-c must reject an occupied human slot");
            assert!(matches!(
                error,
                GameSetupError::UnfinishedGameExists {
                    game_id,
                    mode: error_mode,
                    player_id,
                    ..
                } if game_id.as_uuid() == uuid::Uuid::from_u128(first_game)
                    && error_mode == mode
                    && player_id == humans[0]
            ));
            assert_no_journal(&directory, rejected_game);
        }

        // Use an independent Store for the c-c vectors as well.
        let (directory, store, time, _humans) = fixture().await;
        let computers = register_computers(&store, 3).await;
        let service = GameSetupService::new(store.clone(), time);

        // c-c Strict reserves both computers and self-play uses one slot.
        let cc = |game, white, black| {
            setup_with(
                game,
                Matchup::ComputerComputer,
                Mode::Strict,
                white,
                PlayerKind::Computer,
                black,
                PlayerKind::Computer,
            )
        };
        let started = service
            .start(cc(111, computers[0], computers[1]), None)
            .await
            .expect("start c-c Strict");
        assert!(matches!(started, StartOutcome::Prepared(_)));
        let error = service
            .start(cc(112, computers[0], computers[2]), None)
            .await
            .expect_err("c-c must reject an occupied computer slot");
        assert!(matches!(
            error,
            GameSetupError::UnfinishedGameExists {
                game_id,
                mode: Mode::Strict,
                player_id,
            } if game_id.as_uuid() == uuid::Uuid::from_u128(111)
                && player_id == computers[0]
        ));
        assert_no_journal(&directory, 112);

        let self_play = service
            .start(cc(113, computers[2], computers[2]), None)
            .await
            .expect("start c-c self-play");
        assert!(matches!(self_play, StartOutcome::Prepared(_)));
        let error = service
            .start(cc(114, computers[2], computers[1]), None)
            .await
            .expect_err("c-c self-play must reserve the computer slot");
        assert!(matches!(
            error,
            GameSetupError::UnfinishedGameExists {
                game_id,
                mode: Mode::Strict,
                player_id,
            } if game_id.as_uuid() == uuid::Uuid::from_u128(113)
                && player_id == computers[2]
        ));
        assert_no_journal(&directory, 114);
    }

    #[tokio::test]
    async fn resume_converts_an_interrupted_journal_to_suspend_then_resume() {
        let (_directory, store, time, players) = fixture().await;
        let service = GameSetupService::new(store.clone(), time.clone());
        let started = service
            .start(setup(21, players[0], players[1]), None)
            .await
            .expect("reserve game");
        let StartOutcome::Prepared(started) = started else {
            panic!("game must be newly prepared");
        };
        drop(started);

        let resumed = crate::resume::resume_game(
            &store,
            GameId::from_uuid(uuid::Uuid::from_u128(21)),
            time.as_ref(),
        )
        .await
        .expect("recover interrupted game");

        let crate::resume::ResumePlan::Active(session) = resumed else {
            panic!("non-terminal interrupted game must resume");
        };
        assert_eq!(session.game.state(), GameState::AwaitingMove);
        assert_eq!(session.recovered.records.len(), 1);
    }

    #[tokio::test]
    async fn session_actor_persists_a_human_move_before_reply() {
        let (_directory, store, time, players) = fixture().await;
        let service = GameSetupService::new(store.clone(), time.clone());
        let started = service
            .start(setup(31, players[0], players[1]), None)
            .await
            .expect("reserve game");
        let StartOutcome::Prepared(prepared) = started else {
            panic!("game must be newly prepared");
        };
        let registry = crate::session::SessionRegistry::new(store.clone(), time);
        let session = registry
            .create_session(prepared)
            .expect("spawn session actor");

        let context = crate::gateway::GameContextProvider::context(
            &registry,
            GameId::from_uuid(uuid::Uuid::from_u128(31)),
        )
        .await
        .expect("gateway reads live session context");
        assert_eq!(context.state, GameState::AwaitingMove);
        assert_eq!(context.turn, chess_rules::Side::White);
        assert_eq!(context.white_kind, PlayerKind::Human);

        let view = session
            .make_move(Move::from_uci("e2e4").expect("legal test move"), 0)
            .await
            .expect("durable move acknowledgement");

        assert_eq!(view.ply, 1);
        let context = crate::gateway::GameContextProvider::context(
            &registry,
            GameId::from_uuid(uuid::Uuid::from_u128(31)),
        )
        .await
        .expect("gateway sees committed live game state");
        assert_eq!(context.turn, chess_rules::Side::Black);
        store
            .sync_backlog(Duration::from_secs(1))
            .await
            .expect("wait for journal applier");
        let stored = store
            .game_moves(GameId::from_uuid(uuid::Uuid::from_u128(31)))
            .await
            .expect("read applied move");
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].uci, "e2e4");
    }

    #[tokio::test]
    async fn terminal_checkmate_appends_and_finalizes_before_acknowledging() {
        let (directory, store, time, players) = fixture().await;
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(41));
        let service = GameSetupService::new(store.clone(), time.clone());
        let started = service
            .start(setup(41, players[0], players[1]), None)
            .await
            .expect("reserve game");
        let StartOutcome::Prepared(prepared) = started else {
            panic!("game must be newly prepared");
        };
        let registry = crate::session::SessionRegistry::new(store.clone(), time);
        let session = registry
            .create_session(prepared)
            .expect("spawn session actor");
        session
            .make_move(Move::from_uci("f2f3").expect("legal move"), 0)
            .await
            .expect("white move");
        session
            .make_move(Move::from_uci("e7e5").expect("legal move"), 1)
            .await
            .expect("black move");
        session
            .make_move(Move::from_uci("g2g4").expect("legal move"), 2)
            .await
            .expect("white move");
        let view = session
            .make_move(Move::from_uci("d8h4").expect("legal mate"), 3)
            .await
            .expect("terminal move is finalized before acknowledgement");

        assert_eq!(view.state, GameState::Completed);
        let game = store.get_game(game_id).await.expect("final game row");
        assert_eq!(game.status, chess_domain::GameStatus::Completed);
        assert_eq!(game.result, Some(chess_domain::GameResult::BlackWins));
        assert!(!game.analysis_used);
        assert_eq!(game.termination.as_deref(), Some("checkmate"));
        assert!(
            game.content_hash
                .as_deref()
                .is_some_and(|hash| hash.starts_with("sha256:v1:") && hash.len() == 74)
        );
        let file_name = format!("{}.jnl", game_id.as_uuid().hyphenated());
        assert!(
            directory
                .path()
                .join("journal/done")
                .join(&file_name)
                .exists()
        );
        assert!(!directory.path().join("journal").join(file_name).exists());
    }

    #[tokio::test]
    async fn stale_training_snapshot_cannot_grant_analysis_after_terminalization() {
        struct TerminalizingContext {
            session: crate::session::SessionHandle,
            stale: chess_domain::GameContext,
        }

        impl crate::gateway::GameContextProvider for TerminalizingContext {
            async fn context(
                &self,
                _game_id: GameId,
            ) -> Result<chess_domain::GameContext, crate::gateway::ContextError> {
                self.session
                    .resign(chess_rules::Side::White, true)
                    .await
                    .map_err(|_| crate::gateway::ContextError::Unavailable)?;
                Ok(self.stale)
            }
        }

        impl crate::gateway::LiveGameProvider for TerminalizingContext {
            fn live_game(&self, _game_id: GameId) -> Option<Game> {
                None
            }
        }

        let (directory, store, time, players) = fixture().await;
        let computer = register_computers(&store, 1).await[0];
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(44));
        let service = GameSetupService::new(store.clone(), time.clone());
        let started = service
            .start(
                setup_with(
                    44,
                    Matchup::HumanComputer,
                    Mode::Training,
                    players[0],
                    PlayerKind::Human,
                    computer,
                    PlayerKind::Computer,
                ),
                None,
            )
            .await
            .expect("reserve training game");
        let StartOutcome::Prepared(prepared) = started else {
            panic!("game must be newly prepared");
        };
        let registry = Arc::new(crate::session::SessionRegistry::new(store.clone(), time));
        let session = registry
            .create_session(prepared)
            .expect("spawn training session");
        let stale = crate::gateway::GameContextProvider::context(&*registry, game_id)
            .await
            .expect("capture pre-terminal context");
        assert_eq!(stale.state, GameState::AwaitingMove);
        let provider = TerminalizingContext { session, stale };
        let engine = chess_engine::FakeEngine::first_legal();
        let gateway =
            crate::gateway::EngineGateway::new(engine.clone(), provider, Arc::clone(&registry));
        let request = chess_engine::SearchRequest::new(
            chess_engine::SearchPosition::Moves {
                start: None,
                moves: Vec::new(),
            },
            chess_engine::SearchLimits::new(Duration::from_millis(10), None, None)
                .expect("valid search limits"),
        );

        let result = gateway
            .request(
                crate::gateway::EnginePurpose::LiveAnalysis { game_id },
                request,
            )
            .await;

        assert!(matches!(
            result,
            Err(crate::gateway::GatewayError::Session(
                crate::session::SessionError::Closed
            ))
        ));
        assert_eq!(engine.search_count(), 0);
        assert_eq!(
            gateway.audit()[0].decision,
            crate::gateway::AuditDecision::Denied("analysis_latch_unavailable")
        );
        let row = store.get_game(game_id).await.expect("terminal Store row");
        assert_eq!(row.status, chess_domain::GameStatus::Completed);
        assert!(!row.analysis_used);

        let store_id = DataDir::new(directory.path())
            .read_store_id()
            .expect("read store identity")
            .expect("store identity exists")
            .store_uuid;
        let journal = directory
            .path()
            .join("journal/done")
            .join(format!("{}.jnl", game_id.as_uuid().hyphenated()));
        let scan = chess_store::journal::scan_file(&journal, game_id.as_uuid(), store_id)
            .expect("scan terminal journal");
        let Some(chess_store::journal::JournalRecord {
            payload: chess_store::journal::Payload::GameEnd(end),
            ..
        }) = scan.records.last()
        else {
            panic!("terminal journal must end in GameEnd");
        };
        assert!(!end.analysis_used);

        let repeated = <crate::session::SessionRegistry as crate::gateway::AnalysisUsedSink>::mark_analysis_used(
            &*registry,
            game_id,
            chess_domain::Action::LiveAnalysis,
        )
        .await;
        assert!(matches!(
            repeated,
            Err(crate::gateway::GatewayError::Session(
                crate::session::SessionError::Closed
            ))
        ));
    }

    #[tokio::test]
    async fn repeated_training_grants_are_actor_ordered_and_terminal_end_keeps_latch() {
        let (directory, store, time, players) = fixture().await;
        let computer = register_computers(&store, 1).await[0];
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(45));
        let service = GameSetupService::new(store.clone(), time.clone());
        let started = service
            .start(
                setup_with(
                    45,
                    Matchup::HumanComputer,
                    Mode::Training,
                    players[0],
                    PlayerKind::Human,
                    computer,
                    PlayerKind::Computer,
                ),
                None,
            )
            .await
            .expect("reserve training game");
        let StartOutcome::Prepared(prepared) = started else {
            panic!("game must be newly prepared");
        };
        let registry = crate::session::SessionRegistry::new(store.clone(), time);
        let session = registry
            .create_session(prepared)
            .expect("spawn training session");

        let grant = |action| {
            <crate::session::SessionRegistry as crate::gateway::AnalysisUsedSink>::mark_analysis_used(
                &registry, game_id, action,
            )
        };
        assert!(
            grant(chess_domain::Action::WhatIf)
                .await
                .expect("first actor grant")
        );
        assert!(
            !grant(chess_domain::Action::LiveAnalysis)
                .await
                .expect("repeated grant still traverses actor")
        );
        assert!(
            store
                .get_game(game_id)
                .await
                .expect("read latched row")
                .analysis_used
        );

        session
            .resign(chess_rules::Side::White, true)
            .await
            .expect("terminalize after grant");
        let late = grant(chess_domain::Action::WhatIf).await;
        assert!(matches!(
            late,
            Err(crate::gateway::GatewayError::Session(
                crate::session::SessionError::Closed
            ))
        ));

        let row = store.get_game(game_id).await.expect("terminal Store row");
        assert_eq!(row.status, chess_domain::GameStatus::Completed);
        assert!(row.analysis_used);
        let store_id = DataDir::new(directory.path())
            .read_store_id()
            .expect("read store identity")
            .expect("store identity exists")
            .store_uuid;
        let journal = directory
            .path()
            .join("journal/done")
            .join(format!("{}.jnl", game_id.as_uuid().hyphenated()));
        let scan = chess_store::journal::scan_file(&journal, game_id.as_uuid(), store_id)
            .expect("scan terminal journal");
        let Some(chess_store::journal::JournalRecord {
            payload: chess_store::journal::Payload::GameEnd(end),
            ..
        }) = scan.records.last()
        else {
            panic!("terminal journal must end in GameEnd");
        };
        assert!(end.analysis_used);
    }

    #[tokio::test]
    async fn computer_game_abort_requires_confirmation_and_uses_abort_store_path() {
        let (_directory, store, time, _) = fixture().await;
        let range = chess_domain::UciEloRange { min: 0, max: 3500 };
        let generated = chess_domain::RosterGen::new(chess_domain::RosterSeed::new(123), range)
            .generate(Category::Novice, 0, 1, &|_| false)
            .expect("generate computer fixture");
        let computer = chess_domain::PlayerId::from_uuid(generated[0].uuid);
        store
            .insert_computers(vec![chess_store::NewComputer::from(&generated[0])])
            .await
            .expect("store computer fixture");
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(42));
        let setup = GameSetup {
            game_id,
            matchup: Matchup::ComputerComputer,
            mode: Mode::Strict,
            white: Seat {
                player: computer,
                kind: PlayerKind::Computer,
            },
            black: Seat {
                player: computer,
                kind: PlayerKind::Computer,
            },
            start: StartPosition::Standard,
            clock: None,
        };
        let service = GameSetupService::new(store.clone(), time.clone());
        let started = service
            .start(setup, None)
            .await
            .expect("reserve computer game");
        let StartOutcome::Prepared(prepared) = started else {
            panic!("game must be newly prepared");
        };
        let registry = crate::session::SessionRegistry::new(store.clone(), time);
        let session = registry
            .create_session(prepared)
            .expect("spawn session actor");

        assert!(matches!(
            session.abort(false).await,
            Err(crate::session::SessionError::ConfirmationRequired)
        ));
        session.abort(true).await.expect("confirmed abort");

        let game = store.get_game(game_id).await.expect("aborted game row");
        assert_eq!(game.status, chess_domain::GameStatus::Aborted);
        assert_eq!(game.termination.as_deref(), Some("aborted"));
        assert!(
            game.content_hash
                .as_deref()
                .is_some_and(|hash| hash.starts_with("sha256:v1:") && hash.len() == 74)
        );
    }

    #[tokio::test]
    async fn human_resignation_uses_game_end_finalization() {
        let (_directory, store, time, players) = fixture().await;
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(43));
        let service = GameSetupService::new(store.clone(), time.clone());
        let started = service
            .start(setup(43, players[0], players[1]), None)
            .await
            .expect("reserve game");
        let StartOutcome::Prepared(prepared) = started else {
            panic!("game must be newly prepared");
        };
        let registry = crate::session::SessionRegistry::new(store.clone(), time);
        let session = registry
            .create_session(prepared)
            .expect("spawn session actor");

        assert!(matches!(
            session.resign(chess_rules::Side::White, false).await,
            Err(crate::session::SessionError::ConfirmationRequired)
        ));
        session
            .resign(chess_rules::Side::White, true)
            .await
            .expect("confirmed resignation");

        let game = store.get_game(game_id).await.expect("resigned game row");
        assert_eq!(game.status, chess_domain::GameStatus::Completed);
        assert_eq!(game.result, Some(chess_domain::GameResult::BlackWins));
        assert_eq!(game.termination.as_deref(), Some("resignation"));
    }

    #[tokio::test]
    async fn terminal_replay_appends_game_end_and_finalizes_using_last_move_time() {
        let (directory, store, time, players) = fixture().await;
        let game_id = GameId::from_uuid(uuid::Uuid::from_u128(51));
        let setup_value = setup(51, players[0], players[1]);
        let service = GameSetupService::new(store.clone(), time.clone());
        let started = service
            .start(setup_value.clone(), None)
            .await
            .expect("reserve game");
        let StartOutcome::Prepared(prepared) = started else {
            panic!("game must be newly prepared");
        };
        let writer = prepared.writer;
        let mut game = Game::new(setup_value, prepared.stamp)
            .expect("valid setup")
            .game;
        let stamp = prepared.stamp;

        for (expected_ply, uci) in [(0, "f2f3"), (1, "e7e5"), (2, "g2g4")] {
            let step = game
                .decide(
                    chess_domain::GameCommand::Move {
                        mv: Move::from_uci(uci).expect("legal move"),
                        expected_ply,
                        actor: chess_domain::Actor::Human,
                    },
                    stamp,
                )
                .expect("play nonterminal move");
            let mut records = Vec::new();
            for fact in step.facts.iter() {
                let check = match fact {
                    chess_domain::Fact::Move { ply, .. } => step
                        .game
                        .plies()
                        .iter()
                        .find(|row| row.ply == *ply)
                        .map(|row| chess_domain::MoveCheck {
                            san: row.san.clone(),
                            fen_after: row.fen_after.clone(),
                        }),
                    _ => None,
                };
                let record = crate::journal_codec::fact_to_record(
                    fact,
                    &crate::journal_codec::RecordCtx {
                        stamp,
                        move_check: check,
                    },
                )
                .expect("encode nonterminal fact");
                let seq = writer.append(record.clone()).await.expect("append move");
                let mut record = record;
                record.seq = seq;
                records.push(record);
            }
            store
                .apply_records(game_id, records)
                .await
                .expect("apply nonterminal move");
            game = step.game;
        }

        let terminal = game
            .decide(
                chess_domain::GameCommand::Move {
                    mv: Move::from_uci("d8h4").expect("legal mate"),
                    expected_ply: 3,
                    actor: chess_domain::Actor::Human,
                },
                stamp,
            )
            .expect("terminal move");
        assert_eq!(
            terminal.ended,
            Some(chess_domain::Outcome {
                result: chess_domain::GameResult::BlackWins,
                reason: chess_domain::EndReason::Checkmate,
            })
        );
        let move_fact = terminal
            .facts
            .iter()
            .find(|fact| matches!(fact, chess_domain::Fact::Move { .. }))
            .expect("terminal step includes its Move fact");
        let check = terminal
            .game
            .plies()
            .last()
            .map(|row| chess_domain::MoveCheck {
                san: row.san.clone(),
                fen_after: row.fen_after.clone(),
            });
        let record = crate::journal_codec::fact_to_record(
            move_fact,
            &crate::journal_codec::RecordCtx {
                stamp,
                move_check: check,
            },
        )
        .expect("encode terminal Move only");
        let seq = writer
            .append(record.clone())
            .await
            .expect("append terminal Move");
        let mut record = record;
        record.seq = seq;
        store
            .apply_records(game_id, vec![record])
            .await
            .expect("apply terminal Move without GameEnd");
        store
            .set_analysis_used(game_id)
            .await
            .expect("persist analysis latch before replay finalization");
        drop(writer);

        let resume_time = Arc::new(FixedTime(Stamp {
            mono: MonoMs(20),
            wall: WallMs(stamp.wall.0 + 5_000),
        }));
        let registry = crate::session::SessionRegistry::new(store.clone(), resume_time);
        assert!(matches!(
            registry.resume(game_id).await,
            Err(crate::session::SessionRegistryError::GameFinalized)
        ));

        let game = store.get_game(game_id).await.expect("finalized replay row");
        assert_eq!(game.status, chess_domain::GameStatus::Completed);
        assert!(game.analysis_used);
        assert_eq!(game.ended_at, Some(stamp.wall));
        let file_name = format!("{}.jnl", game_id.as_uuid().hyphenated());
        assert!(
            directory
                .path()
                .join("journal/done")
                .join(file_name)
                .exists()
        );
    }
}
