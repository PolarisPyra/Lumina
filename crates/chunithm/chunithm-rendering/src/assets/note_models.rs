//! Note models (`.svo`) for every lane width.

use chunithm_scenes::svo::SvoModel;
use chunithm_scenes::uvc::UvcAnimation;
use crate::assets::files::load_uvc_animation;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

/// Cached `.svo` model paired with its authored base lane width from `ModelTableRecord.bin`.
pub(crate) type SizedSvoSlot = OnceLock<Option<(Arc<SvoModel>, u32)>>;

/// Widest note, in lanes. Every note model comes in the widths 1 to this one.
pub(crate) const WIDEST_NOTE_LANES: usize = 16;

/// Slots of a table indexed by lane width, slot 0 unused.
const WIDTH_SLOT_COUNT: usize = 17;

/// Combinations of up/down, straight/tilted and normal/inverted.
const AIR_ARROW_KIND_COUNT: usize = 8;

/// Bar line models: white and the nine colours of [`ChunithmNoteModels::barline`].
const BAR_LINE_COLOUR_COUNT: usize = 10;

/// Lanes the one ground-level AirLadder bar (`ntt_airladgrd_04.svo`) is asked for.
const GROUND_BAR_BASE_WIDTH: usize = 4;

/// Lanes the one AirArch bar (`ntt_airarch_bar.svo`) is asked for.
const ARCH_BAR_BASE_WIDTH: usize = 4;

/// The `sprite_id` of [`ChunithmNoteModels::ground_cap`].
pub(crate) mod cap_sprite {
    pub(crate) const HOLD_END: u8 = 0;
    pub(crate) const SLIDE_RELAY: u8 = 1;
    pub(crate) const AIR_END: u8 = 2;
    pub(crate) const HOLD_START: u8 = 3;
    pub(crate) const SLIDE_START: u8 = 4;
    pub(crate) const TAP: u8 = 5;
    pub(crate) const FLICK: u8 = 6;
    pub(crate) const EXTAP: u8 = 7;
    pub(crate) const DAMAGE: u8 = 8;
    pub(crate) const COUNT: usize = 9;
}
/// Lock-free indexed cache of authentic CHUNITHM 3D `.svo` note/field meshes and `.uvc` animations.
#[derive(Debug)]
pub struct ChunithmNoteModels {
    svo_directory: PathBuf,
    database: Arc<chunithm_game_data::database::ChunithmDatabase>,
    models: Mutex<HashMap<String, Option<Arc<SvoModel>>>>,
    // Lock-free `[width 0..=16]` tables for hot per-note SVO lookups (zero String alloc / zero Mutex).
    ground_caps: [[SizedSvoSlot; WIDTH_SLOT_COUNT]; cap_sprite::COUNT],
    extap_noeff: [SizedSvoSlot; WIDTH_SLOT_COUNT],
    air_arrows: [[SizedSvoSlot; WIDTH_SLOT_COUNT]; AIR_ARROW_KIND_COUNT],
    air_hold_shadow: [SizedSvoSlot; WIDTH_SLOT_COUNT],
    air_hold_action: [SizedSvoSlot; WIDTH_SLOT_COUNT],
    ah_linetop: OnceLock<Option<Arc<SvoModel>>>,
    ah_linetop_pink: OnceLock<Option<Arc<SvoModel>>>,
    ah_roof_pink: [SizedSvoSlot; WIDTH_SLOT_COUNT],
    air_ladder: [SizedSvoSlot; WIDTH_SLOT_COUNT],
    air_ladder_top: [SizedSvoSlot; WIDTH_SLOT_COUNT],
    air_ladder_ground: SizedSvoSlot,
    air_arch_bar: SizedSvoSlot,
    goalline: OnceLock<Option<Arc<SvoModel>>>,
    barlines: [OnceLock<Option<Arc<SvoModel>>>; BAR_LINE_COLOUR_COUNT],
    pub uvc_extap: Option<Arc<UvcAnimation>>,
    pub uvc_damage: Option<Arc<UvcAnimation>>,
    pub uvc_airup: Option<Arc<UvcAnimation>>,
    pub uvc_ahact: Option<Arc<UvcAnimation>>,
    pub uvc_ahsdw: Option<Arc<UvcAnimation>>,
    pub uvc_airlad: Option<Arc<UvcAnimation>>,
    /// Official combo pop curve (`App/data/uvc/chu_mark_number_countup_v10.uvc`, 11f @ 60fps).
    pub uvc_combo_countup: Option<Arc<UvcAnimation>>,
}

