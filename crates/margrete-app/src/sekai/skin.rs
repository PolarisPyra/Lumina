use gpui::{MeshMip, MeshTexture, RenderImage};
use margrete_sekai::kinds::{Action, NoteType, Role};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

pub(super) struct Sprite {
    pixels: image::RgbaImage,
    mips: Vec<MeshMip>,
    mesh: OnceLock<Arc<MeshTexture>>,
    images: Mutex<HashMap<(u8, u32), Arc<RenderImage>>>,
}

impl Sprite {
    fn decode(bytes: &[u8]) -> Self {
        Self::new(image::load_from_memory(bytes).expect("embedded SEKAI sprite must decode").into_rgba8())
    }

    fn new(pixels: image::RgbaImage) -> Self {
        let (width, height) = pixels.dimensions();
        let mips = (1..=Self::lod_count(width, height))
            .map(|level| {
                let mip = image::imageops::thumbnail(&pixels, (width >> level).max(1), (height >> level).max(1));
                MeshMip { width: mip.width(), height: mip.height(), rgba: mip.into_raw() }
            })
            .collect();
        Self { pixels, mips, mesh: OnceLock::new(), images: Mutex::default() }
    }

    fn lod_count(width: u32, height: u32) -> u32 {
        width.min(height).ilog2().saturating_sub(3).min(5)
    }

    pub(super) fn pixels(&self) -> &image::RgbaImage {
        &self.pixels
    }

    pub(super) fn aspect(&self) -> f64 {
        f64::from(self.pixels.height()) / f64::from(self.pixels.width())
    }

    pub(super) fn max_lod(&self) -> u32 {
        Self::lod_count(self.pixels.width(), self.pixels.height())
    }

    pub(super) fn texture(&'static self) -> Arc<MeshTexture> {
        Arc::clone(self.mesh.get_or_init(|| {
            let (width, height) = self.pixels.dimensions();
            Arc::new(MeshTexture::new(
                width,
                height,
                Box::new(move || {
                    let base = MeshMip { width, height, rgba: self.pixels.as_raw().clone() };
                    std::iter::once(base).chain(self.mips.iter().cloned()).collect()
                }),
            ))
        }))
    }

    /// The sprite at `alpha` as an image to draw `width` device pixels wide: the smallest
    /// halving of it still that wide, so the GPU never shrinks it more than twofold and the
    /// pixels it skips are already averaged in.
    #[expect(clippy::cast_precision_loss, reason = "texture widths are far below 2^24")]
    pub(super) fn image(&self, alpha: f32, width: f32) -> Arc<RenderImage> {
        let bucket = if alpha < 0.5 {
            0
        } else if alpha < 1.0 {
            1
        } else {
            2
        };
        let (full_width, full_height) = self.pixels.dimensions();
        let level = (0..full_width.min(full_height).ilog2())
            .take_while(|&level| (full_width >> (level + 1)) as f32 >= width)
            .last()
            .map_or(0, |level| level + 1);
        let mut images = self.images.lock().expect("sprite image cache lock is never poisoned");
        Arc::clone(images.entry((bucket, level)).or_insert_with(|| {
            let mut pixels = if level == 0 {
                self.pixels.clone()
            } else {
                image::imageops::thumbnail(&self.pixels, full_width >> level, full_height >> level)
            };
            for pixel in pixels.pixels_mut() {
                pixel.0.swap(0, 2);
                pixel[3] = (f32::from(pixel[3]) * alpha).round() as u8;
            }
            Arc::new(RenderImage::new(vec![image::Frame::new(pixels)]))
        }))
    }
}

macro_rules! sprites {
    ($($id:ident => $file:literal),* $(,)?) => {
        $(pub(super) static $id: LazyLock<Sprite> = LazyLock::new(|| Sprite::decode(include_bytes!(concat!("../../assets/sekai/", $file, ".png"))));)*

        pub(super) fn preload() {
            $(LazyLock::force(&$id);)*
            LazyLock::force(&STAGE);
        }
    };
}

