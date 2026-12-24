use std::{cmp, mem, slice::Iter};

use rosu_map::section::general::GameMode;

use crate::{
    Beatmap, Difficulty,
    any::{CalculateError, difficulty::skills::skill::Skill},
    model::mode::ConvertError,
    util::sync::RefCount,
};

use super::{
    DifficultyValues, TaikoDifficultyAttributes,
    object::{TaikoDifficultyObject, TaikoDifficultyObjects},
    skills::TaikoSkills,
};

/// Gradually calculate the difficulty attributes of an osu!taiko map.
///
/// Note that this struct implements [`Iterator`]. On every call of
/// [`Iterator::next`], the map's next hit object will be processed and the
/// [`TaikoDifficultyAttributes`] will be updated and returned.
///
/// If you want to calculate performance attributes, use
/// [`TaikoGradualPerformance`] instead.
///
/// # Example
///
/// ```
/// use rosu_pp::{Beatmap, Difficulty};
/// use rosu_pp::taiko::{Taiko, TaikoGradualDifficulty};
///
/// let map = Beatmap::from_path("./resources/1028484.osu").unwrap();
///
/// let difficulty = Difficulty::new().mods(64); // DT
/// let mut iter = TaikoGradualDifficulty::new(difficulty, &map).unwrap();
///
/// // the difficulty of the map after the first hit object
/// let attrs1 = iter.next();
/// // ... after the second hit object
/// let attrs2 = iter.next();
///
/// // Remaining hit objects
/// for difficulty in iter {
///     // ...
/// }
/// ```
///
/// [`TaikoGradualPerformance`]: crate::taiko::TaikoGradualPerformance
pub struct TaikoGradualDifficulty {
    pub(crate) idx: usize,
    pub(crate) difficulty: Difficulty,
    attrs: TaikoDifficultyAttributes,
    diff_objects: TaikoDifficultyObjects,
    diff_objects_iter: Iter<'static, RefCount<TaikoDifficultyObject>>,
    skills: Box<TaikoSkills>,
    total_hits: usize,
    /// Amount of hits among the first two objects.
    first_hits: usize,
}

impl TaikoGradualDifficulty {
    /// Create a new difficulty attributes iterator for osu!taiko maps.
    pub fn new(difficulty: Difficulty, map: &Beatmap) -> Result<Self, ConvertError> {
        let map = super::prepare_map(&difficulty, map)?;

        Ok(new(difficulty, &map))
    }

    /// Same as [`TaikoGradualDifficulty::new`] but verifies that the map is not
    /// suspicious.
    pub fn checked_new(difficulty: Difficulty, map: &Beatmap) -> Result<Self, CalculateError> {
        let map = super::prepare_map(&difficulty, map)?;
        map.check_suspicion()?;

        Ok(new(difficulty, &map))
    }

    /// Process everything up to and including the next hit without evaluating
    /// the skills.
    fn process_next(&mut self) -> Option<()> {
        if self.idx >= self.total_hits {
            return None;
        }

        // The first difficulty object belongs to the third note since each
        // difficulty object requires the current, the last, and the second to
        // last note. Hence, if the next hit is the first or second object, we
        // don't have a difficulty object yet and just skip processing.
        if self.idx >= self.first_hits {
            loop {
                let curr = self.diff_objects_iter.next()?;
                let borrowed = curr.get();

                self.skills.rhythm.process(&borrowed, &self.diff_objects);
                self.skills.reading.process(&borrowed, &self.diff_objects);
                self.skills.color.process(&borrowed, &self.diff_objects);
                self.skills.stamina.process(&borrowed, &self.diff_objects);
                self.skills
                    .single_color_stamina
                    .process(&borrowed, &self.diff_objects);

                if borrowed.base_hit_type.is_hit() {
                    break;
                }
            }
        }

        self.attrs.max_combo += 1;
        self.idx += 1;

        Some(())
    }
}

fn new(difficulty: Difficulty, map: &Beatmap) -> TaikoGradualDifficulty {
    debug_assert_eq!(map.mode, GameMode::Taiko);

    let take = difficulty.get_passed_objects();
    let clock_rate = difficulty.get_clock_rate();

    // The first two objects have no difficulty object but might still be hits
    let first_hits = map
        .hit_objects
        .iter()
        .take(2)
        .filter(|h| h.is_circle())
        .count();

    let hit_windows = map
        .attributes()
        .difficulty(&difficulty)
        .build()
        .hit_windows();

    let great_hit_window = hit_windows.od_great.unwrap_or(0.0);
    let ok_hit_window = hit_windows.od_ok.unwrap_or(0.0);

    let mut n_diff_objects = 0;
    let mut max_combo = 0;

    let diff_objects = DifficultyValues::create_difficulty_objects(
        map,
        take as u32,
        clock_rate,
        &mut max_combo,
        &mut n_diff_objects,
        difficulty.get_mods(),
    );

    let skills = TaikoSkills::new(great_hit_window, map.is_convert);

    let attrs = TaikoDifficultyAttributes {
        great_hit_window,
        ok_hit_window,
        is_convert: map.is_convert,
        ..Default::default()
    };

    let total_hits = map.hit_objects.iter().filter(|h| h.is_circle()).count();

    let diff_objects_iter = extend_lifetime(diff_objects.iter());

    TaikoGradualDifficulty {
        idx: 0,
        difficulty,
        diff_objects,
        diff_objects_iter,
        skills: Box::new(skills),
        attrs,
        total_hits,
        first_hits,
    }
}

