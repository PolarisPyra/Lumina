//! Maps scores, levels, difficulties and ratings to the frames and names of the SurfRide animations.

/// Lowest score of each rank; anything lower is D.
mod score_rank {
    pub const SSS_PLUS: u32 = 1_009_000;
    pub const SSS: u32 = 1_007_500;
    pub const SS_PLUS: u32 = 1_005_000;
    pub const SS: u32 = 1_000_000;
    pub const S_PLUS: u32 = 990_000;
    pub const S: u32 = 975_000;
    pub const AAA: u32 = 950_000;
    pub const AA: u32 = 925_000;
    pub const A: u32 = 900_000;
    pub const BBB: u32 = 800_000;
    pub const BB: u32 = 700_000;
    pub const B: u32 = 600_000;
    pub const C: u32 = 500_000;
}

/// Lowest player rating of each colour tier, named like the casts in [`RESULT_RATING_TIERS`];
/// anything lower is blue. Tiers above purple also have an aura.
pub(crate) mod rating_tier {
    pub const GREEN: f32 = 4.0;
    pub const ORANGE: f32 = 7.0;
    pub const RED: f32 = 10.0;
    pub const PURPLE: f32 = 12.0;
    pub const BRONZE: f32 = 13.25;
    pub const SILVER: f32 = 14.5;
    pub const GOLD: f32 = 15.25;
    pub const PLATINUM: f32 = 16.0;
    pub const RAINBOW: f32 = 17.0;
    pub const KIWAMI: f32 = 18.0;
}

/// Level shown for a text without a leading number.
const FALLBACK_LEVEL: u64 = 14;

pub(crate) const fn score_to_rank_loop_animation(score: u32) -> &'static str {
    if score >= score_rank::S {
        "A_loop_sss"
    } else if score >= score_rank::A {
        "A_loop_aaa"
    } else {
        "A_loop_bbb"
    }
}

pub(crate) const fn score_to_rank_animation(score: u32) -> &'static str {
    if score >= score_rank::SSS_PLUS {
        "A_in_sss_plus"
    } else if score >= score_rank::SSS {
        "A_in_sss"
    } else if score >= score_rank::SS_PLUS {
        "A_in_ss_plus"
    } else if score >= score_rank::SS {
        "A_in_ss"
    } else if score >= score_rank::S_PLUS {
        "A_in_s_plus"
    } else if score >= score_rank::S {
        "A_in_s"
    } else if score >= score_rank::AAA {
        "A_in_aaa"
    } else if score >= score_rank::AA {
        "A_in_aa"
    } else if score >= score_rank::A {
        "A_in_a"
    } else if score >= score_rank::BBB {
        "A_in_bbb"
    } else if score >= score_rank::BB {
        "A_in_bb"
    } else if score >= score_rank::B {
        "A_in_b"
    } else if score >= score_rank::C {
        "A_in_c"
    } else {
        "A_in_d"
    }
}

/// Maps Lumina difficulty (`0..=5`) to SurfRide `PAT_base_left`/`PAT_base_right` crop indices.
/// In `CHU_UI_playing_00_v11`: 0=Basic(green), 1=Advanced(orange), 2=Expert(red), 3=Master(purple),
/// 4=Ultima(crimson/black), 5=World's End(rainbow).
#[must_use]
pub(crate) const fn map_difficulty_to_surfride_crop(difference: usize) -> i32 {
    match difference {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        _ => 5,
    }
}

/// Parses `"14+"`, `"15"`, `"13.7"` into `(integer_level, has_plus)`.
#[must_use]
pub(crate) fn parse_level_display(level_text: &str) -> (u64, bool) {
    let trimmed = level_text.trim();
    let has_plus = trimmed.ends_with('+');
    let digits: String = trimmed.chars().take_while(char::is_ascii_digit).collect();
    let number = digits.parse::<u64>().unwrap_or(FALLBACK_LEVEL);
    (number, has_plus)
}