impl ChunithmNoteModels {
    #[must_use]
    pub fn load_from_data_directory(data_directory: &Path, database: Arc<chunithm_game_data::database::ChunithmDatabase>) -> Self {
        let svo_directory = data_directory.join("svo");
        let uvc_directory = data_directory.join("uvc");
        Self {
            svo_directory,
            database,
            models: Mutex::new(HashMap::new()),
            ground_caps: std::array::from_fn(|_| std::array::from_fn(|_| OnceLock::new())),
            extap_noeff: std::array::from_fn(|_| OnceLock::new()),
            air_arrows: std::array::from_fn(|_| std::array::from_fn(|_| OnceLock::new())),
            air_hold_shadow: std::array::from_fn(|_| OnceLock::new()),
            air_hold_action: std::array::from_fn(|_| OnceLock::new()),
            ah_linetop: OnceLock::new(),
            ah_linetop_pink: OnceLock::new(),
            ah_roof_pink: std::array::from_fn(|_| OnceLock::new()),
            air_ladder: std::array::from_fn(|_| OnceLock::new()),
            air_ladder_top: std::array::from_fn(|_| OnceLock::new()),
            air_ladder_ground: OnceLock::new(),
            air_arch_bar: OnceLock::new(),
            goalline: OnceLock::new(),
            barlines: std::array::from_fn(|_| OnceLock::new()),
            uvc_extap: load_uvc_animation(&uvc_directory.join("ntt_extap_nml.uvc")).map(Arc::new),
            uvc_damage: load_uvc_animation(&uvc_directory.join("ntt_dmg.uvc")).map(Arc::new),
            uvc_airup: load_uvc_animation(&uvc_directory.join("ntt_airup.uvc")).map(Arc::new),
            uvc_ahact: load_uvc_animation(&uvc_directory.join("ntt_ahact.uvc")).map(Arc::new),
            uvc_ahsdw: load_uvc_animation(&uvc_directory.join("ntt_ahsdw.uvc")).map(Arc::new),
            uvc_airlad: load_uvc_animation(&uvc_directory.join("ntt_airlad.uvc")).map(Arc::new),
            uvc_combo_countup: load_uvc_animation(&uvc_directory.join("chu_mark_number_countup_v10.uvc")).map(Arc::new),
        }
    }

    /// Lazily loads `<data_directory>/svo/{stem}.svo` by filename stem (without `.svo`).
    #[must_use]
    pub fn get(&self, stem: &str) -> Option<Arc<SvoModel>> {
        if let Ok(guard) = self.models.lock()
            && let Some(cached) = guard.get(stem)
        {
            return cached.clone();
        }
        let path = self.svo_directory.join(format!("{stem}.svo"));
        let loaded = std::fs::read(&path)
            .ok()
            .and_then(|bytes| SvoModel::parse(&bytes))
            .map(Arc::new);
        if let Ok(mut guard) = self.models.lock() {
            guard.insert(stem.to_owned(), loaded.clone());
        }
        loaded
    }

    /// Loads `<data_directory>/svo/{stem}.svo` paired with its authored base lane width from
    /// `ModelTableRecord.bin` (`chusanApp.exe:0xb55490` / `0xb55500`).
    fn get_sized(&self, stem: &str, requested_width: usize) -> Option<(Arc<SvoModel>, u32)> {
        let model = self.get(stem)?;
        let base_width = self.database.model_base_width(stem, requested_width);
        Some((model, base_width))
    }

