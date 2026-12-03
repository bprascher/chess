//! Part C fixtures: a data directory whose backup is older than its journals (the situation
//! a restore exists for), and builders for journal payloads. Shared by `restore.rs`,
//! `restore_kill.rs`, `rowio.rs` and `campaign.rs`.
#![allow(dead_code, reason = "each test file uses a different subset")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "integration-test helper: aborts a failing fixture"
)]

use std::path::{Path, PathBuf};

use chess_domain::{GameId, PlayerId};
use chess_domain::{Matchup, Mode};
use chess_store::Store;
use chess_store::journal::format::{
    ClockText, EndReason, GameEndPayload, JournalRecord, Payload, SeatKind, StartPayload, UuidText,
    VoidReason, VoidedPayload,
};
use uuid::Uuid;

use super::{block_on, gid, human, new_game, open_in, pid, raw};

pub const HASH: &str = "sha256:v1:aa";

pub fn start(game: u128, white: u128, black: u128) -> Payload {
    Payload::Start(StartPayload {
        game: UuidText(Uuid::from_u128(game)),
        white: UuidText(Uuid::from_u128(white)),
        black: UuidText(Uuid::from_u128(black)),
        white_kind: SeatKind::Human,
        black_kind: SeatKind::Human,
        matchup: "hh".into(),
        mode: "strict".into(),
        custom_start: false,
        start_fen: None,
        clock_spec: ClockText::parse("300+2"),
        rated: true,
        self_play: false,
    })
}

/// Human white against a computer black.
pub fn start_hc(game: u128, white: u128, black: u128) -> Payload {
    match start(game, white, black) {
        Payload::Start(mut s) => {
            s.black_kind = SeatKind::Computer;
            s.matchup = "hc".into();
            Payload::Start(s)
        }
        other => other,
    }
}

pub fn end(ended_at: i64) -> Payload {
    Payload::GameEnd(GameEndPayload {
        result: "1-0".into(),
        reason: EndReason::Checkmate,
        ended_at,
        eco: Some("C20".into()),
        opening_name: Some("King's Pawn".into()),
        analysis_used: false,
        content_hash: HASH.into(),
        white_time_used_ms: 111,
        black_time_used_ms: 222,
        total_active_ms: 333,
    })
}

pub fn voided(ended_at: i64, reset_player: Option<u128>) -> Payload {
    Payload::Voided(VoidedPayload {
        reason: VoidReason::Reset,
        reset_player: reset_player.map(|n| UuidText(Uuid::from_u128(n))),
        content_hash: "sha256:v1:void".into(),
        ended_at,
    })
}

/// Appends `payload` to the writer and returns the record as the journal now holds it.
pub fn append(
    writer: &chess_store::journal::JournalWriter,
    wall_ms: i64,
    payload: Payload,
) -> JournalRecord {
    let seq = super::append(writer, wall_ms, payload.clone()).unwrap();
    JournalRecord {
        seq,
        wall_ms,
        payload,
    }
}

/// `VACUUM INTO` a backup of the live database under `backups/`.
pub fn take_backup(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join("backups").join(name);
    raw(dir)
        .execute("VACUUM INTO ?1", [path.to_str().unwrap()])
        .unwrap();
    path
}

/// A store with four humans, two games and a **backup that is older than the journals**:
/// - game 50 (players 1 and 2, strict): `Start` and move 0 are in the database and the backup;
///   moves 1 and 2 are only in `journal/<uuid>.jnl`.
/// - game 51 (players 3 and 4, strict): `Start` and move 0 are in the database and the backup;
///   move 1 and the `GameEnd` (1-0, `ended_at` 9 000 000) are only in `journal/done/<uuid>.jnl`.
///
/// The store is closed; the directory is ready for a restore from the returned backup.
pub fn build_world(dir: &Path) -> PathBuf {
    let opened = open_in(dir);
    let store: Store = opened.store;
    for (n, name) in [(1, "Ann"), (2, "Bob"), (3, "Cy"), (4, "Di")] {
        block_on(store.register_player(human(n, name))).unwrap();
    }
    for (game, white, black) in [(50, 1, 2), (51, 3, 4)] {
        block_on(store.start_game(new_game(
            game,
            pid(white),
            pid(black),
            Matchup::HumanHuman,
            Mode::Strict,
        )))
        .unwrap();
    }
    let journal = store.journal().unwrap();
    let w50 = journal.create(&gid(50)).unwrap();
    let w51 = journal.create(&gid(51)).unwrap();
    for (writer, game, white, black) in [(&w50, 50, 1, 2), (&w51, 51, 3, 4)] {
        let records = vec![
            append(writer, 10_000, start(game, white, black)),
            append(writer, 10_001, super::jb::mv(0)),
        ];
        block_on(store.apply_records(gid(game), records)).unwrap();
    }
    let backup = take_backup(dir, "chess-00000000000000000001.db");
    append(&w50, 10_002, super::jb::mv(1));
    append(&w50, 10_003, super::jb::mv(2));
    append(&w51, 10_002, super::jb::mv(1));
    append(&w51, 10_003, end(9_000_000));
    w51.close_final().unwrap();
    drop(w50);
    block_on(store.deregister_process()).unwrap();
    drop(store);
    backup
}

pub fn journal_file(dir: &Path, game: u128) -> PathBuf {
    dir.join("journal")
        .join(format!("{}.jnl", Uuid::from_u128(game).hyphenated()))
}

pub fn done_file(dir: &Path, game: u128) -> PathBuf {
    dir.join("journal/done")
        .join(format!("{}.jnl", Uuid::from_u128(game).hyphenated()))
}

pub fn unrestored_file(dir: &Path, game: u128) -> PathBuf {
    dir.join("journal/unrestored")
        .join(format!("{}.jnl", Uuid::from_u128(game).hyphenated()))
}

pub fn game_id(n: u128) -> GameId {
    gid(n)
}

pub fn player_id(n: u128) -> PlayerId {
    pid(n)
}

/// Snapshot of what must not change when a restore fails before the swap.
pub fn untouched(dir: &Path) -> Untouched {
    Untouched {
        db: std::fs::read(dir.join("chess.db")).unwrap(),
        wal: std::fs::read(dir.join("chess.db-wal")).unwrap_or_default(),
        // A read-only open of a WAL database may add empty `-wal` and `-shm` files; they carry
        // no data and are compared by content (`wal`), not by name.
        names: dir_names(dir)
            .into_iter()
            .filter(|n| n != "chess.db-wal" && n != "chess.db-shm")
            .collect(),
        live_journal: std::fs::read(journal_file(dir, 50)).unwrap(),
        done_journal: std::fs::read(done_file(dir, 51)).unwrap(),
    }
}

#[derive(PartialEq, Eq)]
pub struct Untouched {
    pub db: Vec<u8>,
    pub wal: Vec<u8>,
    pub names: Vec<String>,
    pub live_journal: Vec<u8>,
    pub done_journal: Vec<u8>,
}

impl std::fmt::Debug for Untouched {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "db {} bytes, wal {} bytes, names {:?}, journals {}/{} bytes",
            self.db.len(),
            self.wal.len(),
            self.names,
            self.live_journal.len(),
            self.done_journal.len()
        )
    }
}

/// Sorted names in a directory.
pub fn dir_names(dir: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    out.sort();
    out
}