/// Maps CHUNITHM player rating to `L_Result_sco_rating` / `L_Result_sco_ver_overpower`
/// `A_rating_eff_change` tier frame (`0` = none, `1..=6` = bronze..kiwami).
#[must_use]
pub(crate) fn rating_to_result_effect_frame(rating: f32) -> f32 {
    if rating >= rating_tier::KIWAMI {
        6.0
    } else if rating >= rating_tier::RAINBOW {
        5.0
    } else if rating >= rating_tier::PLATINUM {
        4.0
    } else if rating >= rating_tier::GOLD {
        3.0
    } else if rating >= rating_tier::SILVER {
        2.0
    } else if rating >= rating_tier::BRONZE {
        1.0
    } else {
        0.0
    }
}

/// Maps CHUNITHM player rating to `L_Playing_player :: A_rating_change_eff` tier frame (`0..=5`).
#[must_use]
pub(crate) fn rating_to_aura_tier_frame(rating: f32) -> f32 {
    if rating >= rating_tier::KIWAMI {
        5.0
    } else if rating >= rating_tier::RAINBOW {
        4.0
    } else if rating >= rating_tier::PLATINUM {
        3.0
    } else if rating >= rating_tier::GOLD {
        2.0
    } else if rating >= rating_tier::SILVER {
        1.0
    } else {
        0.0
    }
}

/// Computes `(center_x, center_y, width, height)` in scene pixels for `C_player_character_title_rank`
/// inside `L_Playing_player` by accumulating its ancestor `TRS2` transforms.
pub(crate) fn trophy_cast_scene_rectangle(layer: &chunithm_surfride::model::SurfRideLayer) -> Option<(f32, f32, f32, f32)> {
    let target_index = layer.casts.iter().position(|c| c.name == "C_player_character_title_rank")?;
    let mut parent = vec![None; layer.casts.len()];
    for (p_index, cast) in layer.casts.iter().enumerate() {
        let mut child = cast.first_child;
        let mut guard = 0usize;
        while child >= 0 && (child as usize) < layer.casts.len() && guard < layer.casts.len() {
            let c_index = child as usize;
            parent[c_index] = Some(p_index);
            child = layer.casts[c_index].next_sibling;
            guard += 1;
        }
    }
    let mut chain = Vec::new();
    let mut current = Some(target_index);
    while let Some(index) = current {
        chain.push(index);
        current = parent[index];
    }
    chain.reverse();
    let mut wx = 0.0_f32;
    let mut wy = 0.0_f32;
    let mut sx = 1.0_f32;
    let mut sy = 1.0_f32;
    for index in chain {
        let transform = &layer.casts[index].transform;
        wx += transform.position[0] * sx;
        wy += transform.position[1] * sy;
        sx *= transform.scale[0];
        sy *= transform.scale[1];
    }
    let chunithm_surfride::model::SurfRideCastData::Image(image) = &layer.casts[target_index].data else {
        return None;
    };
    let w = (image.width * sx).abs();
    let h = (image.height * sy).abs();
    if w < 1.0 || h < 1.0 {
        return None;
    }
    Some((wx, wy, w, h))
}

/// Maps CHUNITHM player rating to `L_CHU_UI_Common_Rating_00 :: A_rating_change_color` frame index.
#[must_use]
pub(crate) fn rating_to_color_frame(rating: f32) -> f32 {
    if rating >= rating_tier::KIWAMI {
        10.0
    } else if rating >= rating_tier::RAINBOW {
        9.0
    } else if rating >= rating_tier::PLATINUM {
        8.0
    } else if rating >= rating_tier::GOLD {
        7.0
    } else if rating >= rating_tier::SILVER {
        6.0
    } else if rating >= rating_tier::BRONZE {
        5.0
    } else if rating >= rating_tier::PURPLE {
        4.0
    } else if rating >= rating_tier::RED {
        3.0
    } else if rating >= rating_tier::ORANGE {
        2.0
    } else if rating >= rating_tier::GREEN {
        1.0
    } else {
        0.0
    }
}

pub(crate) const RESULT_RATING_TIERS: [&str; 11] = [
    "L_Result_sco_rating_num_co_bule",
    "L_Result_sco_rating_num_co_green",
    "L_Result_sco_rating_num_co_orange",
    "L_Result_sco_rating_num_co_red",
    "L_Result_sco_rating_num_co_purple",
    "L_Result_sco_rating_num_br",
    "L_Result_sco_rating_num_si",
    "L_Result_sco_rating_num_go",
    "L_Result_sco_rating_num_pl",
    "L_Result_sco_rating_num_rainbow",
    "L_Result_sco_rating_num_kiwami",
];
