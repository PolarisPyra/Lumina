//! Lazily decoded UMIGURI playfield textures extracted from `UMIGURI_NEXT` (`natsukawa.una` & `core/textures`).

use std::fmt;
use std::ops::Deref;
use std::sync::{Mutex, OnceLock, PoisonError};

use chunithm_charting::model::Difficulty;

use lumina_graphics::dds::Texture;
use lumina_graphics::raster::GpuTexture;
use lumina_play_settings::{FieldBackgroundTheme, FieldLineColor};

/// Mip levels below the base of a texture that is drawn without mip mapping.
const NO_MIP_LEVELS: usize = 0;

/// Mip levels below the base of the field background and of the field wall.
const FIELD_MIP_LEVELS: usize = 4;

/// Mip levels below the base of the clamped 3D atlases: draws cap LOD at 2 (`min(2)`).
const CLAMPED_ATLAS_MIP_LEVELS: u8 = 2;

/// Mip levels below the base of the tiled 3D textures: draws cap LOD at 3 (`min(3)`).
const TILED_TEXTURE_MIP_LEVELS: u8 = 3;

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
    if let Some(&(_, _, texture)) = cache.iter().find(|&&(k, m, _)| k == key && m == max_mips) {
        return texture;
    }
    let texture: &'static GpuTexture = Box::leak(Box::new(GpuTexture::from_static_dds(bytes, max_mips)));
    cache.push((key, max_mips, texture));
    texture
}

/// The dynamic HUD sprites (score, combo, judgment counts, gauge) as rectangles of `txPlayerHeader.dds`.
#[derive(Debug)]
pub(crate) struct HudDynamicAtlas {
    pub texture: &'static GpuTexture,
    pub gauge_bar_clear: (f32, f32, f32, f32),
    pub gauge_bar_failed: (f32, f32, f32, f32),
    pub gauge_bar_grid: (f32, f32, f32, f32),
    pub gauge_block_failed_foreground: (f32, f32, f32, f32),
    pub gauge_block_clear_foreground: (f32, f32, f32, f32),
    pub frame_comma: (f32, f32, f32, f32),
    pub judge_dot: (f32, f32, f32, f32),
    pub frame_digits: [(f32, f32, f32, f32); 10],
    pub judge_digits: [(f32, f32, f32, f32); 10],
    pub block_digits: [(f32, f32, f32, f32); 10],
}

