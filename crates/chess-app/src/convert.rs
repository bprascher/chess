//! DD-APP-19: the sole conversion between domain and engine personality types.

use chess_domain::{Personality, PersonalityError, UciEloRange};
use chess_engine::{EloRange, EnginePersonality};

pub(crate) fn personality_to_engine(
    personality: &Personality,
) -> Result<EnginePersonality, PersonalityError> {
    if personality.error_permille > 1000 {
        return Err(PersonalityError::ErrorPermilleOutOfRange);
    }
    Ok(EnginePersonality {
        skill_level: personality.skill_level,
        depth_limit: personality.depth_limit,
        movetime_ms: personality.movetime_ms,
        uci_elo: personality.uci_elo,
        error_rate: f64::from(personality.error_permille) / 1000.0,
        error_multipv: personality.error_multipv,
    })
}

pub(crate) fn uci_range_from_engine(range: EloRange) -> UciEloRange {
    UciEloRange {
        min: range.min,
        max: range.max,
    }
}

#[cfg(test)]
mod tests {
    use super::{personality_to_engine, uci_range_from_engine};
    use chess_domain::{Personality, PersonalityError};
    use chess_engine::{EloRange, PINNED_UCI_ELO_RANGE};

    #[test]
    fn all_valid_permille_values_convert_to_exact_error_rates() {
        for permille in 0..=1000 {
            let personality = Personality {
                skill_level: 7,
                depth_limit: 9,
                movetime_ms: 1200,
                uci_elo: Some(1800),
                error_permille: permille,
                error_multipv: if permille == 0 { 1 } else { 3 },
            };
            let converted = personality_to_engine(&personality).expect("valid permille");
            assert_eq!(converted.error_rate, f64::from(permille) / 1000.0);
            assert_eq!(converted.skill_level, personality.skill_level);
            assert_eq!(converted.depth_limit, personality.depth_limit);
            assert_eq!(converted.movetime_ms, personality.movetime_ms);
            assert_eq!(converted.uci_elo, personality.uci_elo);
            assert_eq!(converted.error_multipv, personality.error_multipv);
        }
    }

    #[test]
    fn invalid_stored_permille_is_rejected_and_engine_range_is_preserved() {
        let invalid = Personality {
            skill_level: 7,
            depth_limit: 9,
            movetime_ms: 1200,
            uci_elo: None,
            error_permille: 1001,
            error_multipv: 3,
        };
        assert_eq!(
            personality_to_engine(&invalid),
            Err(PersonalityError::ErrorPermilleOutOfRange)
        );

        assert_eq!(
            uci_range_from_engine(PINNED_UCI_ELO_RANGE),
            uci_range_from_engine(EloRange {
                min: PINNED_UCI_ELO_RANGE.min,
                max: PINNED_UCI_ELO_RANGE.max,
            })
        );
    }
}
