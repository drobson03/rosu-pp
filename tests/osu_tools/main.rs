//! Compares results with the output of osu-tools' `simulate` command.
//!
//! See `generate.py` on how to update the expected values.

use rosu_mods::GameModsIntermode;
use rosu_pp::{
    Beatmap, Difficulty,
    any::{DifficultyAttributes, PerformanceAttributes},
    model::mode::GameMode,
};

use self::{
    cases::CASES,
    common::{Float, assert_eq_float},
};

#[path = "../common.rs"]
mod common;

mod cases;

pub struct Case {
    path: &'static str,
    mode: GameMode,
    /// Acronyms excluding `CL` and `DA`
    mods: &'static str,
    settings: &'static [(&'static str, f64)],
    /// Whether the classic mod is *not* specified
    lazer: bool,
    legacy_total_score: Option<u32>,
    combo: u32,
    statistics: &'static [(&'static str, u32)],
    difficulty: &'static [(&'static str, f64)],
    performance: &'static [(&'static str, f64)],
}

impl Case {
    fn difficulty(&self) -> Difficulty {
        let mut difficulty = Difficulty::new()
            .mods(GameModsIntermode::from_acronyms(self.mods))
            .lazer(self.lazer);

        for (key, value) in self.settings {
            difficulty = match *key {
                "clock_rate" => difficulty.clock_rate(*value),
                "ar" => difficulty.ar(*value as f32, false),
                "cs" => difficulty.cs(*value as f32, false),
                "od" => difficulty.od(*value as f32, false),
                _ => panic!("unknown setting {key}"),
            };
        }

        difficulty
    }

    fn statistic(&self, key: &str) -> u32 {
        self.statistics
            .iter()
            .find_map(|(k, count)| (*k == key).then_some(*count))
            .unwrap_or(0)
    }

    fn check(&self) {
        let map = Beatmap::from_path(self.path).unwrap();
        let difficulty = self.difficulty();
        let map = map
            .convert(
                self.mode,
                &GameModsIntermode::from_acronyms(self.mods).into(),
            )
            .unwrap();

        let attrs = difficulty.calculate(&map);
        compare(&difficulty_values(&attrs), self.difficulty);

        let n_large_ticks = match attrs {
            DifficultyAttributes::Osu(ref attrs) => attrs.n_large_ticks,
            _ => 0,
        };

        let mut performance = attrs
            .performance()
            .difficulty(difficulty)
            .combo(self.combo)
            .misses(self.statistic("miss"));

        performance = match self.mode {
            GameMode::Osu => performance
                .n300(self.statistic("great"))
                .n100(self.statistic("ok"))
                .n50(self.statistic("meh"))
                .large_tick_hits(n_large_ticks - self.statistic("large_tick_miss"))
                .slider_end_hits(self.statistic("slider_tail_hit")),
            GameMode::Taiko => performance
                .n300(self.statistic("great"))
                .n100(self.statistic("ok")),
            GameMode::Catch => performance
                .n300(self.statistic("great"))
                .n100(self.statistic("large_tick_hit"))
                .n50(self.statistic("small_tick_hit"))
                .n_katu(self.statistic("small_tick_miss")),
            GameMode::Mania => performance
                .n_geki(self.statistic("perfect"))
                .n300(self.statistic("great"))
                .n_katu(self.statistic("good"))
                .n100(self.statistic("ok"))
                .n50(self.statistic("meh")),
        };

        if let Some(score) = self.legacy_total_score {
            performance = performance.legacy_total_score(score);
        }

        let attrs = performance.calculate();
        compare(&performance_values(&attrs), self.performance);
    }
}