impl HudDynamicAtlas {
    #[expect(clippy::cast_precision_loss, reason = "small atlas coordinates <= 2048 fit exactly in f32")]
    fn new(texture: &'static GpuTexture) -> Self {
        const SOURCE_FRAME_DIGITS: [(u32, u32); 10] = [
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
        const SOURCE_JUDGE_DIGITS: [(u32, u32); 10] = [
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
        const SOURCE_BLOCK_DIGITS: [(u32, u32); 10] = [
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
        // Sprites as `(x, y, width, height)` and the sizes of the digits above, in texels.
        const SOURCE_GAUGE_BAR_CLEAR: (u32, u32, u32, u32) = (1168, 290, 544, 40);
        const SOURCE_GAUGE_BAR_FAILED: (u32, u32, u32, u32) = (1168, 338, 544, 40);
        const SOURCE_GAUGE_BAR_GRID: (u32, u32, u32, u32) = (1168, 238, 546, 44);
        const SOURCE_GAUGE_BLOCK_FAILED: (u32, u32, u32, u32) = (1964, 218, 70, 48);
        const SOURCE_GAUGE_BLOCK_CLEAR: (u32, u32, u32, u32) = (1966, 162, 70, 48);
        const SOURCE_FRAME_COMMA: (u32, u32, u32, u32) = (2021, 615, 12, 30);
        const SOURCE_JUDGE_DOT: (u32, u32, u32, u32) = (2008, 875, 4, 16);
        const FRAME_DIGIT_WIDTH: u32 = 24;
        const FRAME_DIGIT_HEIGHT: u32 = 30;
        const JUDGE_DIGIT_WIDTH: u32 = 10;
        const JUDGE_DIGIT_HEIGHT: u32 = 16;
        const BLOCK_DIGIT_WIDTH: u32 = 20;
        const BLOCK_DIGIT_HEIGHT: u32 = 24;
        let rectangle = |source: (u32, u32, u32, u32)| (source.0 as f32, source.1 as f32, source.2 as f32, source.3 as f32);
        Self {
            texture,
            gauge_bar_clear: rectangle(SOURCE_GAUGE_BAR_CLEAR),
            gauge_bar_failed: rectangle(SOURCE_GAUGE_BAR_FAILED),
            gauge_bar_grid: rectangle(SOURCE_GAUGE_BAR_GRID),
            gauge_block_failed_foreground: rectangle(SOURCE_GAUGE_BLOCK_FAILED),
            gauge_block_clear_foreground: rectangle(SOURCE_GAUGE_BLOCK_CLEAR),
            frame_comma: rectangle(SOURCE_FRAME_COMMA),
            judge_dot: rectangle(SOURCE_JUDGE_DOT),
            frame_digits: SOURCE_FRAME_DIGITS.map(|(x, y)| rectangle((x, y, FRAME_DIGIT_WIDTH, FRAME_DIGIT_HEIGHT))),
            judge_digits: SOURCE_JUDGE_DIGITS.map(|(x, y)| rectangle((x, y, JUDGE_DIGIT_WIDTH, JUDGE_DIGIT_HEIGHT))),
            block_digits: SOURCE_BLOCK_DIGITS.map(|(x, y)| rectangle((x, y, BLOCK_DIGIT_WIDTH, BLOCK_DIGIT_HEIGHT))),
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
    pub hold_background: LazyTexture,
    pub slide_background: LazyTexture,
    pub slide_active: LazyTexture,
    pub slide_center: LazyTexture,
    pub ex_tap_effect: LazyTexture,

    // Air arrows
    pub air_up: LazyTexture,
    pub air_up_r: LazyTexture,
    pub air_down: LazyTexture,
    pub air_down_r: LazyTexture,
    pub air_up_effect: LazyTexture,
    pub air_up_effect_r: LazyTexture,
    pub air_down_effect: LazyTexture,
    pub air_down_effect_r: LazyTexture,

    // Air hold / slide / action / crush
    pub air_hold_center: LazyTexture,
    pub air_hold_center_r: LazyTexture,
    pub air_hold_cover: LazyTexture,
    pub air_hold_cover_r: LazyTexture,
    pub air_hold_judge_line: LazyTexture,
    pub air_hold_position_line: LazyTexture,
    pub air_hold_grid: LazyTexture,
    pub air_action_box: LazyTexture,
    pub air_action_effect_top: LazyTexture,
    pub air_action_effect_bottom: LazyTexture,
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
    pub effect_tap_background: LazyTexture,
    pub effect_tap_core: LazyTexture,
    pub effect_tap_glowing: LazyTexture,
    pub effect_tap_ring: LazyTexture,
    pub effect_tap_wave: LazyTexture,
    pub effect_ex_tap_front: LazyTexture,
    pub effect_ex_tap_background_line: LazyTexture,
    pub effect_flick: LazyTexture,
    pub effect_slide_thunder: LazyTexture,
    pub effect_air: LazyTexture,
    pub effect_air_aurora: LazyTexture,
    pub effect_air_aurora_color: LazyTexture,
    pub effect_air_action_ring: LazyTexture,
    pub effect_air_action_feedback: LazyTexture,
    pub effect_air_action_end: LazyTexture,
    pub effect_air_action_end_blur: LazyTexture,
    pub effect_air_crush: LazyTexture,
    pub effect_air_crush_break: LazyTexture,
    pub effect_damage: LazyTexture,
    pub effect_damage_front: LazyTexture,
    pub effect_damage_thunder: LazyTexture,
    pub effect_star: LazyTexture,
    pub effect_ball: LazyTexture,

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
    pub(crate) fn decode_field_background(theme: FieldBackgroundTheme, difficulty: Difficulty) -> &'static GpuTexture {
        let bytes: &[u8] = match theme {
            FieldBackgroundTheme::Auto => {
                if difficulty == Difficulty::WorldsEnd {
                    include_bytes!("../../assets/textures/fieldBgDark.dds")
                } else {
                    include_bytes!("../../assets/textures/fieldBgNext.dds")
                }
            }
            FieldBackgroundTheme::Next => include_bytes!("../../assets/textures/fieldBgNext.dds"),
            FieldBackgroundTheme::Blue => include_bytes!("../../assets/textures/fieldBgBlue.dds"),
            FieldBackgroundTheme::Dark => include_bytes!("../../assets/textures/fieldBgDark.dds"),
        };
        static_gpu(bytes, FIELD_MIP_LEVELS)
    }

    /// The selected field divider line texture.
    #[must_use]
    pub(crate) fn decode_field_line(color: FieldLineColor, difficulty: Difficulty) -> &'static GpuTexture {
        let bytes: &[u8] = match color {
            FieldLineColor::Auto => {
                if difficulty == Difficulty::WorldsEnd {
                    include_bytes!("../../assets/textures/txFieldLineBlue.dds")
                } else {
                    include_bytes!("../../assets/textures/txFieldLinePurple.dds")
                }
            }
            FieldLineColor::Purple => include_bytes!("../../assets/textures/txFieldLinePurple.dds"),
            FieldLineColor::Blue => include_bytes!("../../assets/textures/txFieldLineBlue.dds"),
            FieldLineColor::White => include_bytes!("../../assets/textures/txFieldLineWhite.dds"),
            FieldLineColor::Green => include_bytes!("../../assets/textures/txFieldLineGreen.dds"),
            FieldLineColor::Lime => include_bytes!("../../assets/textures/txFieldLineLime.dds"),
            FieldLineColor::Orange => include_bytes!("../../assets/textures/txFieldLineOrange.dds"),
            FieldLineColor::Red => include_bytes!("../../assets/textures/txFieldLineRed.dds"),
            FieldLineColor::Skyblue => include_bytes!("../../assets/textures/txFieldLineSkyblue.dds"),
            FieldLineColor::Yellow => include_bytes!("../../assets/textures/txFieldLineYellow.dds"),
        };
        static_gpu(bytes, NO_MIP_LEVELS)
    }

    /// `txFieldWall.dds` (with mip levels).
    #[must_use]
    pub(crate) fn decode_field_wall() -> &'static GpuTexture {
        static_gpu(include_bytes!("../../assets/textures/txFieldWall.dds"), FIELD_MIP_LEVELS)
    }

    /// `txPlayerHeader.dds`, the HUD sprite sheet.
    #[must_use]
    pub(crate) fn decode_player_header() -> &'static GpuTexture {
        static_gpu(include_bytes!("../../assets/textures/txPlayerHeader.dds"), NO_MIP_LEVELS)
    }

    /// Rectangles of the dynamic HUD sprites in [`Self::decode_player_header`].
    #[must_use]
    pub(crate) fn hud_dynamic(&self) -> &HudDynamicAtlas {
        self.hud_dynamic.get_or_init(|| HudDynamicAtlas::new(Self::decode_player_header()))
    }

    /// `frame0000.dds`, the HUD center frame.
    #[must_use]
    pub(crate) fn decode_hud_frame() -> &'static GpuTexture {
        static_gpu(include_bytes!("../../assets/textures/frame0000.dds"), NO_MIP_LEVELS)
    }