sprites! {
    RING => "tex_tap_texturesheet_1", FLASH => "tex_tap_flare", PERFECT => "judge_perfect",
    ART => "miku", FLOOR => "mask_2dmode_floor_grd",
    WINDOW => "bg_2dmode_window_nml", WINDOW_MIRROR => "bg_2dmode_window_mirror",
    SCREEN => "tex_2dmode_jacket_nml_main", REFLECTION => "tex_2dmode_jacket_mirror_main",
    SCREEN_MASK => "mask_2dmode_jacket_nml_main", REFLECTION_MASK => "mask_2dmode_jacket_mirror_main",
    LEFT => "tex_2dmode_jacket_nml_l", LEFT_MIRROR => "tex_2dmode_jacket_mirror_l",
    RIGHT => "tex_2dmode_jacket_nml_r", RIGHT_MIRROR => "tex_2dmode_jacket_mirror_r",
    RIGHT_MASK => "mask_2dmode_jacket_nml_r", RIGHT_MIRROR_MASK => "mask_2dmode_jacket_mirror_r",
    BACKGROUND => "bg_2dmode_default", LANE => "lane_base", DIVISIONS => "lane_line", JUDGE => "judgeLine",
    TAP => "notes_normal", FLICK => "notes_flick", CRITICAL => "notes_crtc", HOLD => "notes_long",
    TRACE => "notes_trace_long", TRACE_FLICK => "notes_trace_flick", TRACE_CRITICAL => "notes_trace_long_crtc",
    TICK => "notes_friction_among_long", TICK_CRITICAL => "notes_friction_among_crtcl",
    ARROW => "notes_flick_arrow_06", ARROW_CRITICAL => "notes_flick_arrow_crtcl_06",
    HUD_SCORE_BASE => "hud_bg_scoreGauge", HUD_LIFE_BASE => "hud_bg_lifeGauge", HUD_GAUGE_BASE => "hud_gauge_base_h16_dbl",
    HUD_LIFE_BAR => "hud_bar_lifeGauge_gn", HUD_SCORE_BAR => "hud_gauge_bar_ingame_freeLive_s",
    HUD_HEART => "hud_icon_heart_gn", HUD_PAUSE => "hud_btn_stop", HUD_MARK => "hud_meter_mark",
    HUD_S => "hud_S", HUD_A => "hud_A", HUD_B => "hud_B", HUD_C => "hud_C",
    HUD_RANK_S => "hud_score_S", HUD_RANK_A => "hud_score_A", HUD_RANK_B => "hud_score_B",
    HUD_RANK_C => "hud_score_C", HUD_RANK_D => "hud_score_D", HUD_RANK_LABEL => "hud_txt_scoreRank_ingame_wh",
    HUD_COMBO => "hud_txt_combo_pr", HUD_COMBO_GLOW => "hud_eff_combo",
    DIGIT_0 => "hud_number_48px_0_wh", DIGIT_SHADOW_0 => "hud_number_48px_shadow_0", COMBO_0 => "hud_number_combo_ap_154px_0_rbw",
    DIGIT_1 => "hud_number_48px_1_wh", DIGIT_SHADOW_1 => "hud_number_48px_shadow_1", COMBO_1 => "hud_number_combo_ap_154px_1_rbw",
    DIGIT_2 => "hud_number_48px_2_wh", DIGIT_SHADOW_2 => "hud_number_48px_shadow_2", COMBO_2 => "hud_number_combo_ap_154px_2_rbw",
    DIGIT_3 => "hud_number_48px_3_wh", DIGIT_SHADOW_3 => "hud_number_48px_shadow_3", COMBO_3 => "hud_number_combo_ap_154px_3_rbw",
    DIGIT_4 => "hud_number_48px_4_wh", DIGIT_SHADOW_4 => "hud_number_48px_shadow_4", COMBO_4 => "hud_number_combo_ap_154px_4_rbw",
    DIGIT_5 => "hud_number_48px_5_wh", DIGIT_SHADOW_5 => "hud_number_48px_shadow_5", COMBO_5 => "hud_number_combo_ap_154px_5_rbw",
    DIGIT_6 => "hud_number_48px_6_wh", DIGIT_SHADOW_6 => "hud_number_48px_shadow_6", COMBO_6 => "hud_number_combo_ap_154px_6_rbw",
    DIGIT_7 => "hud_number_48px_7_wh", DIGIT_SHADOW_7 => "hud_number_48px_shadow_7", COMBO_7 => "hud_number_combo_ap_154px_7_rbw",
    DIGIT_8 => "hud_number_48px_8_wh", DIGIT_SHADOW_8 => "hud_number_48px_shadow_8", COMBO_8 => "hud_number_combo_ap_154px_8_rbw",
    DIGIT_9 => "hud_number_48px_9_wh", DIGIT_SHADOW_9 => "hud_number_48px_shadow_9", COMBO_9 => "hud_number_combo_ap_154px_9_rbw",
}

/// The score and life faces of 0 through 9.
pub(super) static DIGITS: [&LazyLock<Sprite>; 10] =
    [&DIGIT_0, &DIGIT_1, &DIGIT_2, &DIGIT_3, &DIGIT_4, &DIGIT_5, &DIGIT_6, &DIGIT_7, &DIGIT_8, &DIGIT_9];
/// The outlines drawn under `DIGITS`.
pub(super) static DIGIT_SHADOWS: [&LazyLock<Sprite>; 10] = [
    &DIGIT_SHADOW_0,
    &DIGIT_SHADOW_1,
    &DIGIT_SHADOW_2,
    &DIGIT_SHADOW_3,
    &DIGIT_SHADOW_4,
    &DIGIT_SHADOW_5,
    &DIGIT_SHADOW_6,
    &DIGIT_SHADOW_7,
    &DIGIT_SHADOW_8,
    &DIGIT_SHADOW_9,
];
/// The all-perfect combo count's 0 through 9.
pub(super) static COMBO_DIGITS: [&LazyLock<Sprite>; 10] =
    [&COMBO_0, &COMBO_1, &COMBO_2, &COMBO_3, &COMBO_4, &COMBO_5, &COMBO_6, &COMBO_7, &COMBO_8, &COMBO_9];

/// The stage's windows, composited once from the sprites above.
pub(super) static STAGE: LazyLock<Sprite> = LazyLock::new(|| Sprite::new(super::stage::bake()));

pub(super) fn body(ty: NoteType) -> Option<&'static Sprite> {
    Some(match ty.action {
        Action::Damage | Action::Anchor | Action::HiddenDamageTick | Action::HiddenTick => return None,
        Action::Tick if ty.critical => &TICK_CRITICAL,
        Action::Tick => &TICK,
        action if action.is_trace() && ty.critical => &TRACE_CRITICAL,
        Action::TraceFlick => &TRACE_FLICK,
        Action::Trace => &TRACE,
        _ if ty.critical => &CRITICAL,
        Action::Flick => &FLICK,
        _ if ty.role != Role::Single => &HOLD,
        _ => &TAP,
    })
}