fn extend_lifetime(
    iter: Iter<'_, RefCount<TaikoDifficultyObject>>,
) -> Iter<'static, RefCount<TaikoDifficultyObject>> {
    // SAFETY: The underlying data will never be moved.
    unsafe { mem::transmute(iter) }
}

impl Iterator for TaikoGradualDifficulty {
    type Item = TaikoDifficultyAttributes;

    fn next(&mut self) -> Option<Self::Item> {
        self.process_next()?;

        let mut attrs = self.attrs.clone();
        let is_relax = self.difficulty.get_mods().rx();

        DifficultyValues::eval(&mut attrs, (*self.skills).clone(), is_relax);

        Some(attrs)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.len();

        (len, Some(len))
    }

    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        let skip = cmp::min(n, self.len().saturating_sub(1));

        for _ in 0..skip {
            self.process_next()?;
        }

        self.next()
    }
}

impl ExactSizeIterator for TaikoGradualDifficulty {
    fn len(&self) -> usize {
        self.total_hits - self.idx
    }
}

#[cfg(test)]
pub(super) mod tests {
    use crate::{Beatmap, taiko::Taiko, taiko::attributes::tests::assert_eq_attrs};

    use super::*;

    #[test]
    fn empty() {
        let map = Beatmap::from_bytes(&[]).unwrap();
        let mut gradual = TaikoGradualDifficulty::new(Difficulty::new(), &map).unwrap();
        assert!(gradual.next().is_none());
    }

    #[test]
    fn no_objects() {
        let map = Beatmap::from_path("./resources/1028484.osu").unwrap();

        let attrs = Difficulty::new()
            .passed_objects(0)
            .calculate_for_mode::<Taiko>(&map)
            .unwrap();

        let expected = TaikoDifficultyAttributes {
            great_hit_window: attrs.great_hit_window,
            ok_hit_window: attrs.ok_hit_window,
            ..Default::default()
        };

        assert_eq!(attrs, expected);
    }

    #[test]
    fn leading_non_hits() {
        // drumroll, hit, hit, hit
        let content = "osu file format v14

[General]
Mode: 1

[TimingPoints]
0,500,4,1,0,100,1,0

[HitObjects]
0,0,1000,2,0,L|100:0,1,100
0,0,2000,1,0
0,0,2500,1,8
0,0,3000,1,0
";

        let map = Beatmap::from_bytes(content.as_bytes()).unwrap();
        let difficulty = Difficulty::new();
        let gradual = TaikoGradualDifficulty::new(difficulty.clone(), &map).unwrap();
        assert_eq!(gradual.len(), 3);

        let attrs: Vec<_> = gradual.collect();
        assert_eq!(attrs.len(), 3);

        for (i, attrs) in (1..).zip(attrs) {
            assert_eq!(attrs.max_combo, i);

            let expected = difficulty
                .clone()
                .passed_objects(i)
                .calculate_for_mode::<Taiko>(&map)
                .unwrap();

            assert_eq_attrs(&attrs, &expected);
        }
    }

    #[test]
    fn next_and_nth() {
        let map = Beatmap::from_path("./resources/1028484.osu").unwrap();

        let difficulty = Difficulty::new();

        let mut gradual = TaikoGradualDifficulty::new(difficulty.clone(), &map).unwrap();
        let mut gradual_2nd = TaikoGradualDifficulty::new(difficulty.clone(), &map).unwrap();
        let mut gradual_3rd = TaikoGradualDifficulty::new(difficulty.clone(), &map).unwrap();

        let hit_objects_len = map.hit_objects.len();

        let n_hits = map.hit_objects.iter().filter(|h| h.is_circle()).count();

        for i in 1.. {
            let Some(next_gradual) = gradual.next() else {
                assert_eq!(i, n_hits + 1);
                assert!(gradual_2nd.last().is_some() || hit_objects_len % 2 == 0);
                assert!(gradual_3rd.last().is_some() || hit_objects_len % 3 == 0);
                break;
            };

            if i % 2 == 0 {
                let next_gradual_2nd = gradual_2nd.nth(1).unwrap();
                assert_eq_attrs(&next_gradual, &next_gradual_2nd);
            }

            if i % 3 == 0 {
                let next_gradual_3rd = gradual_3rd.nth(2).unwrap();
                assert_eq_attrs(&next_gradual, &next_gradual_3rd);
            }

            let expected = difficulty
                .clone()
                .passed_objects(i as u32)
                .calculate_for_mode::<Taiko>(&map)
                .unwrap();

            assert_eq_attrs(&next_gradual, &expected);
        }
    }
}
