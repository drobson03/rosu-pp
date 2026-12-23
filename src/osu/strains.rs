use crate::{
    Beatmap, Difficulty, any::difficulty::skills::StrainSkill, model::mode::ConvertError,
    osu::convert::prepare_map,
};

use super::difficulty::{DifficultyValues, skills::OsuSkills};

/// The result of calculating the strains on a osu! map.
///
/// Suitable to plot the difficulty of a map over time.
///
/// Unlike the flashlight skill, the aim, speed, and reading skills are not
/// based on sections of a fixed length. Instead, their lists contain one value
/// for each hit object except for the first one, i.e. the value at index `i`
/// belongs to the hit object at index `i + 1`.
#[derive(Clone, Debug, PartialEq)]
pub struct OsuStrains {
    /// Difficulty value of each object for the aim skill.
    pub aim: Vec<f64>,
    /// Difficulty value of each object for the aim skill without sliders.
    pub aim_no_sliders: Vec<f64>,
    /// Difficulty value of each object for the speed skill.
    pub speed: Vec<f64>,
    /// Difficulty value of each object for the reading skill.
    pub reading: Vec<f64>,
    /// Strain peaks of the flashlight skill, one per section of
    /// [`SECTION_LEN`] milliseconds.
    ///
    /// Empty if the flashlight mod is not enabled.
    ///
    /// [`SECTION_LEN`]: OsuStrains::SECTION_LEN
    pub flashlight: Vec<f64>,
}

impl OsuStrains {
    /// Time between two flashlight strains in ms.
    ///
    /// Does not apply to the other skills.
    pub const SECTION_LEN: f64 = 400.0;
}

pub fn strains(difficulty: &Difficulty, map: &Beatmap) -> Result<OsuStrains, ConvertError> {
    let map = prepare_map(difficulty, map)?;

    let DifficultyValues {
        osu_objects: _,
        skills:
            OsuSkills {
                aim,
                aim_no_sliders,
                speed,
                reading,
                flashlight,
            },
        attrs: _,
    } = DifficultyValues::calculate(difficulty, &map);

    Ok(OsuStrains {
        aim: aim.into_object_difficulties(),
        aim_no_sliders: aim_no_sliders.into_object_difficulties(),
        speed: speed.into_object_difficulties(),
        reading: reading.into_object_difficulties(),
        flashlight: flashlight.map_or_else(Vec::new, StrainSkill::into_current_strain_peaks),
    })
}
