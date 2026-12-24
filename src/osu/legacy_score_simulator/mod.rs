use rosu_map::section::general::GameMode;

use crate::{
    Beatmap,
    any::hit_result::HitResult,
    osu::object::{NestedSliderObjectKind, OsuObject, OsuObjectKind},
    util::ruleset_ext::{PeppyStarsDifficulty, calculate_difficulty_peppy_stars},
};

/// Calculates the base multiplier that stable applied to the combo portion of
/// a score.
///
/// Notably, neither mods nor custom attributes affect this value, and it always
/// considers the *full* map, even if only some of its objects were passed.
pub fn legacy_score_base_multiplier(map: &Beatmap) -> i32 {
    let hit_objects = &map.hit_objects;

    let mut drain_len = 0;

    if let Some((first, last)) = hit_objects.first().zip(hit_objects.last()) {
        let round_time = |time: f64| time.round_ties_even() as i32;

        let break_len: i32 = map
            .breaks
            .iter()
            .map(|b| round_time(b.end_time) - round_time(b.start_time))
            .sum();

        drain_len = (round_time(last.start_time) - round_time(first.start_time) - break_len) / 1000;
    }

    let difficulty = PeppyStarsDifficulty {
        hp: map.hp,
        od: map.od,
        cs: map.cs,
    };

    calculate_difficulty_peppy_stars(difficulty, hit_objects.len() as i32, drain_len)
}

/// Simulates the maximum score of stable's scoring system, one object at a time.
pub struct OsuLegacyScoreSimulator {
    attrs: LegacyScoreAttributes,
    inner: LegacyScoreSimulatorInner,
    score_multiplier: f64,
}

impl OsuLegacyScoreSimulator {
    /// The `score_multiplier` should come from [`legacy_score_base_multiplier`].
    pub fn new(score_multiplier: f64) -> Self {
        Self {
            attrs: LegacyScoreAttributes::default(),
            inner: LegacyScoreSimulatorInner::default(),
            score_multiplier,
        }
    }

    /// Process the next object and return the attributes up to that point.
    pub fn simulate_next(&mut self, hit_object: &OsuObject) -> &LegacyScoreAttributes {
        self.simulate_hit(hit_object);
        self.inner.finalize(&mut self.attrs);

        &self.attrs
    }

    fn simulate_hit(&mut self, hit_object: &OsuObject) {
        const DEFAULT_BONUS_RESULT: HitResult = HitResult::Other;

        match hit_object.kind {
            OsuObjectKind::Circle => {
                self.unrolled_recursion(
                    AddScoreComboMultiplier::Yes,
                    IsBonus::default(),
                    IncreaseCombo::default(),
                    300,
                    DEFAULT_BONUS_RESULT,
                );
            }
            OsuObjectKind::Slider(ref slider) => {
                // Slider head
                self.unrolled_recursion(
                    AddScoreComboMultiplier::default(),
                    IsBonus::default(),
                    IncreaseCombo::default(),
                    30,
                    DEFAULT_BONUS_RESULT,
                );

                for nested in slider.nested_objects.iter() {
                    match nested.kind {
                        NestedSliderObjectKind::Repeat | NestedSliderObjectKind::Tail => {
                            self.unrolled_recursion(
                                AddScoreComboMultiplier::default(),
                                IsBonus::default(),
                                IncreaseCombo::default(),
                                30,
                                DEFAULT_BONUS_RESULT,
                            );
                        }
                        NestedSliderObjectKind::Tick => {
                            self.unrolled_recursion(
                                AddScoreComboMultiplier::default(),
                                IsBonus::default(),
                                IncreaseCombo::default(),
                                10,
                                DEFAULT_BONUS_RESULT,
                            );
                        }
                    }
                }

                self.unrolled_recursion(
                    AddScoreComboMultiplier::Yes,
                    IsBonus::default(),
                    IncreaseCombo::No,
                    300,
                    DEFAULT_BONUS_RESULT,
                );
            }
            OsuObjectKind::Spinner(ref spinner) => {
                // * The spinner object applies a lenience because gameplay mechanics differ from osu-stable.
                // * We'll redo the calculations to match osu-stable here...
                const MAXIMUM_ROTATIONS_PER_SECOND: f64 = 477.0 / 60.0;

                // * Normally, this value depends on the final overall difficulty. For simplicity, we'll only consider the worst case that maximises bonus score.
                // * As we're primarily concerned with computing the maximum theoretical final score,
                // * this will have the final effect of slightly underestimating bonus score achieved on stable when converting from score V1.
                const MINIMUM_ROTATIONS_PER_SECOND: f64 = 3.0;

                let seconds_duration = spinner.duration / 1000.0;

                // * The total amount of half spins possible for the entire spinner.
                let total_half_spins_possible =
                    (seconds_duration * MAXIMUM_ROTATIONS_PER_SECOND * 2.0) as i32;
                // * The amount of half spins that are required to successfully complete the spinner (i.e. get a 300).
                let half_spins_required_for_completion =
                    (seconds_duration * MINIMUM_ROTATIONS_PER_SECOND) as i32;
                // * To be able to receive bonus points, the spinner must be rotated another 1.5 times.
                let half_spins_required_before_bonus = half_spins_required_for_completion + 3;

                for i in 0..=total_half_spins_possible {
                    if i > half_spins_required_before_bonus
                        && (i - half_spins_required_before_bonus) % 2 == 0
                    {
                        self.unrolled_recursion(
                            AddScoreComboMultiplier::default(),
                            IsBonus::Yes,
                            IncreaseCombo::No,
                            1100,
                            HitResult::LargeBonus,
                        );
                    } else if i > 1 && i % 2 == 0 {
                        self.unrolled_recursion(
                            AddScoreComboMultiplier::default(),
                            IsBonus::Yes,
                            IncreaseCombo::No,
                            100,
                            HitResult::SmallBonus,
                        );
                    }
                }

                self.unrolled_recursion(
                    AddScoreComboMultiplier::Yes,
                    IsBonus::default(),
                    IncreaseCombo::default(),
                    300,
                    DEFAULT_BONUS_RESULT,
                );
            }
        }
    }

