//! Lazily decoded UMIGURI playfield textures extracted from `UMIGURI_NEXT` (`natsukawa.una` & `core/textures`).

use std::fmt;
use std::ops::Deref;
use std::sync::{Mutex, OnceLock, PoisonError};

use margrete_model::Difficulty;

use crate::dds::Texture;
use crate::raster::GpuTexture;
use crate::settings::{FieldBgTheme, FieldLineColor};

/// A texture uploaded to the GPU from its embedded DDS bytes on first use, with a bounded mip count.
///
/// The decoded pixels are never kept in RAM: the renderer decodes them while uploading and frees the
/// upload once the texture goes unused.
pub struct LazyTexture {
    bytes: &'static [u8],
    max_mips: u8,
    gpu: OnceLock<GpuTexture>,
    cpu: OnceLock<Texture>,
}

impl LazyTexture {
    const fn new_mips(bytes: &'static [u8], max_mips: u8) -> Self {
        Self { bytes, max_mips, gpu: OnceLock::new(), cpu: OnceLock::new() }
    }

    const fn new_2d(bytes: &'static [u8]) -> Self {
        Self::new_mips(bytes, 0)
    }

    /// Reads `(width, height)` from the embedded DDS header without decoding pixel data.
    #[must_use]
    pub fn dimensions(&self) -> (u32, u32) {
        Texture::dds_dimensions(self.bytes).unwrap_or((1, 1))
    }

    /// The texture decoded into RAM, for the few places that sample it on the CPU.
    #[must_use]
    pub fn cpu(&self) -> &Texture {
        self.cpu.get_or_init(|| Texture::from_dds_2d(self.bytes))
    }
}

impl Deref for LazyTexture {
    type Target = GpuTexture;

    fn deref(&self) -> &GpuTexture {
        self.gpu.get_or_init(|| GpuTexture::from_static_dds(self.bytes, usize::from(self.max_mips)))
    }
}

impl fmt::Debug for LazyTexture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LazyTexture").field("max_mips", &self.max_mips).finish_non_exhaustive()
    }
}

