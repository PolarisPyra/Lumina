//! Hit effect scenes (`CHU_EF_*.afb`), including the size variants chosen by note width.

use chunithm_acroarts::AfncScene;
use chunithm_acroarts::afnc::{AfncNodeKind, AfncTransformChannel};
use crate::assets::files::load_afb_scene;
use std::path::{Path, PathBuf};

/// Lanes of the widest note.
pub(crate) const WIDEST_NOTE_WIDTH: f64 = 16.0;

/// The static yaw [`turn_extap_background_walls_along_lane`] adds. Its angle does not change, so length and rate do not matter.
mod wall_turn {
    /// [`AfncTransformChannel::channel`](super::AfncTransformChannel::channel) of a rotation in degrees.
    pub(super) const ROTATION_CHANNEL: u32 = 1;
    pub(super) const DURATION_FRAMES: f32 = 60.0;
    pub(super) const FRAMES_PER_SECOND: f32 = 60.0;
}

/// Indices into [`EXTAP_BACKGROUND_VARIANTS`].
mod extap_background_variant {
    pub(super) const NORMAL: usize = 0;
    pub(super) const DOWN: usize = 1;
    pub(super) const CENTER: usize = 2;
    pub(super) const HORIZONTAL_LEFT: usize = 3;
    pub(super) const HORIZONTAL_RIGHT: usize = 4;
    pub(super) const HORIZONTAL_OUT: usize = 5;
    pub(super) const ROTATE_LEFT: usize = 6;
    pub(super) const ROTATE_RIGHT: usize = 7;
}

/// Official CHUNITHM gameplay hit/hold/judgment AcroArts VFX (`CHU_EF_*.afb`).
#[derive(Debug, Default)]
pub struct ChunithmEffectPack {
    pub tap_bomb: Option<AfncScene>,
    pub tap_reaction: Option<AfncScene>,
    pub tap_keybeam: Option<AfncScene>,
    pub tap_text: Option<AfncScene>,
    pub air_action_text: Option<AfncScene>,
    pub extap_note: Option<AfncScene>,
    /// `chu_ef_exbg_{nml,down,center,horizontalLeft,horizontalRight,horizontalOut,rotLeft,rotRight}`.
    pub extap_background: [Option<AfncScene>; EXTAP_BACKGROUND_VARIANT_COUNT],
    pub flick_bomb: Option<AfncScene>,
    pub flick_reaction: Option<AfncScene>,
    pub hold_keep: Option<AfncScene>,
    /// Width-matched AIR bombs `chu_ef_air_bomb_NN`, keyed by lane width.
    pub air_up_bomb: Vec<(u8, AfncScene)>,
    pub air_down_bomb: Vec<(u8, AfncScene)>,
    /// `chu_ef_airhold_section_NN.afb`: green glow and ring flashed on each held AIR-hold section.
    pub air_hold_section: Vec<(u8, AfncScene)>,
    pub air_action_end: Option<AfncScene>,
    pub air_hold_keep: Option<AfncScene>,
    /// DAMAGE note hit: lightning burst on the lane and its backdrop flash behind the deck.
    pub damage_lightning: Option<AfncScene>,
    pub damage_lightning_background: Option<AfncScene>,
    /// AIR-CRUSH hit: the ladder bar shattering (`chu_ef_airlad_bombfin`).
    pub air_crush_fin: Option<AfncScene>,
    /// The green AIR string line (`CHU_EF_Airhold_Float_v10`) shown across the screen while hands are up.
    pub air_float: Option<AfncScene>,
    /// AIR-HOLD / AIR-SLIDE end without an AIR-ACTION (`CHU_EF_Airhold_Normal_End_v10`).
    pub air_hold_end: Option<AfncScene>,
    /// Mid-hold AIR-ACTION ("AIR-BOUNCE" in the game's tutorial): judgment text, rising beam,
    /// green burst and the sonic wave (`EF_AirHold_Bounce`, `EF_AirBounce_*`, `EF_AirHold_Sonicwave`).
    pub air_bounce_text: Option<AfncScene>,
    pub air_bounce_keybeam: Option<AfncScene>,
    pub air_bounce_fin: Option<AfncScene>,
    pub air_sonicwave: Option<AfncScene>,
    /// Successful AIR-HOLD finish (`EF_AirHold_Success`, `EF_AirHold_Success_GoalLine`).
    pub air_hold_success: Option<AfncScene>,
    pub air_hold_goalline: Option<AfncScene>,
}

