//! ALG-APP-12 centipawn loss and move flags, with the mate-score rule of v1.0.5
//! (`chess-a0r.3.162`).

use chess_engine::Score;
use chess_rules::Side;
use chess_store::EvalFlag;

const INACCURACY_FROM: i32 = 50;
const MISTAKE_FROM: i32 = 100;
const BLUNDER_FROM: i32 = 300;

/// What is stored for one move beside the evaluation of the position after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Assessment {
    /// The mover's loss. Empty whenever a mate score is involved, except for the mating move.
    /// Empty is not zero.
    pub(crate) cp_loss: Option<i32>,
    pub(crate) flag: Option<EvalFlag>,
}

/// Assesses the move `mover` made from a position evaluated `before` to one evaluated `after`.
/// Both scores are from White's point of view (ALG-APP-15). `Mate(0)` means the side to move is
/// mated, so it favours the side that has just moved (SDD 11.9 C1).
pub(crate) fn assess(mover: Side, before: Score, after: Score) -> Assessment {
    match (before, after) {
        (Score::Cp(before), Score::Cp(after)) => {
            let loss = match mover {
                Side::White => before.saturating_sub(after),
                Side::Black => after.saturating_sub(before),
            }
            .max(0);
            Assessment {
                cp_loss: Some(loss),
                flag: flag_for_loss(loss),
            }
        }
        // The move delivering mate.
        (_, Score::Mate(0)) => Assessment {
            cp_loss: Some(0),
            flag: None,
        },
        _ => {
            // `before` is the evaluation after the opponent's move, so a zero there would
            // favour the opponent.
            let had_mate = matches!(before, Score::Mate(value) if favours(mover, value));
            let faced_mate = matches!(before, Score::Mate(value) if !favours(mover, value));
            let keeps_mate = matches!(after, Score::Mate(value) if favours(mover, value));
            let faces_mate = matches!(after, Score::Mate(value) if !favours(mover, value));
            let throws_away = had_mate && !keeps_mate;
            let newly_allows = faces_mate && !faced_mate;
            Assessment {
                cp_loss: None,
                flag: (throws_away || newly_allows).then_some(EvalFlag::Blunder),
            }
        }
    }
}

/// Whether a non-zero White-point-of-view mate value is a mate for `side`. Zero has no sign and
/// is never a mate for the side that is about to move.
fn favours(side: Side, mate: i32) -> bool {
    match side {
        Side::White => mate > 0,
        Side::Black => mate < 0,
    }
}

fn flag_for_loss(loss: i32) -> Option<EvalFlag> {
    if loss >= BLUNDER_FROM {
        Some(EvalFlag::Blunder)
    } else if loss >= MISTAKE_FROM {
        Some(EvalFlag::Mistake)
    } else if loss >= INACCURACY_FROM {
        Some(EvalFlag::Inaccuracy)
    } else {
        None
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use super::{Assessment, assess};
    use chess_engine::Score::{self, Cp, Mate};
    use chess_rules::Side::{self, Black, White};
    use chess_store::EvalFlag::{self, Blunder, Inaccuracy, Mistake};

    #[test]
    fn ut_app_07_centipawn_loss_and_flag_thresholds_for_both_movers() {
        let cases: [(i32, Option<EvalFlag>); 9] = [
            (-40, None),
            (0, None),
            (49, None),
            (50, Some(Inaccuracy)),
            (99, Some(Inaccuracy)),
            (100, Some(Mistake)),
            (299, Some(Mistake)),
            (300, Some(Blunder)),
            (2000, Some(Blunder)),
        ];
        for (drop, flag) in cases {
            let expected = Assessment {
                cp_loss: Some(drop.max(0)),
                flag,
            };
            assert_eq!(assess(White, Cp(20), Cp(20 - drop)), expected, "W {drop}");
            assert_eq!(assess(Black, Cp(20), Cp(20 + drop)), expected, "B {drop}");
        }
        assert_eq!(
            assess(White, Cp(i32::MAX), Cp(i32::MIN)).cp_loss,
            Some(i32::MAX),
            "the difference saturates"
        );
    }

    #[test]
    fn ut_app_51_mate_score_vectors_m1_to_m17() {
        type Vector = (
            &'static str,
            Side,
            Score,
            Score,
            Option<i32>,
            Option<EvalFlag>,
        );
        let vectors: [Vector; 17] = [
            ("M1", White, Mate(3), Mate(2), None, None),
            ("M2", White, Mate(2), Mate(5), None, None),
            ("M3", White, Mate(3), Cp(900), None, Some(Blunder)),
            ("M4", Black, Mate(-3), Cp(0), None, Some(Blunder)),
            ("M5", White, Cp(20), Mate(-4), None, Some(Blunder)),
            ("M6", Black, Cp(-20), Mate(4), None, Some(Blunder)),
            ("M7", White, Mate(2), Mate(-3), None, Some(Blunder)),
            ("M8", White, Mate(-4), Mate(-3), None, None),
            ("M9", Black, Mate(4), Mate(1), None, None),
            ("M10", White, Mate(-4), Cp(-800), None, None),
            ("M11", White, Cp(300), Mate(5), None, None),
            ("M12", White, Mate(1), Mate(0), Some(0), None),
            ("M13", Black, Mate(-1), Mate(0), Some(0), None),
            ("M14", Black, Cp(-500), Mate(0), Some(0), None),
            ("M15", White, Mate(2), Cp(0), None, Some(Blunder)),
            ("M16", Black, Cp(-700), Cp(0), Some(700), Some(Blunder)),
            ("M17", White, Cp(-40), Cp(0), Some(0), None),
        ];
        for (name, mover, before, after, cp_loss, flag) in vectors {
            assert_eq!(
                assess(mover, before, after),
                Assessment { cp_loss, flag },
                "{name}"
            );
        }
    }
}
