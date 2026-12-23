/// The unmodded attributes that are relevant for [`calculate_difficulty_peppy_stars`].
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct PeppyStarsDifficulty {
    pub hp: f32,
    pub od: f32,
    pub cs: f32,
}

pub fn calculate_difficulty_peppy_stars(
    difficulty: PeppyStarsDifficulty,
    object_count: i32,
    drain_len: i32,
) -> i32 {
    /*
     * WARNING: DO NOT TOUCH IF YOU DO NOT KNOW WHAT YOU ARE DOING
     *
     * Operations here are performed in extremely specific order,
     * the choice of using or not using locals is intentional,
     * and the casts with their ordering are intentional.
     * Every choice of the above factors is designed such that the generated code matches the code emitted by stable.
     * Being as close to stable matters for two reasons:
     * - to be able to provide the best conversion of stable scores into standardised scoring on unified leaderboards
     * - this function has secondary usage in the performance point algorithm for miss count estimation
     */

    let object_to_drain_ratio = if drain_len != 0 {
        ((f64::from(object_count) / f64::from(drain_len) * 8.0) as f32).clamp(0.0, 16.0)
    } else {
        16.0
    };

    let PeppyStarsDifficulty { hp, od, cs } = difficulty;

    ((f64::from(hp) + f64::from(od) + f64::from(cs) + f64::from(object_to_drain_ratio)) / 38.0
        * 5.0)
        .round_ties_even() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Same cases as lazer's `DifficultyPeppyStarsTest`.
    #[test]
    fn peppy_stars() {
        let cases = [
            (3.0, 3.8, 4.0, 158, 80, 4),
            (3.4, 4.0, 4.0, 152, 80, 3),
            (3.7, 5.0, 5.0, 129, 80, 3),
            (3.4, 4.0, 4.0, 285, 150, 3),
            (3.4, 4.0, 4.0, 95, 50, 3),
        ];

        for (cs, hp, od, object_count, drain_len, expected) in cases {
            let difficulty = PeppyStarsDifficulty { hp, od, cs };

            assert_eq!(
                calculate_difficulty_peppy_stars(difficulty, object_count, drain_len),
                expected,
                "{difficulty:?} {object_count} {drain_len}"
            );
        }
    }
}