    /// Lock-free O(1) lookup for ground note cap `.svo` and its `ModelTableRecord` base width
    /// (`sprite_id` 0..=8, `iw` 1..=16).
    #[inline]
    #[must_use]
    pub fn ground_cap(&self, sprite_id: u8, iw: usize) -> Option<(&SvoModel, u32)> {
        let kind = usize::from(sprite_id.min(cap_sprite::DAMAGE));
        let w = iw.clamp(1, WIDEST_NOTE_LANES);
        self.ground_caps[kind][w]
            .get_or_init(|| {
                let stem = match kind {
                    0 => "ntt_holdend",
                    1 => "ntt_slideend",
                    2 => "ntt_ahtapend",
                    3 => "ntt_hold",
                    4 => "ntt_slide",
                    5 => "ntt_tap",
                    6 => "ntt_flick",
                    7 => "ntt_extap",
                    _ => "ntt_dmg",
                };
                self.get_sized(&format!("{stem}_{w:02}"), w).or_else(|| match kind {
                    1 => self.get_sized(&format!("ntt_slide_{w:02}"), w),
                    2 => self.get_sized(&format!("ntt_holdend_{w:02}"), w),
                    _ => None,
                })
            })
            .as_ref()
            .map(|(m, bw)| (m.as_ref(), *bw))
    }

    /// Lock-free O(1) lookup for air arrow `.svo` and its `ModelTableRecord` base width
    /// (`down`, `is_tilt`, `inverted`, `iw` 1..=16).
    #[inline]
    #[must_use]
    pub fn air_arrow(&self, down: bool, is_tilt: bool, inverted: bool, iw: usize) -> Option<(&SvoModel, u32)> {
        let kind = (usize::from(down) << 2) | (usize::from(is_tilt) << 1) | usize::from(inverted);
        let w = iw.clamp(1, WIDEST_NOTE_LANES);
        self.air_arrows[kind][w]
            .get_or_init(|| {
                let suffix = match (down, inverted) {
                    (false, true) => "_pnk",
                    (true, true) => "_grn",
                    _ => "",
                };
                let prefix = match (down, is_tilt) {
                    (false, false) => "ntt_airup",
                    (false, true) => "ntt_airuptilt",
                    (true, false) => "ntt_airdw",
                    (true, true) => "ntt_airdwtilt",
                };
                self.get_sized(&format!("{prefix}_{w:02}{suffix}"), w)
            })
            .as_ref()
            .map(|(m, bw)| (m.as_ref(), *bw))
    }

    /// Lock-free O(1) lookup for AirAction shadow/ladder `.svo` (`ntt_ahsdw_{01..16}`) and base width.
    #[inline]
    #[must_use]
    pub fn air_action_shadow(&self, iw: usize) -> Option<(&SvoModel, u32)> {
        let w = iw.clamp(1, WIDEST_NOTE_LANES);
        self.air_hold_shadow[w]
            .get_or_init(|| self.get_sized(&format!("ntt_ahsdw_{w:02}"), w))
            .as_ref()
            .map(|(m, bw)| (m.as_ref(), *bw))
    }

    /// Lock-free O(1) lookup for AirAction step `.svo` (`ntt_ahact_{01..16}`) and base width.
    #[inline]
    #[must_use]
    pub fn air_action(&self, iw: usize) -> Option<(&SvoModel, u32)> {
        let w = iw.clamp(1, WIDEST_NOTE_LANES);
        self.air_hold_action[w]
            .get_or_init(|| self.get_sized(&format!("ntt_ahact_{w:02}"), w))
            .as_ref()
            .map(|(m, bw)| (m.as_ref(), *bw))
    }

    /// Lock-free O(1) lookup for AirCrush bar `.svo` (`ntt_airladtop` / `ntt_airlad`) and base width.
    #[inline]
    #[must_use]
    pub fn air_crush_bar(&self, is_head: bool, iw: usize) -> Option<(&SvoModel, u32)> {
        let w = iw.clamp(1, WIDEST_NOTE_LANES);
        if is_head {
            self.air_ladder_top[w]
                .get_or_init(|| {
                    self.get_sized(&format!("ntt_airladtop_{w:02}"), w)
                        .or_else(|| self.get_sized(&format!("ntt_airlad_{w:02}"), w))
                })
                .as_ref()
                .map(|(m, bw)| (m.as_ref(), *bw))
        } else {
            self.air_ladder[w]
                .get_or_init(|| self.get_sized(&format!("ntt_airlad_{w:02}"), w))
                .as_ref()
                .map(|(m, bw)| (m.as_ref(), *bw))
        }
    }