/// The GPU texture for embedded DDS `bytes`, created once per `(bytes, max_mips)`.
fn static_gpu(bytes: &'static [u8], max_mips: usize) -> &'static GpuTexture {
    static CACHE: Mutex<Vec<(usize, usize, &'static GpuTexture)>> = Mutex::new(Vec::new());
    let key = bytes.as_ptr() as usize;
    let mut cache = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(&(_, _, tex)) = cache.iter().find(|&&(k, m, _)| k == key && m == max_mips) {
        return tex;
    }
    let tex: &'static GpuTexture = Box::leak(Box::new(GpuTexture::from_static_dds(bytes, max_mips)));
    cache.push((key, max_mips, tex));
    tex
}

/// The dynamic HUD sprites (score, combo, judgment counts, gauge) as rectangles of `txPlayerHeader.dds`.
#[derive(Debug)]
pub(crate) struct HudDynamicAtlas {
    pub tex: &'static GpuTexture,
    pub gauge_bar_clear: (f32, f32, f32, f32),
    pub gauge_bar_failed: (f32, f32, f32, f32),
    pub gauge_bar_grid: (f32, f32, f32, f32),
    pub gauge_block_failed_fg: (f32, f32, f32, f32),
    pub gauge_block_clear_fg: (f32, f32, f32, f32),
    pub frame_comma: (f32, f32, f32, f32),
    pub judge_dot: (f32, f32, f32, f32),
    pub num_frame: [(f32, f32, f32, f32); 10],
    pub num_judge: [(f32, f32, f32, f32); 10],
    pub num_block: [(f32, f32, f32, f32); 10],
}

impl HudDynamicAtlas {
    #[expect(clippy::cast_precision_loss, reason = "small atlas coordinates <= 2048 fit exactly in f32")]
    fn new(tex: &'static GpuTexture) -> Self {
        const SRC_NUM_FRAME: [(u32, u32); 10] = [
            (317, 1496),
            (349, 1496),
            (381, 1496),
            (413, 1496),
            (445, 1496),
            (477, 1496),
            (285, 1496),
            (253, 1496),
            (221, 1496),
            (189, 1496),
        ];
        const SRC_NUM_JUDGE: [(u32, u32); 10] = [
            (1904, 869),
            (1958, 893),
            (1940, 893),
            (1922, 893),
            (1862, 902),
            (1866, 280),
            (1904, 893),
            (2026, 901),
            (2008, 901),
            (1883, 897),
        ];
        const SRC_NUM_BLOCK: [(u32, u32); 10] = [
            (2024, 336),
            (2021, 423),
            (2021, 455),
            (2021, 487),
            (2021, 519),
            (2021, 551),
            (2021, 583),
            (509, 1496),
            (537, 1496),
            (2021, 391),
        ];
        let rect = |src: (u32, u32, u32, u32)| (src.0 as f32, src.1 as f32, src.2 as f32, src.3 as f32);
        Self {
            tex,
            gauge_bar_clear: rect((1168, 290, 544, 40)),
            gauge_bar_failed: rect((1168, 338, 544, 40)),
            gauge_bar_grid: rect((1168, 238, 546, 44)),
            gauge_block_failed_fg: rect((1964, 218, 70, 48)),
            gauge_block_clear_fg: rect((1966, 162, 70, 48)),
            frame_comma: rect((2021, 615, 12, 30)),
            judge_dot: rect((2008, 875, 4, 16)),
            num_frame: SRC_NUM_FRAME.map(|(x, y)| rect((x, y, 24, 30))),
            num_judge: SRC_NUM_JUDGE.map(|(x, y)| rect((x, y, 10, 16))),
            num_block: SRC_NUM_BLOCK.map(|(x, y)| rect((x, y, 20, 24))),
        }
    }
}

/// All lazily decoded playfield, note, judgment, combo, and hit-effect textures.
///
/// The static field and HUD textures (`field_bg_*`, `field_line_*`, `field_wall`, `player_header`,
/// `hud_frame`, `dummy_jacket`) come from the `decode_*` helpers instead.
#[derive(Debug)]
pub struct UmiguriAssets {
    // Field
    pub judge_line: LazyTexture,

    // Ground notes & long bodies
    pub tap: LazyTexture,
    pub hold_bg: LazyTexture,
    pub slide_bg: LazyTexture,
    pub slide_active: LazyTexture,
    pub slide_center: LazyTexture,
    pub ex_tap_effect: LazyTexture,

    // Air arrows
    pub air_up: LazyTexture,
    pub air_up_r: LazyTexture,
    pub air_down: LazyTexture,
    pub air_down_r: LazyTexture,
    pub air_up_fx: LazyTexture,
    pub air_up_fx_r: LazyTexture,
    pub air_down_fx: LazyTexture,
    pub air_down_fx_r: LazyTexture,

    // Air hold / slide / action / crush
    pub air_hold_center: LazyTexture,
    pub air_hold_center_r: LazyTexture,
    pub air_hold_cover: LazyTexture,
    pub air_hold_cover_r: LazyTexture,
    pub air_hold_judge_line: LazyTexture,
    pub air_hold_position_line: LazyTexture,
    pub air_hold_grid: LazyTexture,
    pub air_action_box: LazyTexture,
    pub air_action_fx_top: LazyTexture,
    pub air_action_fx_bottom: LazyTexture,
    pub air_trace: LazyTexture,
    pub air_crush_box: LazyTexture,
    pub air_crush_top0: LazyTexture,
    pub air_crush_top1: LazyTexture,
    pub air_crush_effect: LazyTexture,

    // Judgments & on-field combo
    pub judge_answer: LazyTexture,
    pub combo_font: LazyTexture,
    pub combo_chain_font: LazyTexture,

    // Hit & sustain FX
    pub fx_tap_bg: LazyTexture,
    pub fx_tap_core: LazyTexture,
    pub fx_tap_glowing: LazyTexture,
    pub fx_tap_ring: LazyTexture,
    pub fx_tap_wave: LazyTexture,
    pub fx_ex_tap_front: LazyTexture,
    pub fx_ex_tap_bg_line: LazyTexture,
    pub fx_flick: LazyTexture,
    pub fx_slide_thunder: LazyTexture,
    pub fx_air: LazyTexture,
    pub fx_air_aurora: LazyTexture,
    pub fx_air_aurora_color: LazyTexture,
    pub fx_air_action_ring: LazyTexture,
    pub fx_air_action_feedback: LazyTexture,
    pub fx_air_action_end: LazyTexture,
    pub fx_air_action_end_blur: LazyTexture,
    pub fx_air_crush: LazyTexture,
    pub fx_air_crush_break: LazyTexture,
    pub fx_damage: LazyTexture,
    pub fx_damage_front: LazyTexture,
    pub fx_damage_thunder: LazyTexture,
    pub fx_star: LazyTexture,
    pub fx_ball: LazyTexture,

    // Dynamic HUD sprite rectangles in `txPlayerHeader.dds`.
    hud_dynamic: OnceLock<HudDynamicAtlas>,
}

static ASSETS: OnceLock<UmiguriAssets> = OnceLock::new();

impl UmiguriAssets {
    /// Returns the process-wide lazily decoded UMIGURI texture atlas set.
    #[must_use]
    pub fn get() -> &'static Self {
        ASSETS.get_or_init(Self::load)
    }

    /// The selected field background (with 4 mip levels for bilinear filtering).
    #[must_use]
    pub(crate) fn decode_field_bg(theme: FieldBgTheme, difficulty: Difficulty) -> &'static GpuTexture {
        let bytes: &[u8] = match theme {
            FieldBgTheme::Auto => {
                if difficulty == Difficulty::WorldsEnd {
                    include_bytes!("../assets/textures/fieldBgDark.dds")
                } else {
                    include_bytes!("../assets/textures/fieldBgNext.dds")
                }
            }
            FieldBgTheme::Next => include_bytes!("../assets/textures/fieldBgNext.dds"),
            FieldBgTheme::Blue => include_bytes!("../assets/textures/fieldBgBlue.dds"),
            FieldBgTheme::Dark => include_bytes!("../assets/textures/fieldBgDark.dds"),
        };
        static_gpu(bytes, 4)
    }

    /// The selected field divider line texture.
    #[must_use]
    pub(crate) fn decode_field_line(color: FieldLineColor, difficulty: Difficulty) -> &'static GpuTexture {
        let bytes: &[u8] = match color {
            FieldLineColor::Auto => {
                if difficulty == Difficulty::WorldsEnd {
                    include_bytes!("../assets/textures/txFieldLineBlue.dds")
                } else {
                    include_bytes!("../assets/textures/txFieldLinePurple.dds")
                }
            }
            FieldLineColor::Purple => include_bytes!("../assets/textures/txFieldLinePurple.dds"),
            FieldLineColor::Blue => include_bytes!("../assets/textures/txFieldLineBlue.dds"),
            FieldLineColor::White => include_bytes!("../assets/textures/txFieldLineWhite.dds"),
            FieldLineColor::Green => include_bytes!("../assets/textures/txFieldLineGreen.dds"),
            FieldLineColor::Lime => include_bytes!("../assets/textures/txFieldLineLime.dds"),
            FieldLineColor::Orange => include_bytes!("../assets/textures/txFieldLineOrange.dds"),
            FieldLineColor::Red => include_bytes!("../assets/textures/txFieldLineRed.dds"),
            FieldLineColor::Skyblue => include_bytes!("../assets/textures/txFieldLineSkyblue.dds"),
            FieldLineColor::Yellow => include_bytes!("../assets/textures/txFieldLineYellow.dds"),
        };
        static_gpu(bytes, 0)
    }

    /// `txFieldWall.dds` (with 4 mip levels).
    #[must_use]
    pub(crate) fn decode_field_wall() -> &'static GpuTexture {
        static_gpu(include_bytes!("../assets/textures/txFieldWall.dds"), 4)
    }

    /// `txPlayerHeader.dds`, the HUD sprite sheet.
    #[must_use]
    pub(crate) fn decode_player_header() -> &'static GpuTexture {
        static_gpu(include_bytes!("../assets/textures/txPlayerHeader.dds"), 0)
    }

    /// Rectangles of the dynamic HUD sprites in [`Self::decode_player_header`].
    #[must_use]
    pub(crate) fn hud_dynamic(&self) -> &HudDynamicAtlas {
        self.hud_dynamic.get_or_init(|| HudDynamicAtlas::new(Self::decode_player_header()))
    }

    /// `frame0000.dds`, the HUD center frame.
    #[must_use]
    pub(crate) fn decode_hud_frame() -> &'static GpuTexture {
        static_gpu(include_bytes!("../assets/textures/frame0000.dds"), 0)
    }

    /// `txDummyJacket.dds`, shown when the song has no jacket.
    #[must_use]
    pub(crate) fn decode_dummy_jacket() -> &'static GpuTexture {
        static_gpu(include_bytes!("../assets/textures/txDummyJacket.dds"), 0)
    }

    fn load() -> Self {
        Self {
            // Clamped 3D atlases: draws cap LOD at 2 (`min(2)`).
            judge_line: LazyTexture::new_mips(include_bytes!("../assets/textures/txJudgeLine.dds"), 2),
            tap: LazyTexture::new_mips(include_bytes!("../assets/textures/txTap.dds"), 2),
            air_up: LazyTexture::new_mips(include_bytes!("../assets/textures/txAirUp.dds"), 2),
            air_up_r: LazyTexture::new_mips(include_bytes!("../assets/textures/txAirUpR.dds"), 2),
            air_down: LazyTexture::new_mips(include_bytes!("../assets/textures/txAirDown.dds"), 2),
            air_down_r: LazyTexture::new_mips(include_bytes!("../assets/textures/txAirDownR.dds"), 2),
            air_hold_cover: LazyTexture::new_mips(include_bytes!("../assets/textures/txAirHoldCover.dds"), 2),
            air_hold_cover_r: LazyTexture::new_mips(include_bytes!("../assets/textures/txAirHoldCoverR.dds"), 2),
            air_action_box: LazyTexture::new_mips(include_bytes!("../assets/textures/txAirActionBox.dds"), 2),
            air_crush_box: LazyTexture::new_mips(include_bytes!("../assets/textures/txAirCrushBox.dds"), 2),
            air_crush_top0: LazyTexture::new_mips(include_bytes!("../assets/textures/txAirCrushTop0.dds"), 2),
            air_crush_top1: LazyTexture::new_mips(include_bytes!("../assets/textures/txAirCrushTop1.dds"), 2),

            // Tiled 3D textures: draws cap LOD at 3 (`min(3)`).
            hold_bg: LazyTexture::new_mips(include_bytes!("../assets/textures/txHoldBg.dds"), 3),
            slide_bg: LazyTexture::new_mips(include_bytes!("../assets/textures/txSlideBg.dds"), 3),
            slide_active: LazyTexture::new_mips(include_bytes!("../assets/textures/txSlideActive.dds"), 3),
            slide_center: LazyTexture::new_mips(include_bytes!("../assets/textures/txSlideCenter.dds"), 3),
            air_hold_center: LazyTexture::new_mips(include_bytes!("../assets/textures/txAirHoldCenter.dds"), 3),
            air_hold_center_r: LazyTexture::new_mips(include_bytes!("../assets/textures/txAirHoldCenterR.dds"), 3),
            air_hold_judge_line: LazyTexture::new_mips(include_bytes!("../assets/textures/txAirHoldJudgeLine.dds"), 3),
            air_hold_position_line: LazyTexture::new_mips(include_bytes!("../assets/textures/txAirHoldPositionLine.dds"), 3),
            air_hold_grid: LazyTexture::new_mips(include_bytes!("../assets/textures/txAirHoldGrid.dds"), 3),
            air_trace: LazyTexture::new_mips(include_bytes!("../assets/textures/txAirTrace.dds"), 3),

            // 2D / additive FX / popups / fonts: no mipmaps needed (saves 33% RAM per texture).
            ex_tap_effect: LazyTexture::new_2d(include_bytes!("../assets/textures/txExTapEffect.dds")),
            air_up_fx: LazyTexture::new_2d(include_bytes!("../assets/textures/txAirUpFx.dds")),
            air_up_fx_r: LazyTexture::new_2d(include_bytes!("../assets/textures/txAirUpFxR.dds")),
            air_down_fx: LazyTexture::new_2d(include_bytes!("../assets/textures/txAirDownFx.dds")),
            air_down_fx_r: LazyTexture::new_2d(include_bytes!("../assets/textures/txAirDownFxR.dds")),
            air_action_fx_top: LazyTexture::new_2d(include_bytes!("../assets/textures/txAirActionEffectTop.dds")),
            air_action_fx_bottom: LazyTexture::new_2d(include_bytes!("../assets/textures/txAirActionEffectBottom.dds")),
            air_crush_effect: LazyTexture::new_2d(include_bytes!("../assets/textures/txAirCrushEffect.dds")),

            judge_answer: LazyTexture::new_2d(include_bytes!("../assets/textures/txJudgeAnswer.dds")),
            combo_font: LazyTexture::new_2d(include_bytes!("../assets/textures/txComboFont.dds")),
            combo_chain_font: LazyTexture::new_2d(include_bytes!("../assets/textures/txComboChainFont.dds")),

            fx_tap_bg: LazyTexture::new_2d(include_bytes!("../assets/textures/fxTapBg.dds")),
            fx_tap_core: LazyTexture::new_2d(include_bytes!("../assets/textures/fxTapCore.dds")),
            fx_tap_glowing: LazyTexture::new_2d(include_bytes!("../assets/textures/fxTapGlowing.dds")),
            fx_tap_ring: LazyTexture::new_2d(include_bytes!("../assets/textures/fxTapRing.dds")),
            fx_tap_wave: LazyTexture::new_2d(include_bytes!("../assets/textures/fxTapWave.dds")),
            fx_ex_tap_front: LazyTexture::new_2d(include_bytes!("../assets/textures/fxExTapFront.dds")),
            fx_ex_tap_bg_line: LazyTexture::new_2d(include_bytes!("../assets/textures/fxExTapBgLine.dds")),
            fx_flick: LazyTexture::new_2d(include_bytes!("../assets/textures/fxFlick.dds")),
            fx_slide_thunder: LazyTexture::new_2d(include_bytes!("../assets/textures/fxSlideThunder.dds")),
            fx_air: LazyTexture::new_2d(include_bytes!("../assets/textures/fxAir.dds")),
            fx_air_aurora: LazyTexture::new_2d(include_bytes!("../assets/textures/fxAirAurora.dds")),
            fx_air_aurora_color: LazyTexture::new_2d(include_bytes!("../assets/textures/fxAirAuroraColor.dds")),
            fx_air_action_ring: LazyTexture::new_2d(include_bytes!("../assets/textures/fxAirActionRing.dds")),
            fx_air_action_feedback: LazyTexture::new_2d(include_bytes!("../assets/textures/fxAirActionFeedback.dds")),
            fx_air_action_end: LazyTexture::new_2d(include_bytes!("../assets/textures/fxAirActionEnd.dds")),
            fx_air_action_end_blur: LazyTexture::new_2d(include_bytes!("../assets/textures/fxAirActionEndBlur.dds")),
            fx_air_crush: LazyTexture::new_2d(include_bytes!("../assets/textures/fxAirCrush.dds")),
            fx_air_crush_break: LazyTexture::new_2d(include_bytes!("../assets/textures/fxAirCrushBreak.dds")),
            fx_damage: LazyTexture::new_2d(include_bytes!("../assets/textures/fxDamage.dds")),
            fx_damage_front: LazyTexture::new_2d(include_bytes!("../assets/textures/fxDamageFront.dds")),
            fx_damage_thunder: LazyTexture::new_2d(include_bytes!("../assets/textures/fxDamageThunder.dds")),
            fx_star: LazyTexture::new_2d(include_bytes!("../assets/textures/fxStar.dds")),
            fx_ball: LazyTexture::new_2d(include_bytes!("../assets/textures/fxBall.dds")),

            hud_dynamic: OnceLock::new(),
        }
    }
}