    fn unrolled_recursion(
        &mut self,
        add_score_combo_multiplier: AddScoreComboMultiplier,
        is_bonus: IsBonus,
        increase_combo: IncreaseCombo,
        score_increase: i32,
        bonus_result: HitResult,
    ) {
        let factor = self.inner.unrolled_recursion(
            &mut self.attrs,
            add_score_combo_multiplier,
            is_bonus,
            increase_combo,
            score_increase,
            bonus_result,
        );

        if let Some(factor) = factor {
            self.attrs.combo_score += i64::from((factor * self.score_multiplier) as i32);
        }
    }
}

#[derive(Default)]
struct LegacyScoreSimulatorInner {
    legacy_bonus_score: i32,
    standardised_bonus_score: i32,
    combo: u32,
}

#[derive(Copy, Clone, Default)]
enum AddScoreComboMultiplier {
    Yes,
    #[default]
    No,
}

#[derive(Copy, Clone, Default)]
enum IsBonus {
    Yes,
    #[default]
    No,
}

#[derive(Copy, Clone, Default)]
enum IncreaseCombo {
    #[default]
    Yes,
    No,
}

impl LegacyScoreSimulatorInner {
    fn unrolled_recursion(
        &mut self,
        attrs: &mut LegacyScoreAttributes,
        add_score_combo_multiplier: AddScoreComboMultiplier,
        is_bonus: IsBonus,
        increase_combo: IncreaseCombo,
        score_increase: i32,
        bonus_result: HitResult,
    ) -> Option<f64> {
        let mut factor = None;

        if let AddScoreComboMultiplier::Yes = add_score_combo_multiplier {
            factor = Some(f64::from(self.combo.saturating_sub(1)) * f64::from(score_increase / 25));
        }

        if let IsBonus::Yes = is_bonus {
            self.legacy_bonus_score += score_increase;
            self.standardised_bonus_score += bonus_result.base_score(GameMode::Osu);
        } else {
            attrs.accuracy_score += score_increase;
        }

        if let IncreaseCombo::Yes = increase_combo {
            self.combo += 1;
        }

        factor
    }

    fn finalize(&self, attrs: &mut LegacyScoreAttributes) {
        attrs.bonus_score_ratio = if self.legacy_bonus_score == 0 {
            0.0
        } else {
            f64::from(self.standardised_bonus_score) / f64::from(self.legacy_bonus_score)
        };

        attrs.bonus_score = self.legacy_bonus_score;
        attrs.max_combo = self.combo;
    }
}

#[derive(Clone, Default)]
pub struct LegacyScoreAttributes {
    pub accuracy_score: i32,
    pub combo_score: i64,
    pub bonus_score_ratio: f64,
    pub bonus_score: i32,
    pub max_combo: u32,
}