    /// `txDummyJacket.dds`, shown when the song has no jacket.
    #[must_use]
    pub(crate) fn decode_dummy_jacket() -> &'static GpuTexture {
        static_gpu(include_bytes!("../../assets/textures/txDummyJacket.dds"), NO_MIP_LEVELS)
    }

    fn load() -> Self {
        Self {
            // Clamped 3D atlases: draws cap LOD.
            judge_line: LazyTexture::new_mips(include_bytes!("../../assets/textures/txJudgeLine.dds"), CLAMPED_ATLAS_MIP_LEVELS),
            tap: LazyTexture::new_mips(include_bytes!("../../assets/textures/txTap.dds"), CLAMPED_ATLAS_MIP_LEVELS),
            air_up: LazyTexture::new_mips(include_bytes!("../../assets/textures/txAirUp.dds"), CLAMPED_ATLAS_MIP_LEVELS),
            air_up_r: LazyTexture::new_mips(include_bytes!("../../assets/textures/txAirUpR.dds"), CLAMPED_ATLAS_MIP_LEVELS),
            air_down: LazyTexture::new_mips(include_bytes!("../../assets/textures/txAirDown.dds"), CLAMPED_ATLAS_MIP_LEVELS),
            air_down_r: LazyTexture::new_mips(include_bytes!("../../assets/textures/txAirDownR.dds"), CLAMPED_ATLAS_MIP_LEVELS),
            air_hold_cover: LazyTexture::new_mips(include_bytes!("../../assets/textures/txAirHoldCover.dds"), CLAMPED_ATLAS_MIP_LEVELS),
            air_hold_cover_r: LazyTexture::new_mips(include_bytes!("../../assets/textures/txAirHoldCoverR.dds"), CLAMPED_ATLAS_MIP_LEVELS),
            air_action_box: LazyTexture::new_mips(include_bytes!("../../assets/textures/txAirActionBox.dds"), CLAMPED_ATLAS_MIP_LEVELS),
            air_crush_box: LazyTexture::new_mips(include_bytes!("../../assets/textures/txAirCrushBox.dds"), CLAMPED_ATLAS_MIP_LEVELS),
            air_crush_top0: LazyTexture::new_mips(include_bytes!("../../assets/textures/txAirCrushTop0.dds"), CLAMPED_ATLAS_MIP_LEVELS),
            air_crush_top1: LazyTexture::new_mips(include_bytes!("../../assets/textures/txAirCrushTop1.dds"), CLAMPED_ATLAS_MIP_LEVELS),

            // Tiled 3D textures: draws cap LOD.
            hold_background: LazyTexture::new_mips(include_bytes!("../../assets/textures/txHoldBg.dds"), TILED_TEXTURE_MIP_LEVELS),
            slide_background: LazyTexture::new_mips(include_bytes!("../../assets/textures/txSlideBg.dds"), TILED_TEXTURE_MIP_LEVELS),
            slide_active: LazyTexture::new_mips(include_bytes!("../../assets/textures/txSlideActive.dds"), TILED_TEXTURE_MIP_LEVELS),
            slide_center: LazyTexture::new_mips(include_bytes!("../../assets/textures/txSlideCenter.dds"), TILED_TEXTURE_MIP_LEVELS),
            air_hold_center: LazyTexture::new_mips(include_bytes!("../../assets/textures/txAirHoldCenter.dds"), TILED_TEXTURE_MIP_LEVELS),
            air_hold_center_r: LazyTexture::new_mips(include_bytes!("../../assets/textures/txAirHoldCenterR.dds"), TILED_TEXTURE_MIP_LEVELS),
            air_hold_judge_line: LazyTexture::new_mips(include_bytes!("../../assets/textures/txAirHoldJudgeLine.dds"), TILED_TEXTURE_MIP_LEVELS),
            air_hold_position_line: LazyTexture::new_mips(include_bytes!("../../assets/textures/txAirHoldPositionLine.dds"), TILED_TEXTURE_MIP_LEVELS),
            air_hold_grid: LazyTexture::new_mips(include_bytes!("../../assets/textures/txAirHoldGrid.dds"), TILED_TEXTURE_MIP_LEVELS),
            air_trace: LazyTexture::new_mips(include_bytes!("../../assets/textures/txAirTrace.dds"), TILED_TEXTURE_MIP_LEVELS),

            // 2D / additive FX / popups / fonts: no mipmaps needed (saves 33% RAM per texture).
            ex_tap_effect: LazyTexture::new_2d(include_bytes!("../../assets/textures/txExTapEffect.dds")),
            air_up_effect: LazyTexture::new_2d(include_bytes!("../../assets/textures/txAirUpFx.dds")),
            air_up_effect_r: LazyTexture::new_2d(include_bytes!("../../assets/textures/txAirUpFxR.dds")),
            air_down_effect: LazyTexture::new_2d(include_bytes!("../../assets/textures/txAirDownFx.dds")),
            air_down_effect_r: LazyTexture::new_2d(include_bytes!("../../assets/textures/txAirDownFxR.dds")),
            air_action_effect_top: LazyTexture::new_2d(include_bytes!("../../assets/textures/txAirActionEffectTop.dds")),
            air_action_effect_bottom: LazyTexture::new_2d(include_bytes!("../../assets/textures/txAirActionEffectBottom.dds")),
            air_crush_effect: LazyTexture::new_2d(include_bytes!("../../assets/textures/txAirCrushEffect.dds")),

            judge_answer: LazyTexture::new_2d(include_bytes!("../../assets/textures/txJudgeAnswer.dds")),
            combo_font: LazyTexture::new_2d(include_bytes!("../../assets/textures/txComboFont.dds")),
            combo_chain_font: LazyTexture::new_2d(include_bytes!("../../assets/textures/txComboChainFont.dds")),

            effect_tap_background: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxTapBg.dds")),
            effect_tap_core: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxTapCore.dds")),
            effect_tap_glowing: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxTapGlowing.dds")),
            effect_tap_ring: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxTapRing.dds")),
            effect_tap_wave: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxTapWave.dds")),
            effect_ex_tap_front: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxExTapFront.dds")),
            effect_ex_tap_background_line: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxExTapBgLine.dds")),
            effect_flick: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxFlick.dds")),
            effect_slide_thunder: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxSlideThunder.dds")),
            effect_air: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxAir.dds")),
            effect_air_aurora: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxAirAurora.dds")),
            effect_air_aurora_color: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxAirAuroraColor.dds")),
            effect_air_action_ring: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxAirActionRing.dds")),
            effect_air_action_feedback: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxAirActionFeedback.dds")),
            effect_air_action_end: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxAirActionEnd.dds")),
            effect_air_action_end_blur: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxAirActionEndBlur.dds")),
            effect_air_crush: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxAirCrush.dds")),
            effect_air_crush_break: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxAirCrushBreak.dds")),
            effect_damage: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxDamage.dds")),
            effect_damage_front: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxDamageFront.dds")),
            effect_damage_thunder: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxDamageThunder.dds")),
            effect_star: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxStar.dds")),
            effect_ball: LazyTexture::new_2d(include_bytes!("../../assets/textures/fxBall.dds")),

            hud_dynamic: OnceLock::new(),
        }
    }
}
