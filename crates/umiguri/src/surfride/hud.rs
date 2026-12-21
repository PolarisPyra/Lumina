//! CHUNITHM gameplay HUD driven directly by official SEGA SurfRide `.srd` files.
//!
//! Renders the 4 official gameplay HUD SurfRide projects loaded from the user's CHUNITHM data
//! directory (`App/data/surfboard/`):
//! - `play/musicInfo/CHU_UI_Playing_00_v10.srd`:
//!   - `L_Playing_difficulty` (top difficulty wing banners, judgment bar + zero covers, shadow)
//!   - `L_Playing_gauge` + `L_Playing_gauge_stock_box` (gray back-meter, animated blue/gold fill,
//!     glowing leading-edge tip, `DMY_Frame` frame overlay, 12 clear gauge stock blocks, MAX COMBO
//!     and SCORE `CNUM` counters)
//!   - `L_Playing_music` (speed/mirror header, jacket, title/artist text slots, level + plus, track)
//! - `play/musicInfoChara/CHU_UI_Playing_01_v10.srd`:
//!   - `L_Playing_character` + `L_SkillData` (character portrait frame + skill icon; `L_Playing_Avatar`
//!     is intentionally skipped).
//! - `common/playerData/CHU_UI_PlayerData_00_v10.srd`:
//!   - `L_Playing_player` + `L_CHU_UI_Common_Rating_00` (nameplate, trophy, character icon, player
//!     name, level, colored rating `CNUM`, optional team bar).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use crate::dds::Texture;
use crate::raster::{Framebuffer, GpuTexture};

use super::model::SrdProject;
use super::player::{
    NumberOverride, SurfRideOverrides, SurfRideTextSlot, SurfRideTextureResolver, TextureOverride, render_layer,
};

/// Live gameplay state fed into [`ChunithmSurfRideHud::render`] each frame.
#[derive(Debug)]
pub struct ChunithmHudState<'a> {
    /// Difficulty index (`0`=Basic, `1`=Advanced, `2`=Expert, `3`=Master, `4`=Ultima, `5`=World's End).
    pub difficulty: usize,
    pub level_text: &'a str,
    pub we_attribute: &'a str,
    /// Track number (`1..=99`).
    pub track_number: u32,
    /// Chart title and artist.
    pub title: &'a str,
    pub artist: &'a str,
    /// Scroll speed (`0.0` or `>= 100.0` triggers `SONIC`).
    pub scroll_speed: f32,
    pub is_sonic: bool,
    pub mirror: bool,
    /// Live gameplay counters.
    pub max_combo: u32,
    pub score: u32,
    pub justice_critical: u32,
    pub justice: u32,
    pub attack: u32,
    pub miss: u32,
    /// Gauge progress in gauge-blocks (`0.0..=12.0`; `>= 3.0` is CLEAR, `3.0` = 3 filled blocks).
    /// Fractional part drives the live horizontal fill bar (`0.0..=1.0`).
    pub gauge_blocks: f32,
    /// Player profile display settings.
    pub player_name: &'a str,
    pub player_team: &'a str,
    pub player_level: u32,
    pub player_rating: f32,
    /// Optional text trophy label (used when `trophy_tex` is `None`).
    pub trophy_text: &'a str,
    /// Trophy rarity tier (`0..=10`) for text trophies.
    pub trophy_rare_type: u32,
    /// Optional `DIS_skill` crop index inside `CHU_UI_SkillData_00.dds` (e.g. `0..=16`).
    pub skill_crop_idx: Option<i32>,
    /// Optional runtime texture overrides loaded from the CHUNITHM folder (or chart jacket).
    pub frame_tex: Option<&'a GpuTexture>,
    pub nameplate_tex: Option<&'a GpuTexture>,
    pub trophy_tex: Option<&'a GpuTexture>,
    pub chara_bust_tex: Option<&'a GpuTexture>,
    pub chara_icon_tex: Option<&'a GpuTexture>,
    pub skill_tex: Option<&'a GpuTexture>,
    pub jacket_tex: Option<&'a GpuTexture>,
    pub show_avatar: bool,
}