type Values = Vec<(&'static str, f64)>;

fn compare(actual: &Values, expected: &[(&str, f64)]) {
    for (key, expected) in expected {
        let Some((_, actual)) = actual.iter().find(|(k, _)| k == key) else {
            panic!("missing value `{key}`");
        };

        if !actual.almost_eq(*expected) {
            println!("mismatch of `{key}`");
        }

        assert_eq_float(*actual, *expected);
    }
}

fn difficulty_values(attrs: &DifficultyAttributes) -> Values {
    let mut values = vec![
        ("star_rating", attrs.stars()),
        ("max_combo", f64::from(attrs.max_combo())),
    ];

    match attrs {
        DifficultyAttributes::Osu(attrs) => values.extend([
            ("aim_difficulty", attrs.aim),
            (
                "aim_difficult_slider_count",
                attrs.aim_difficult_slider_count,
            ),
            ("speed_difficulty", attrs.speed),
            ("speed_note_count", attrs.speed_note_count),
            ("flashlight_difficulty", attrs.flashlight),
            ("reading_difficulty", attrs.reading),
            ("slider_factor", attrs.slider_factor),
            (
                "aim_top_weighted_slider_factor",
                attrs.aim_top_weighted_slider_factor,
            ),
            (
                "speed_top_weighted_slider_factor",
                attrs.speed_top_weighted_slider_factor,
            ),
            (
                "aim_difficult_strain_count",
                attrs.aim_difficult_strain_count,
            ),
            (
                "speed_difficult_strain_count",
                attrs.speed_difficult_strain_count,
            ),
            (
                "reading_difficult_note_count",
                attrs.reading_difficult_note_count,
            ),
            ("nested_score_per_object", attrs.nested_score_per_object),
            (
                "legacy_score_base_multiplier",
                attrs.legacy_score_base_multiplier,
            ),
            (
                "maximum_legacy_combo_score",
                attrs.maximum_legacy_combo_score,
            ),
        ]),
        DifficultyAttributes::Taiko(attrs) => values.extend([
            ("mechanical_difficulty", attrs.mechanical_difficulty),
            ("rhythm_difficulty", attrs.rhythm),
            ("reading_difficulty", attrs.reading),
            ("colour_difficulty", attrs.color),
            ("stamina_difficulty", attrs.stamina),
            ("mono_stamina_factor", attrs.mono_stamina_factor),
            ("consistency_factor", attrs.consistency_factor),
        ]),
        DifficultyAttributes::Catch(_) | DifficultyAttributes::Mania(_) => {}
    }

    values
}

fn performance_values(attrs: &PerformanceAttributes) -> Values {
    let mut values = vec![("pp", attrs.pp())];

    match attrs {
        PerformanceAttributes::Osu(attrs) => {
            values.extend([
                ("aim", attrs.pp_aim),
                ("speed", attrs.pp_speed),
                ("accuracy", attrs.pp_acc),
                ("flashlight", attrs.pp_flashlight),
                ("reading", attrs.pp_reading),
                ("effective_miss_count", attrs.effective_miss_count),
                (
                    "combo_based_estimated_miss_count",
                    attrs.combo_based_estimated_miss_count,
                ),
                (
                    "aim_estimated_slider_breaks",
                    attrs.aim_estimated_slider_breaks,
                ),
                (
                    "speed_estimated_slider_breaks",
                    attrs.speed_estimated_slider_breaks,
                ),
            ]);

            let optional = [
                ("speed_deviation", attrs.speed_deviation),
                (
                    "score_based_estimated_miss_count",
                    attrs.score_based_estimated_miss_count,
                ),
            ];

            values.extend(optional.into_iter().filter_map(|(k, v)| Some((k, v?))));
        }
        PerformanceAttributes::Taiko(attrs) => {
            values.extend([
                ("difficulty", attrs.pp_difficulty),
                ("accuracy", attrs.pp_acc),
            ]);

            values.extend(
                attrs
                    .estimated_unstable_rate
                    .map(|value| ("estimated_unstable_rate", value)),
            );
        }
        PerformanceAttributes::Catch(_) => {}
        PerformanceAttributes::Mania(attrs) => values.push(("difficulty", attrs.pp_difficulty)),
    }

    values
}

fn check_mode(mode: GameMode) {
    let mut failed = 0;

    for case in CASES.iter().filter(|case| case.mode == mode) {
        if std::panic::catch_unwind(|| case.check()).is_err() {
            println!(
                "failed: {} mods={} settings={:?} lazer={} legacy_total_score={:?}\n",
                case.path, case.mods, case.settings, case.lazer, case.legacy_total_score
            );

            failed += 1;
        }
    }

    assert_eq!(failed, 0, "{failed} cases failed");
}

#[test]
fn osu() {
    check_mode(GameMode::Osu);
}

#[test]
fn taiko() {
    check_mode(GameMode::Taiko);
}

#[test]
fn catch() {
    check_mode(GameMode::Catch);
}

#[test]
fn mania() {
    check_mode(GameMode::Mania);
}