    /// Lock-free O(1) lookup for no-effect ExTAP `.svo` (`ntt_extap_noeff_{01..16}`) and base width.
    #[inline]
    #[must_use]
    pub fn extap_noeff(&self, iw: usize) -> Option<(&SvoModel, u32)> {
        let w = iw.clamp(1, WIDEST_NOTE_LANES);
        self.extap_noeff[w]
            .get_or_init(|| self.get_sized(&format!("ntt_extap_noeff_{w:02}"), w))
            .as_ref()
            .map(|(m, bw)| (m.as_ref(), *bw))
    }

    /// Lock-free O(1) lookup for AirHold/AirSlide top cap `.svo` (`ntt_ahlinetop[_pink]`).
    #[inline]
    #[must_use]
    pub fn air_hold_line_top(&self, inverted: bool) -> Option<&SvoModel> {
        if inverted {
            self.ah_linetop_pink
                .get_or_init(|| self.get("ntt_ahlinetop_pink"))
                .as_deref()
        } else {
            self.ah_linetop
                .get_or_init(|| self.get("ntt_ahlinetop"))
                .as_deref()
        }
    }

    /// Lock-free O(1) lookup for inverted AirHold/AirSlide 3D roof `.svo` (`ntt_ahroof_{01..16}_pink`) and base width.
    #[inline]
    #[must_use]
    pub fn air_hold_roof_pink(&self, iw: usize) -> Option<(&SvoModel, u32)> {
        let w = iw.clamp(1, WIDEST_NOTE_LANES);
        self.ah_roof_pink[w]
            .get_or_init(|| self.get_sized(&format!("ntt_ahroof_{w:02}_pink"), w))
            .as_ref()
            .map(|(m, bw)| (m.as_ref(), *bw))
    }

    /// Lock-free O(1) lookup for ground-level AirLadder bar (`ntt_airladgrd_04.svo`) and base width.
    #[inline]
    #[must_use]
    pub fn air_crush_ground_bar(&self) -> Option<(&SvoModel, u32)> {
        self.air_ladder_ground
            .get_or_init(|| self.get_sized("ntt_airladgrd_04", GROUND_BAR_BASE_WIDTH))
            .as_ref()
            .map(|(m, bw)| (m.as_ref(), *bw))
    }

    /// Lock-free O(1) lookup for decorative AirArch bar (`ntt_airarch_bar.svo`) and base width.
    #[inline]
    #[must_use]
    pub fn air_arch_bar(&self) -> Option<(&SvoModel, u32)> {
        self.air_arch_bar
            .get_or_init(|| self.get_sized("ntt_airarch_bar", ARCH_BAR_BASE_WIDTH))
            .as_ref()
            .map(|(m, bw)| (m.as_ref(), *bw))
    }

    /// Lock-free O(1) lookup for `chu_goalline_v10.svo`.
    #[inline]
    #[must_use]
    pub fn goalline(&self) -> Option<&SvoModel> {
        self.goalline
            .get_or_init(|| self.get("chu_goalline_v10"))
            .as_deref()
    }

    /// Lock-free O(1) lookup for `chu_barline_{color_key}_v10.svo`.
    #[inline]
    #[must_use]
    pub fn barline(&self, color_key: &str) -> Option<&SvoModel> {
        let index = match color_key {
            "purple" => 1,
            "blue" => 2,
            "green" => 3,
            "olive" => 4,
            "orange" => 5,
            "red" => 6,
            "skyblue" => 7,
            "yellow" => 8,
            "navy" => 9,
            _ => 0,
        };
        let key = match index {
            1 => "purple",
            2 => "blue",
            3 => "green",
            4 => "olive",
            5 => "orange",
            6 => "red",
            7 => "skyblue",
            8 => "yellow",
            9 => "navy",
            _ => "white",
        };
        self.barlines[index]
            .get_or_init(|| {
                self.get(&format!("chu_barline_{key}_v10"))
                    .or_else(|| self.get("chu_barline_white_v10"))
            })
            .as_deref()
    }
}