const SINGLE_EFFECT_FILES: [&str; 21] = [
    "CHU_EF_Tap_bomb_v10.afb",
    "CHU_EF_Tap_reaction_v10.afb",
    "CHU_EF_Tap_KeyBeam_v10.afb",
    "CHU_EF_Tap_text_v10.afb",
    "CHU_EF_Tap_textAirAction_v10.afb",
    "chu_ef_exnt_nml.afb",
    "CHU_EF_Flick_bomb_v10.afb",
    "CHU_EF_Flick_reaction_v10.afb",
    "CHU_EF_Slide_Keep_v10.afb",
    "CHU_EF_Airhold_Action_End_v10.afb",
    "CHU_EF_Airhold_Keep_v10.afb",
    "chu_ef_dmg_notes_lightning_v110.afb",
    "chu_ef_dmg_notes_lightning_bg_v110.afb",
    "chu_ef_airlad_bombfin.afb",
    "CHU_EF_Airhold_Float_v10.afb",
    "CHU_EF_Airhold_Normal_End_v10.afb",
    "CHU_EF_Airhold_Bounce_v10.afb",
    "CHU_EF_AirBounce_KeyBeam_v10.afb",
    "CHU_EF_AirBounce_BombFin_v10.afb",
    "CHU_EF_Airhold_Sonicwave01_v10.afb",
    "CHU_EF_Airhold_Success_v10.afb",
];

impl ChunithmEffectPack {
    #[must_use]
    pub fn load_from_data_directory(data_directory: &Path) -> Self {
        let directory = data_directory.join("acroarts");
        let mut jobs: Vec<(PathBuf, bool)> = Vec::with_capacity(
            SINGLE_EFFECT_FILES.len() + 1 + EXTAP_BACKGROUND_VARIANT_COUNT + AIR_BOMB_WIDTH_COUNT * 3,
        );
        for file in SINGLE_EFFECT_FILES {
            jobs.push((directory.join(file), false));
        }
        jobs.push((directory.join("CHU_EF_Airhold_Success_Goalline_v10.afb"), false));
        for variant in EXTAP_BACKGROUND_VARIANTS {
            jobs.push((
                directory.join(format!("chu_ef_exbg_{variant}.afb")),
                matches!(variant, "nml" | "down"),
            ));
        }
        for stem in ["chu_ef_air_bomb", "chu_ef_airdown_bomb", "chu_ef_airhold_section"] {
            for &w in &AIR_BOMB_WIDTHS {
                jobs.push((directory.join(format!("{stem}_{w:02}.afb")), false));
            }
        }

        let worker_count = std::thread::available_parallelism()
            .map_or(4, std::num::NonZeroUsize::get)
            .min(jobs.len())
            .max(1);
        let chunk_size = jobs.len().div_ceil(worker_count);

        let loaded: Vec<Option<AfncScene>> = std::thread::scope(|scope| {
            let mut handles = Vec::with_capacity(worker_count);
            for chunk in jobs.chunks(chunk_size) {
                handles.push(scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|(path, turn_walls)| {
                            let mut scene = load_afb_scene(path);
                            if *turn_walls
                                && let Some(scene) = scene.as_mut()
                            {
                                turn_extap_background_walls_along_lane(scene);
                            }
                            scene
                        })
                        .collect::<Vec<_>>()
                }));
            }
            let mut all = Vec::with_capacity(jobs.len());
            for handle in handles {
                if let Ok(part) = handle.join() {
                    all.extend(part);
                }
            }
            all
        });

        let mut iter = loaded.into_iter();
        let mut next = || iter.next().flatten();

        let tap_bomb = next();
        let tap_reaction = next();
        let tap_keybeam = next();
        let tap_text = next();
        let air_action_text = next();
        let extap_note = next();
        let flick_bomb = next();
        let flick_reaction = next();
        let hold_keep = next();
        let air_action_end = next();
        let air_hold_keep = next();
        let damage_lightning = next();
        let damage_lightning_background = next();
        let air_crush_fin = next();
        let air_float = next();
        let air_hold_end = next();
        let air_bounce_text = next();
        let air_bounce_keybeam = next();
        let air_bounce_fin = next();
        let air_sonicwave = next();
        let air_hold_success = next();
        let air_hold_goalline = next();
        let extap_background = std::array::from_fn(|_| next());

        let mut take_widths = || -> Vec<(u8, AfncScene)> {
            AIR_BOMB_WIDTHS
                .iter()
                .filter_map(|&w| next().map(|scene| (w, scene)))
                .collect()
        };
        let air_up_bomb = take_widths();
        let air_down_bomb = take_widths();
        let air_hold_section = take_widths();

        Self {
            tap_bomb,
            tap_reaction,
            tap_keybeam,
            tap_text,
            air_action_text,
            extap_note,
            extap_background,
            flick_bomb,
            flick_reaction,
            hold_keep,
            air_up_bomb,
            air_down_bomb,
            air_hold_section,
            air_action_end,
            air_hold_keep,
            damage_lightning,
            damage_lightning_background,
            air_crush_fin,
            air_float,
            air_hold_end,
            air_bounce_text,
            air_bounce_keybeam,
            air_bounce_fin,
            air_sonicwave,
            air_hold_success,
            air_hold_goalline,
        }
    }
}

