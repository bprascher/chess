//! DD-APP-09 recovery preparation using the Store-owned `open_for_resume` operation.

use chess_domain::{
    Game, GameCommand, GameError, GameId, GameState, ReplayError, SuspendCause, TimeSource,
};
use chess_store::journal::{JournalWriter, Recovered, ResumeError};
use chess_store::{ApplyOutcome, JournalError, Store, StoreError};
use thiserror::Error;

use crate::journal_codec::{self, CodecError, RecordCtx};

#[derive(Debug, Error)]
pub enum ResumeAppError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Resume(#[from] ResumeError),
    #[error(transparent)]
    Journal(#[from] JournalError),
    #[error(transparent)]
    Codec(#[from] CodecError),
    #[error(transparent)]
    Domain(#[from] GameError),
    #[error("the journal facts could not rebuild a game: {0}")]
    Replay(ReplayError),
    #[error("an active game has no writable journal")]
    NoWritableJournal,
}

pub enum ResumePlan {
    Active(ResumedGame),
    /// The game position is terminal without a GameEnd fact; SessionRegistry must append and
    /// finalize it before exposing the session to a caller.
    Terminal {
        game: Game,
        outcome: chess_domain::Outcome,
        writer: JournalWriter,
        recovered: Recovered,
    },
    /// The Store has already reconciled a final/voided row and there is no writable journal.
    Final(Recovered),
}

pub struct ResumedGame {
    pub game: Game,
    pub writer: JournalWriter,
    pub recovered: Recovered,
}

/// Resume from the Store's authoritative recovery result. A crash-interrupted game is
/// durably suspended and resumed before this function returns; the Store receives those exact
/// new records after they have been appended.
pub async fn resume_game(
    store: &Store,
    game_id: GameId,
    time: &dyn TimeSource,
) -> Result<ResumePlan, ResumeAppError> {
    let journal = store.journal()?;
    let (writer, recovered) = journal.open_for_resume(store, &game_id).await?;
    let items = recovered
        .records
        .iter()
        .map(journal_codec::record_to_replay_item)
        .collect::<Result<Vec<_>, _>>()?;
    let replay = Game::replay(items);
    if let Some(error) = replay.error {
        return Err(ResumeAppError::Replay(error));
    }
    let game = replay
        .game
        .ok_or(ResumeAppError::Replay(ReplayError::NotStarted))?;

    let Some(writer) = writer else {
        return if game.state().is_finished() {
            Ok(ResumePlan::Final(recovered))
        } else {
            Err(ResumeAppError::NoWritableJournal)
        };
    };
    if let Some(outcome) = replay.terminal {
        return Ok(ResumePlan::Terminal {
            game,
            outcome,
            writer,
            recovered,
        });
    }

    let mut game = game;
    if replay.interrupted {
        let stamp = time.stamp();
        let suspend = game.decide(
            GameCommand::Suspend {
                cause: SuspendCause::Recovered,
            },
            stamp,
        )?;
        persist_step(store, game_id, &writer, &suspend, stamp).await?;
        game = suspend.game;
    } else if game.state() != GameState::Suspended {
        // The remaining valid replay states are terminal and were handled above.
        return Err(ResumeAppError::Replay(ReplayError::NotStarted));
    }

    let stamp = time.stamp();
    let resumed = game.decide(GameCommand::SuspendResume, stamp)?;
    persist_step(store, game_id, &writer, &resumed, stamp).await?;
    Ok(ResumePlan::Active(ResumedGame {
        game: resumed.game,
        writer,
        recovered,
    }))
}

async fn persist_step(
    store: &Store,
    game_id: GameId,
    writer: &JournalWriter,
    step: &chess_domain::Step,
    stamp: chess_domain::Stamp,
) -> Result<ApplyOutcome, ResumeAppError> {
    let mut records = Vec::with_capacity(step.facts.len());
    for fact in &step.facts {
        let record = journal_codec::fact_to_record(
            fact,
            &RecordCtx {
                stamp,
                move_check: None,
            },
        )?;
        let seq = writer.append(record.clone()).await?;
        let mut persisted = record;
        persisted.seq = seq;
        records.push(persisted);
    }
    Ok(store.apply_records(game_id, records).await?)
}