/// Loaded SurfRide projects and their companion `texture/*.dds` atlases from a CHUNITHM folder.
#[derive(Debug)]
pub struct ChunithmSurfRideHud {
    pub playing_00: SrdProject,
    pub playing_01: Option<SrdProject>,
    pub player_data: Option<SrdProject>,
    textures: HashMap<String, GpuTexture>,
}

impl ChunithmSurfRideHud {
    /// Loads the gameplay HUD `.srd` files and every texture atlas referenced by their `TEXL`
    /// tables from `<data_dir>/surfboard/`.
    #[must_use]
    pub fn load_from_data_dir(data_dir: &Path) -> Option<Self> {
        let surfboard = data_dir.join("surfboard");
        let p00_path = surfboard.join("play/musicInfo/CHU_UI_Playing_00_v10.srd");
        let p00_bytes = std::fs::read(&p00_path).ok()?;
        let playing_00 = SrdProject::parse(&p00_bytes)?;

        let playing_01 = std::fs::read(surfboard.join("play/musicInfoChara/CHU_UI_Playing_01_v10.srd"))
            .ok()
            .and_then(|b| SrdProject::parse(&b));
        let player_data = std::fs::read(surfboard.join("common/playerData/CHU_UI_PlayerData_00_v10.srd"))
            .ok()
            .and_then(|b| SrdProject::parse(&b));

        let mut textures = HashMap::new();
        let search_dirs = [
            surfboard.join("texture"),
            surfboard.join("play/musicInfo/texture"),
            surfboard.join("play/musicInfoChara/texture"),
            surfboard.join("common/playerData/texture"),
            surfboard.join("common/texture"),
            surfboard.join("play/texture"),
            data_dir.join("dds"),
        ];

        // Load only textures actually referenced by the gameplay layers we render, keeping load
        // time fast and VRAM usage minimal.
        let mut needed: Vec<String> = Vec::new();
        let collect_layer_tex = |proj: &SrdProject, layer_names: &[&str], out: &mut Vec<String>| {
            for &lname in layer_names {
                let Some((_, layer)) = proj.find_layer(lname) else { continue };
                for cast in &layer.casts {
                    match &cast.data {
                        super::model::SrdCastData::Image(img) => {
                            for cr in img.crops0.iter().chain(img.crops1.iter()) {
                                if let Some((tn, _)) = proj.resolve_crop(*cr) {
                                    out.push(tn.to_owned());
                                }
                            }
                        }
                        super::model::SrdCastData::Slice(sl) => {
                            for cr in &sl.crops {
                                if let Some((tn, _)) = proj.resolve_crop(*cr) {
                                    out.push(tn.to_owned());
                                }
                            }
                        }
                        super::model::SrdCastData::Number(num) => {
                            for cr in &num.crops {
                                if let Some((tn, _)) = proj.resolve_crop(*cr) {
                                    out.push(tn.to_owned());
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        };

        collect_layer_tex(
            &playing_00,
            &["L_Playing_difficulty", "L_Playing_gauge", "L_Playing_gauge_stock_box", "L_Playing_music"],
            &mut needed,
        );
        if let Some(p01) = &playing_01 {
            collect_layer_tex(p01, &["L_Playing_character", "L_SkillData", "L_Playing_Avatar"], &mut needed);
        }
        if let Some(pd) = &player_data {
            collect_layer_tex(pd, &["L_Playing_player", "L_CHU_UI_Common_Rating_00"], &mut needed);
        }

        needed.sort();
        needed.dedup();

        for tex_name in needed {
            let dds_file = format!("{tex_name}.dds");
            for dir in &search_dirs {
                let path = dir.join(&dds_file);
                if path.is_file()
                    && let Ok(bytes) = std::fs::read(&path)
                        && Texture::dds_dimensions(&bytes).is_some() {
                            let cpu_tex = Arc::new(Texture::from_dds_2d(&bytes));
                            textures.insert(tex_name.clone(), GpuTexture::from_texture(cpu_tex));
                            break;
                        }
            }
        }

        Some(Self { playing_00, playing_01, player_data, textures })
    }

    /// Renders all gameplay HUD layers onto `fb` and returns screen-space text slots for GPUI.
    pub fn render(
        &self,
        fb: &mut Framebuffer,
        viewport: [f32; 4],
        state: &ChunithmHudState<'_>,
    ) -> Vec<SurfRideTextSlot> {
        let mut text_slots = Vec::new();
        let diff_crop = map_difficulty_to_srd_crop(state.difficulty);

        // 1. `L_Playing_difficulty`: top wing banners, judgment header bar, shadow, zero covers.
        if let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_difficulty") {
            let mut ov = SurfRideOverrides::default();
            ov.crop_idx0.insert("PAT_base_left".into(), diff_crop);
            ov.crop_idx0.insert("PAT_base_right".into(), diff_crop);
            ov.numbers.insert("NUM_jctirical".into(), NumberOverride::Int(u64::from(state.justice_critical)));
            ov.numbers.insert("NUM_ctirical".into(), NumberOverride::Int(u64::from(state.justice)));
            ov.numbers.insert("NUM_attack".into(), NumberOverride::Int(u64::from(state.attack)));
            ov.numbers.insert("NUM_miss".into(), NumberOverride::Int(u64::from(state.miss)));
            // `DIS_*_zero` black rects hide zero judgment counts just like the real arcade client.
            ov.visible.insert("DIS_jctirical_zero".into(), state.justice_critical == 0);
            ov.visible.insert("DIS_ctirical_zero".into(), state.justice == 0);
            ov.visible.insert("DIS_attack_zero".into(), state.attack == 0);
            ov.visible.insert("DIS_miss_zero".into(), state.miss == 0);
            render_layer(
                fb,
                &self.playing_00,
                [scene.width, scene.height],
                layer,
                Some("A_loop"),
                0.0,
                viewport,
                self,
                &ov,
                &mut text_slots,
            );
        }

        // 2. `L_Playing_gauge`: back-meter (`GrayBase`), animated gauge bar (`C_gauge_body_00` +
        //    `C_gauge_eff_00`), `DMY_Frame` art overlay, 12 stock blocks, MAX COMBO & SCORE `CNUM`.
        if let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_gauge") {
            let mut ov = SurfRideOverrides::default();
            let total_blocks = state.gauge_blocks.clamp(0.0, 12.0);
            let filled_stocks = (total_blocks.floor() as usize).min(12);
            let clear_threshold = 3usize;
            let cleared = filled_stocks >= clear_threshold;
            let bar_frac = if filled_stocks >= 12 {
                1.0
            } else {
                total_blocks.fract().clamp(0.0, 1.0)
            };
            let gauge_frame = bar_frac * 1000.0;

            // Blue bar (`0`) pre-clear, gold bar (`1`) post-clear; clipped horizontally by `bar_frac`.
            ov.crop_idx0.insert("C_gauge_body_00".into(), i32::from(cleared));
            ov.fill_ratio_x.insert("C_gauge_body_00".into(), bar_frac);
            ov.visible.insert("C_gauge_body_00".into(), bar_frac > 0.002);
            ov.visible.insert("C_gauge_eff_00".into(), bar_frac > 0.01 && bar_frac < 0.995);
            ov.visible.insert("C_gauge_body_effect".into(), false);

            // Hide result banners ("CLEAR" / "FAILED") during active gameplay.
            ov.visible.insert("C_gauge_result_txt_head".into(), false);
            ov.visible.insert("C_gauge_box_success_action_head".into(), false);
            ov.visible.insert("C_result_max_flash_head".into(), false);

            if let Some(frame) = state.frame_tex {
                ov.textures.insert("DMY_Frame".into(), TextureOverride { tex: frame, src: None });
            }

            // Configure all 12 visible stock boxes (`C_gauge_stock_ref_00..11`).
            // `C_gauge_stock_box` starts at scale 0 in `A_loop`; playing the official fill-in
            // animation at its end frame (`11.0`) scales filled blocks to `(1, 1)` cleanly.
            for i in 0..12usize {
                let rname = format!("C_gauge_stock_ref_{i:02}");
                let is_clear_zone = i >= clear_threshold;
                let is_filled = i < filled_stocks;
                if is_filled {
                    let anim_name = if is_clear_zone {
                        "A_gauge_stock_success_in"
                    } else {
                        "A_gauge_stock_normal_in"
                    };
                    ov.ref_anims.insert(rname.clone(), (anim_name.into(), 11.0));
                }
                ov.scoped_visible.insert((rname.clone(), "C_gauge_empty".into()), false);
                ov.scoped_visible.insert((rname.clone(), "C_gauge_stock_frame".into()), true);
                ov.scoped_crop_idx0
                    .insert((rname.clone(), "C_gauge_stock_frame".into()), i32::from(is_clear_zone));
                ov.scoped_visible.insert((rname.clone(), "C_gauge_stock_box".into()), is_filled);
                ov.scoped_crop_idx0
                    .insert((rname.clone(), "C_gauge_stock_box".into()), i32::from(is_clear_zone));
                ov.scoped_visible.insert((rname.clone(), "C_gauge_stock_box1".into()), false);
                // Show the little "CLEAR" flag above block index 3 (4th block, the clear boundary).
                ov.scoped_visible
                    .insert((rname.clone(), "DIS_clear_flag".into()), i == clear_threshold);
                ov.scoped_visible.insert((rname.clone(), "C_eff".into()), false);
                ov.scoped_visible.insert((rname.clone(), "NUM_Block_normal".into()), false);
                ov.scoped_visible.insert((rname.clone(), "NUM_Block_success".into()), false);
            }

            ov.numbers.insert("C_combo_num".into(), NumberOverride::Int(u64::from(state.max_combo)));
            ov.numbers.insert("C_score_num".into(), NumberOverride::Int(u64::from(state.score)));

            render_layer(
                fb,
                &self.playing_00,
                [scene.width, scene.height],
                layer,
                Some("A_gauge_up"),
                gauge_frame,
                viewport,
                self,
                &ov,
                &mut text_slots,
            );
        }

        // 3. `L_Playing_music`: speed/mirror, jacket, title/artist, level + plus, track number.
        if let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_music") {
            let mut ov = SurfRideOverrides::default();
            ov.visible.insert("DIS_sonic".into(), state.is_sonic);
            ov.visible.insert("NUM_speed".into(), !state.is_sonic);
            ov.numbers.insert(
                "NUM_speed".into(),
                NumberOverride::FixedDecimal { value: state.scroll_speed.clamp(0.5, 25.0), frac_digits: 2 },
            );
            ov.crop_idx0.insert("PAT_mirror".into(), i32::from(state.mirror));

            if let Some(jacket) = state.jacket_tex {
                ov.textures.insert("C_music_jacket_body".into(), TextureOverride { tex: jacket, src: None });
            }
            ov.texts.insert("T_music_title".into(), state.title.to_owned());
            ov.texts.insert("T_music_artist".into(), state.artist.to_owned());

            let (lvl_num, has_plus) = parse_level_display(state.level_text);
            let is_we = state.difficulty == 5;
            ov.visible.insert("C_level_nomal".into(), !is_we);
            ov.visible.insert("C_level_we".into(), is_we);
            ov.visible.insert("DIS_level_LV".into(), false);
            ov.numbers.insert("C_music_level_normal_num".into(), NumberOverride::Int(lvl_num));
            ov.visible.insert("C_plus".into(), has_plus && !is_we);
            if is_we {
                let stars = state
                    .level_text
                    .chars()
                    .find(char::is_ascii_digit)
                    .and_then(|c| c.to_digit(10))
                    .unwrap_or(1)
                    .clamp(1, 5) as i32;
                let crop_count = layer
                    .casts
                    .iter()
                    .find(|c| c.name == "C_music_box_jacket_level_box_WE_level")
                    .and_then(|c| match &c.data {
                        super::model::SrdCastData::Image(img) => Some(img.crops0.len() as i32),
                        _ => None,
                    })
                    .unwrap_or(10);
                let we_crop = if crop_count >= 10 {
                    (stars * 2 - 1).clamp(0, crop_count - 1)
                } else {
                    (stars - 1).clamp(0, (crop_count - 1).max(0))
                };
                ov.crop_idx0.insert("C_music_box_jacket_level_box_WE_level".into(), we_crop);
                ov.texts.insert("T_music_box_jacket_level_world_end".into(), state.we_attribute.to_owned());
            }
            ov.numbers.insert("C_track_num".into(), NumberOverride::Int(u64::from(state.track_number.max(1))));

            render_layer(
                fb,
                &self.playing_00,
                [scene.width, scene.height],
                layer,
                Some("A_loop"),
                0.0,
                viewport,
                self,
                &ov,
                &mut text_slots,
            );
        }

        // 4. `L_Playing_character` + `L_SkillData` (skipping `L_Playing_Avatar`!).
        if let Some(p01) = &self.playing_01
            && let Some((scene, layer)) = p01.find_layer("L_Playing_character") {
                let mut ov = SurfRideOverrides::default();
                if let Some(bust) = state.chara_bust_tex {
                    ov.textures.insert("C_character_bust".into(), TextureOverride { tex: bust, src: None });
                }
                if let Some(skill) = state.skill_tex {
                    ov.scoped_textures.insert(
                        ("LINK_ref_skill".into(), "DIS_skill".into()),
                        TextureOverride { tex: skill, src: None },
                    );
                } else if let Some(crop_idx) = state.skill_crop_idx {
                    ov.scoped_crop_idx0.insert(("LINK_ref_skill".into(), "DIS_skill".into()), crop_idx);
                } else {
                    // Explicit "none" skill hides the skill icon slot cleanly.
                    ov.scoped_visible.insert(("LINK_ref_skill".into(), "DIS_skill".into()), false);
                }
                ov.scoped_visible.insert(("LINK_ref_skill".into(), "DIS_PAT_skill_limit".into()), false);
                ov.scoped_visible.insert(("LINK_ref_skill".into(), "PAT_version".into()), false);
                ov.scoped_visible.insert(("LINK_ref_skill".into(), "C_SkillSeedData_control".into()), false);

                // Frame 20 of `A_in_1` places `C_character` cleanly at its final docked position `x = -960`.
                render_layer(
                    fb,
                    p01,
                    [scene.width, scene.height],
                    layer,
                    Some("A_in_1"),
                    20.0,
                    viewport,
                    self,
                    &ov,
                    &mut text_slots,
                );
            }

        if state.show_avatar
            && let Some(p01) = &self.playing_01
            && let Some((scene, layer)) = p01.find_layer("L_Playing_Avatar")
        {
            let ov = SurfRideOverrides::default();
            render_layer(
                fb,
                p01,
                [scene.width, scene.height],
                layer,
                Some("A_loop"),
                0.0,
                viewport,
                self,
                &ov,
                &mut text_slots,
            );
        }

        // 5. `L_Playing_player` + `L_CHU_UI_Common_Rating_00`.
        if let Some(pd) = &self.player_data
            && let Some((scene, layer)) = pd.find_layer("L_Playing_player") {
                let mut ov = SurfRideOverrides::default();
                if let Some(np) = state.nameplate_tex {
                    ov.textures.insert("C_nameplate_dummy".into(), TextureOverride { tex: np, src: None });
                }
                if let Some(trophy) = state.trophy_tex {
                    // Dual-row `608x148` trophy atlases pack the primary banner in the top `608x72`.
                    let src = (trophy.height > 100 && trophy.width >= 500).then_some((0.0, 0.0, trophy.width as f32, 72.0));
                    ov.textures.insert(
                        "C_player_character_title_rank".into(),
                        TextureOverride { tex: trophy, src },
                    );
                    ov.visible.insert("C_player_character_title_rank".into(), true);
                } else if !state.trophy_text.trim().is_empty() {
                    // Use the built-in rarity plate crop on `C_player_character_title_rank` for text trophies.
                    ov.visible.insert("C_player_character_title_rank".into(), true);
                    ov.crop_idx0.insert(
                        "C_player_character_title_rank".into(),
                        (state.trophy_rare_type as i32).clamp(0, 10),
                    );
                } else {
                    ov.visible.insert("C_player_character_title_rank".into(), false);
                }
                if let Some(icon) = state.chara_icon_tex {
                    ov.textures.insert("C_character_dmy".into(), TextureOverride { tex: icon, src: None });
                }

                ov.texts.insert("T_player_name".into(), state.player_name.to_owned());
                let team_trimmed = state.player_team.trim();
                ov.visible.insert("C_teamemblem".into(), !team_trimmed.is_empty());
                ov.texts.insert("T_team_name".into(), team_trimmed.to_owned());
                // Hide ticket/emblem/rating-up sparkle overlays for a clean chart preview.
                ov.visible.insert("C_ticket".into(), false);
                ov.visible.insert("C_emblem".into(), false);
                ov.visible.insert("C_OM_emblem".into(), false);
                ov.visible.insert("C_rating_eff_top_up".into(), false);
                ov.visible.insert("C_star".into(), false);
                ov.visible.insert("C_no_disp".into(), false);
                ov.visible.insert("C_player_level_num".into(), true);
                ov.numbers.insert("C_player_level_num".into(), NumberOverride::Int(u64::from(state.player_level)));

                // Drive `L_CHU_UI_Common_Rating_00` color tier via `A_rating_change_color`.
                let tier_frame = rating_to_color_frame(state.player_rating);
                ov.ref_anims
                    .insert("LINK_Ref_player_rating".into(), ("A_rating_change_color".into(), tier_frame));
                let r_ov = NumberOverride::FixedDecimal { value: state.player_rating.max(0.0), frac_digits: 2 };
                for num_name in [
                    "C_player_rating_num_co",
                    "C_player_rating_num_br",
                    "C_player_rating_num_si",
                    "C_player_rating_num_go",
                    "C_player_rating_num_pl",
                    "C_player_rating_num_rainbow",
                    "C_player_rating_num_kiwami",
                ] {
                    ov.scoped_numbers.insert(("LINK_Ref_player_rating".into(), num_name.into()), r_ov);
                }

                render_layer(
                    fb,
                    pd,
                    [scene.width, scene.height],
                    layer,
                    Some("A_level_disp"),
                    1.0,
                    viewport,
                    self,
                    &ov,
                    &mut text_slots,
                );
            }

        text_slots
    }
}

impl SurfRideTextureResolver for ChunithmSurfRideHud {
    fn resolve_texture(&self, name: &str) -> Option<&GpuTexture> {
        self.textures.get(name)
    }

    fn resolve_project(&self, scene_name: &str) -> Option<&SrdProject> {
        if self.playing_00.name == scene_name {
            Some(&self.playing_00)
        } else if self.playing_01.as_ref().is_some_and(|p| p.name == scene_name) {
            self.playing_01.as_ref()
        } else if self.player_data.as_ref().is_some_and(|p| p.name == scene_name) {
            self.player_data.as_ref()
        } else {
            None
        }
    }
}

/// Maps Lumina difficulty (`0..=5`) to SurfRide `PAT_base_left`/`PAT_base_right` crop indices.
/// In `CHU_UI_playing_00_v11`: 0=Basic(green), 1=Advanced(orange), 2=Expert(red), 3=Master(purple),
/// 4=Ultima(crimson/black), 5=World's End(rainbow).
#[must_use]
const fn map_difficulty_to_srd_crop(diff: usize) -> i32 {
    match diff {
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
fn parse_level_display(level_text: &str) -> (u64, bool) {
    let trimmed = level_text.trim();
    let has_plus = trimmed.ends_with('+');
    let digits: String = trimmed.chars().take_while(char::is_ascii_digit).collect();
    let num = digits.parse::<u64>().unwrap_or(14);
    (num, has_plus)
}

/// Maps CHUNITHM player rating to `L_CHU_UI_Common_Rating_00 :: A_rating_change_color` frame index.
#[must_use]
fn rating_to_color_frame(rating: f32) -> f32 {
    if rating >= 18.0 {
        10.0
    } else if rating >= 17.0 {
        9.0
    } else if rating >= 16.0 {
        8.0
    } else if rating >= 15.25 {
        7.0
    } else if rating >= 14.5 {
        6.0
    } else if rating >= 13.25 {
        5.0
    } else if rating >= 12.0 {
        4.0
    } else if rating >= 10.0 {
        3.0
    } else if rating >= 7.0 {
        2.0
    } else if rating >= 4.0 {
        1.0
    } else {
        0.0
    }
}