/// Turns the streak walls of `chu_ef_exbg_nml`/`down` to run along the lane.
///
/// The scenes author each wall as a flat 220×2 sprite in the XY plane, one instance at `x = ±62`
/// (leaning `∓3°`). Cabinet footage shows the game draws them as two curtains on either side of
/// the deck that run from the judgment line up the lane: on the first frame each wall is a line of
/// dots converging on the field's vanishing point, then its height grows (`+4` scale per frame)
/// into vertical streaks. A 90° yaw on the sprite reproduces that; it is appended after the
/// authored channels so their per-channel random draws stay the same.
pub(crate) fn turn_extap_background_walls_along_lane(scene: &mut AfncScene) {
    for node in &mut scene.nodes {
        if matches!(node.kind, AfncNodeKind::Sprite3D(_)) {
            node.transform_channels.push(AfncTransformChannel {
                target_id: 0,
                mode: 0,
                channel: wall_turn::ROTATION_CHANNEL,
                duration_frames: wall_turn::DURATION_FRAMES,
                fps: wall_turn::FRAMES_PER_SECOND,
                start: [0.0, 90.0, 0.0],
                delta_or_end: [0.0; 3],
                has_end: false,
            });
        }
    }
}

const EXTAP_BACKGROUND_VARIANT_COUNT: usize = 8;
const AIR_BOMB_WIDTH_COUNT: usize = 7;
pub(crate) const EXTAP_BACKGROUND_VARIANTS: [&str; EXTAP_BACKGROUND_VARIANT_COUNT] =
    ["nml", "down", "center", "horizontalLeft", "horizontalRight", "horizontalOut", "rotLeft", "rotRight"];
const AIR_BOMB_WIDTHS: [u8; AIR_BOMB_WIDTH_COUNT] = [1, 2, 3, 4, 6, 8, 16];

/// Selects the smallest width variant `>= width`, matching `chusanApp.exe:0x00b4522f..0x00b452c8`
/// (`1, 2, 3, 4, 6, 8, 16`), and returns `(bucket_w, scene)` so callers can apply the exact
/// `width / bucket_w` horizontal scale (`0x00b45320`).
pub(crate) fn ceil_width(variants: &[(u8, AfncScene)], width: f64) -> Option<(u8, &AfncScene)> {
    let w_int = width.ceil().clamp(1.0, WIDEST_NOTE_WIDTH) as u8;
    variants
        .iter()
        .find(|&&(bw, _)| bw >= w_int)
        .map(|(bw, scene)| (*bw, scene))
}

impl ChunithmEffectPack {
    /// ExTap background variant for the note's direction.
    #[must_use]
    pub fn extap_background_for(&self, direction: chunithm_fumen::model::Direction) -> Option<&AfncScene> {
        use chunithm_fumen::model::Direction as D;
        let index = match direction {
            D::Down | D::DownLeft | D::DownRight => extap_background_variant::DOWN,
            D::Center => extap_background_variant::CENTER,
            D::Left => extap_background_variant::HORIZONTAL_LEFT,
            D::Right => extap_background_variant::HORIZONTAL_RIGHT,
            D::InOut | D::OutIn => extap_background_variant::HORIZONTAL_OUT,
            D::RotateLeft => extap_background_variant::ROTATE_LEFT,
            D::RotateRight => extap_background_variant::ROTATE_RIGHT,
            D::None | D::Auto | D::Up | D::UpLeft | D::UpRight => extap_background_variant::NORMAL,
        };
        self.extap_background[index].as_ref()
    }

    #[must_use]
    pub fn air_up_bomb_for(&self, width: f64) -> Option<(u8, &AfncScene)> {
        ceil_width(&self.air_up_bomb, width)
    }

    #[must_use]
    pub fn air_down_bomb_for(&self, width: f64) -> Option<(u8, &AfncScene)> {
        ceil_width(&self.air_down_bomb, width)
    }

    #[must_use]
    pub fn air_hold_section_for(&self, width: f64) -> Option<(u8, &AfncScene)> {
        ceil_width(&self.air_hold_section, width)
    }
}
