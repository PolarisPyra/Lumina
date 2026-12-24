//! Play header: score, clear gauge, judgment counters and song title.

use chunithm_charting::model::Difficulty;
use chunithm_gameplay::{ChartInformation, GameEngine};
use crate::assets::UmiguriAssets;
use crate::combo_counter::format_u32_stack;
use crate::field::{FNV_OFFSET_BASIS, FNV_PRIME};
use gpui::{App, Bounds, ContentMask, FontWeight, Hsla, Pixels, Window, fill, point, px, rgba, size};
use lumina_graphics::raster::{BlendMode, Framebuffer, GpuTexture, HudTextCache};
use lumina_graphics::text_painting::{paint_centered_text, paint_left_text, paint_marquee_text};
use lumina_play_settings::PlaySettings;

/// Width of the virtual layout of the header.
const LAYOUT_WIDTH: f32 = 1920.0;

/// Space a digit takes in the MAX COMBO and SCORE numbers.
const FRAME_DIGIT_ADVANCE: f32 = 21.0;

/// Space a comma takes in the SCORE number.
const FRAME_COMMA_ADVANCE: f32 = 11.0;

/// Digits of the largest number [`format_u32_stack`] writes.
const NUMBER_BUFFER_LENGTH: usize = 10;

/// Largest value the judgment and combo counters show.
const COUNTER_MAX: usize = 99_999;

/// Bytes of the buffer for a score with comma separators.
const SCORE_TEXT_LENGTH: usize = 14;

/// Index of the ones digit in a buffer of [`SCORE_TEXT_LENGTH`].
const SCORE_TEXT_LAST_INDEX: usize = 13;

/// Digits between two commas.
const DIGITS_PER_GROUP: u32 = 3;

// Positions and sizes of the header parts, in units of the virtual layout.

/// The left and right header bases (`base_<DIFF>`). The source is a row of `txPlayerHeader.dds`.
mod header_base {
    pub(super) const LEFT_SOURCE_X: f32 = 4.0;
    pub(super) const RIGHT_SOURCE_X: f32 = 582.0;
    // Position of the right base. The left one is at 0.
    pub(super) const RIGHT_X: f32 = 1342.0;
    pub(super) const WIDTH: f32 = 578.0;
    pub(super) const HEIGHT: f32 = 190.0;
}

/// Drop shadow of the center panel.
mod frame_shadow {
    pub(super) const X: f32 = 555.0;
    pub(super) const WIDTH: f32 = 810.0;
    pub(super) const HEIGHT: f32 = 198.0;
}

/// The gradient frame of the center panel (`frame0000.dds`).
mod center_frame {
    pub(super) const X: f32 = 578.0;
    pub(super) const Y: f32 = 35.0;
    pub(super) const WIDTH: f32 = 764.0;
    pub(super) const HEIGHT: f32 = 140.0;
}

/// The black bar at the top with the judgment counters, the note speed and the mirror state.
mod status_bar {
    pub(super) const X: f32 = 578.0;
    pub(super) const WIDTH: f32 = 1274.0;
    pub(super) const HEIGHT: f32 = 36.0;
    /// Top of the counters and of the speed.
    pub(super) const NUMBER_Y: f32 = 12.0;
    // Right ends of the numbers.
    pub(super) const JUSTICE_CRITICAL_RIGHT: f32 = 812.0;
    pub(super) const JUSTICE_RIGHT: f32 = 986.0;
    pub(super) const ATTACK_RIGHT: f32 = 1154.0;
    pub(super) const MISS_RIGHT: f32 = 1313.0;
    pub(super) const SPEED_RIGHT: f32 = 1580.0;
    // The SONIC, ON and OFF labels.
    pub(super) const SONIC_X: f32 = 1524.0;
    pub(super) const MIRROR_X: f32 = 1758.0;
    pub(super) const LABEL_Y: f32 = 11.0;
    pub(super) const LABEL_WIDTH: f32 = 52.0;
    pub(super) const LABEL_HEIGHT: f32 = 16.0;
    // Black boxes that cover a counter while it is zero.
    pub(super) const JUSTICE_MASK_X: f32 = 831.0;
    pub(super) const ATTACK_MASK_X: f32 = 1003.0;
    pub(super) const MISS_MASK_X: f32 = 1176.0;
    pub(super) const MASK_Y: f32 = 6.0;
    pub(super) const MASK_WIDTH: f32 = 161.0;
    pub(super) const MASK_HEIGHT: f32 = 28.0;
}

/// The row of clear gauge blocks.
mod gauge_blocks {
    pub(super) const X: f32 = 730.0;
    pub(super) const Y: f32 = 133.0;
    /// Distance between two blocks.
    pub(super) const SPACING: f32 = 38.0;
    // Distance of the sprite edge to the left of and above the block.
    pub(super) const SPRITE_MARGIN_X: f32 = 8.0;
    pub(super) const SPRITE_MARGIN_Y: f32 = 6.0;
    pub(super) const SPRITE_WIDTH: f32 = 70.0;
    pub(super) const SPRITE_HEIGHT: f32 = 48.0;
    /// Blocks in the row.
    pub(super) const SLOTS: u8 = 12u8;
    /// Blocks that can be filled. The slots after them stay empty.
    pub(super) const FILLABLE: u8 = 10;
    /// Blocks at the start of the row that are drawn in the failed colour.
    pub(super) const FAILED: u8 = 3;
    /// Filled blocks from which the gauge is drawn as cleared.
    pub(super) const CLEARED: u8 = 4;
}

/// The CLEAR marker above the gauge blocks.
mod clear_marker {
    /// Distance to the right of the first block.
    pub(super) const X_OFFSET: f32 = 118.0;
    /// Distance above the blocks.
    pub(super) const Y_OFFSET: f32 = 10.0;
    pub(super) const WIDTH: f32 = 57.0;
    pub(super) const HEIGHT: f32 = 19.0;
}

/// The number of filled blocks, next to the last filled block.
mod block_number {
    /// Distance to the left of the slot after the last filled block.
    pub(super) const X_OFFSET: f32 = 25.0;
    /// Extra distance to the right when the gauge is cleared.
    pub(super) const CLEARED_X_OFFSET: f32 = 2.0;
    // Distance below the top of the blocks.
    pub(super) const CLEARED_Y_OFFSET: f32 = 2.0;
    pub(super) const FAILED_Y_OFFSET: f32 = 8.0;
    /// Distance from the left to the right end of the number.
    pub(super) const RIGHT_OFFSET: f32 = 20.0;
    /// Space each digit takes.
    pub(super) const ADVANCE: f32 = 17.0;
    pub(super) const CLEARED_TINT: [f32; 4] = [1.0, 1.0, 0.0, 1.0];
    pub(super) const FAILED_TINT: [f32; 4] = [0.0, 1.0, 1.0, 1.0];
}

/// The rolling gauge bar and the grid over it.
mod gauge_bar {
    pub(super) const X: f32 = 688.0;
    pub(super) const Y: f32 = 79.0;
    pub(super) const WIDTH: f32 = 544.0;
    pub(super) const HEIGHT: f32 = 40.0;
    /// The bar is not drawn at or below this fill.
    pub(super) const VISIBLE_FRACTION_MIN: f32 = 0.002;
    pub(super) const GRID_X: f32 = 687.0;
    pub(super) const GRID_Y: f32 = 78.0;
    pub(super) const GRID_WIDTH: f32 = 546.0;
    pub(super) const GRID_HEIGHT: f32 = 44.0;
}

/// The MAX COMBO and SCORE numbers.
mod frame_number {
    pub(super) const MAX_COMBO_RIGHT: f32 = 956.0;
    pub(super) const SCORE_RIGHT: f32 = 1228.0;
    pub(super) const Y: f32 = 42.0;
}

/// The song jacket.
mod jacket {
    pub(super) const X: f32 = 1376.0;
    pub(super) const Y: f32 = 50.0;
    pub(super) const SIZE: f32 = 116.0;
}

/// The track number.
mod track_number {
    // Track 1 has a sprite of its own.
    pub(super) const ONE_X: f32 = 1566.0;
    pub(super) const ONE_Y: f32 = 46.0;
    pub(super) const ONE_WIDTH: f32 = 13.0;
    pub(super) const ONE_HEIGHT: f32 = 22.0;
    pub(super) const X: f32 = 1563.0;
    pub(super) const Y: f32 = 45.0;
    pub(super) const DIGIT_WIDTH: f32 = 15.0;
    pub(super) const DIGIT_HEIGHT: f32 = 23.0;
    pub(super) const ADVANCE: f32 = 14.0;
}

/// The stars of a WORLD'S END chart.
mod worlds_end_stars {
    pub(super) const X: f32 = 1758.0;
    pub(super) const Y: f32 = 41.0;
    pub(super) const WIDTH: f32 = 15.0;
    pub(super) const HEIGHT: f32 = 14.0;
    pub(super) const ADVANCE: f32 = 15.0;
    pub(super) const COUNT_MAX: usize = 5;
}

/// The level of the chart.
mod level_number {
    pub(super) const DIGITS_MAX: usize = 4;
    pub(super) const ADVANCE: f32 = 28.0;
    /// Middle of the digits.
    pub(super) const CENTER_X: f32 = 1793.5;
    /// Middle of the digits when a plus follows them.
    pub(super) const CENTER_X_WITH_PLUS: f32 = 1787.0;
    pub(super) const Y: f32 = 69.0;
    pub(super) const PLUS_X: f32 = 1824.0;
    pub(super) const PLUS_Y: f32 = 60.0;
    pub(super) const PLUS_SIZE: f32 = 19.0;
}

/// The song title and artist in the white strip of the right header base.
mod song_text {
    pub(super) const CLIP_X: f32 = 1504.0;
    pub(super) const CLIP_Y: f32 = 115.0;
    pub(super) const CLIP_WIDTH: f32 = 342.0;
    pub(super) const CLIP_HEIGHT: f32 = 66.0;
    pub(super) const X: f32 = 1506.0;
    /// How much narrower than the clip the text is before it starts to scroll.
    pub(super) const RIGHT_MARGIN: f32 = 6.0;
    pub(super) const TITLE_Y: f32 = 121.0;
    /// Layout units the title scrolls per second.
    pub(super) const TITLE_SCROLL_SPEED: f32 = 44.0;
    pub(super) const TITLE_SIZE: f32 = 22.0;
    /// Smallest title size, in pixels.
    pub(super) const TITLE_SIZE_MIN: f32 = 9.0;
    pub(super) const TITLE_COLOR: u32 = 0x18_1822;
    pub(super) const TITLE_OPACITY: f32 = 0.98;
    pub(super) const ARTIST_Y: f32 = 151.0;
    /// Layout units the artist scrolls per second.
    pub(super) const ARTIST_SCROLL_SPEED: f32 = 36.0;
    pub(super) const ARTIST_SIZE: f32 = 15.5;
    /// Smallest artist size, in pixels.
    pub(super) const ARTIST_SIZE_MIN: f32 = 8.0;
    pub(super) const ARTIST_COLOR: u32 = 0x52_5664;
    pub(super) const ARTIST_OPACITY: f32 = 0.95;
}

/// The player card on the left. The `_MIN` sizes of the card and its parts are in pixels.
mod player_card {
    pub(super) const X: f32 = 18.0;
    pub(super) const Y: f32 = 14.0;
    pub(super) const WIDTH: f32 = 536.0;
    pub(super) const HEIGHT: f32 = 162.0;
    pub(super) const BORDER: f32 = 4.0;
    pub(super) const BORDER_MIN: f32 = 1.5;
    pub(super) const BORDER_COLOR: u32 = 0x1e_78d8;
    pub(super) const BORDER_OPACITY: f32 = 0.96;
    pub(super) const COLOR: u32 = 0xf8_faff;
    pub(super) const OPACITY: f32 = 0.98;
}

/// The portrait slot of the player card, which shows the rank.
mod portrait {
    /// Distance to the left and top edges of the card.
    pub(super) const INSET: f32 = 14.0;
    pub(super) const WIDTH: f32 = 112.0;
    /// How much lower than the card the slot is.
    pub(super) const HEIGHT_MARGIN: f32 = 28.0;
    pub(super) const BORDER: f32 = 3.0;
    pub(super) const BORDER_MIN: f32 = 1.0;
    pub(super) const BORDER_COLOR: u32 = 0x16_2a48;
    pub(super) const COLOR: u32 = 0x22_4c86;
    pub(super) const OPACITY: f32 = 0.96;
    // Vertical centers of the rank and of the RANK caption, as parts of the slot height.
    pub(super) const RANK_CENTER_Y: f32 = 0.40;
    pub(super) const CAPTION_CENTER_Y: f32 = 0.76;
    pub(super) const RANK_SIZE: f32 = 30.0;
    pub(super) const RANK_SIZE_MIN: f32 = 11.0;
    pub(super) const RANK_OPACITY: f32 = 0.98;
    pub(super) const CAPTION_SIZE: f32 = 12.5;
    pub(super) const CAPTION_SIZE_MIN: f32 = 7.5;
    pub(super) const CAPTION_COLOR: u32 = 0xc8_dcf6;
    pub(super) const CAPTION_OPACITY: f32 = 0.90;
}

/// The title ribbon to the right of the portrait slot.
mod ribbon {
    /// Distance to the portrait slot.
    pub(super) const GAP: f32 = 14.0;
    /// Distance to the right edge of the card.
    pub(super) const RIGHT_MARGIN: f32 = 16.0;
    /// Distance to the top edge of the card.
    pub(super) const Y: f32 = 16.0;
    pub(super) const HEIGHT: f32 = 32.0;
    pub(super) const COLOR: u32 = 0xe8_eef8;
    pub(super) const OPACITY: f32 = 1.0;
    pub(super) const LABEL_X: f32 = 10.0;
    pub(super) const LABEL_Y: f32 = 7.0;
    pub(super) const LABEL_SIZE: f32 = 14.0;
    pub(super) const LABEL_SIZE_MIN: f32 = 8.0;
    pub(super) const LABEL_COLOR: u32 = 0x3a_4864;
    pub(super) const LABEL_OPACITY: f32 = 0.95;
}

/// The play state badge at the right end of the ribbon.
mod badge {
    pub(super) const WIDTH: f32 = 124.0;
    /// Largest part of the ribbon the badge covers.
    pub(super) const WIDTH_FRACTION_MAX: f32 = 0.44;
    pub(super) const ALL_JUSTICE_COLOR: u32 = 0xd8_8c10;
    pub(super) const FULL_COMBO_COLOR: u32 = 0x10_82c8;
    pub(super) const AUTO_PLAY_COLOR: u32 = 0x1e_64b4;
    pub(super) const PLAY_MODE_COLOR: u32 = 0x1a_7c46;
    pub(super) const CLICK_TO_PLAY_COLOR: u32 = 0x52_5c72;
    pub(super) const OPACITY: f32 = 0.96;
    pub(super) const LABEL_SIZE: f32 = 13.5;
    pub(super) const LABEL_SIZE_MIN: f32 = 8.0;
    pub(super) const LABEL_COLOR: u32 = 0xff_ffff;
    pub(super) const LABEL_OPACITY: f32 = 0.98;
}

/// The player name below the ribbon.
mod player_name {
    /// Distance to the left end of the ribbon.
    pub(super) const X: f32 = 8.0;
    /// Distance to the top edge of the card.
    pub(super) const Y: f32 = 80.0;
    pub(super) const SIZE: f32 = 30.0;
    pub(super) const SIZE_MIN: f32 = 12.0;
    pub(super) const COLOR: u32 = 0x16_1c28;
    pub(super) const OPACITY: f32 = 0.98;
}

/// Virtual layout mapping from UMIGURI's 1920×1080 `playerHeader.rsb` space to the 16:9 viewport.
#[derive(Clone, Copy)]
pub(crate) struct HudLayout {
    scale: f32,
}

impl HudLayout {
    fn for_size(w: f32, _h: f32) -> Self {
        Self { scale: w / LAYOUT_WIDTH }
    }

    #[inline]
    fn x(self, vx: f32) -> f32 {
        vx * self.scale
    }

    #[inline]
    fn y(self, vy: f32) -> f32 {
        vy * self.scale
    }

    #[inline]
    fn s(self, v: f32) -> f32 {
        v * self.scale
    }

    #[inline]
    fn rectangle(self, vx: f32, vy: f32, virtual_width: f32, virtual_height: f32) -> (f32, f32, f32, f32) {
        (self.x(vx), self.y(vy), self.s(virtual_width), self.s(virtual_height))
    }
}

/// Exact `txPlayerHeader.dds` sprite rectangles extracted from `playerHeader.rsb` (static bake layer).
pub(crate) const SPRITE_FRAME_SHADOW: (f32, f32, f32, f32) = (1886.0, 106.0, 72.0, 100.0);

pub(crate) const SPRITE_STATUS_BAR: (f32, f32, f32, f32) = (580.0, 1390.0, 1274.0, 36.0);

pub(crate) const SPRITE_GAUGE_BLOCK_FAILED: (f32, f32, f32, f32) = (1966.0, 106.0, 70.0, 48.0);

pub(crate) const SPRITE_GAUGE_BLOCK_CLEAR: (f32, f32, f32, f32) = (1886.0, 214.0, 70.0, 48.0);

pub(crate) const SPRITE_GAUGE_BLOCK_EMPTY: (f32, f32, f32, f32) = (1886.0, 270.0, 70.0, 48.0);

pub(crate) const SPRITE_GAUGE_BLOCK_CLEAR_POSITION: (f32, f32, f32, f32) = (4.0, 1496.0, 57.0, 19.0);

pub(crate) const SPRITE_JUDGE_OFF: (f32, f32, f32, f32) = (69.0, 1496.0, 52.0, 16.0);

pub(crate) const SPRITE_JUDGE_ON: (f32, f32, f32, f32) = (1991.0, 66.0, 52.0, 16.0);

pub(crate) const SPRITE_JUDGE_DOT: (f32, f32, f32, f32) = (2008.0, 875.0, 4.0, 16.0);

pub(crate) const SPRITE_JUDGE_SONIC: (f32, f32, f32, f32) = (129.0, 1496.0, 52.0, 16.0);

pub(crate) const SPRITE_LEVEL_PLUS: (f32, f32, f32, f32) = (2021.0, 653.0, 19.0, 19.0);

pub(crate) const SPRITE_WORLDS_END_STAR: (f32, f32, f32, f32) = (2024.0, 368.0, 15.0, 14.0);

pub(crate) const SPRITE_TRACK_1: (f32, f32, f32, f32) = (1862.0, 814.0, 13.0, 22.0);

pub(crate) const SPRITE_JUDGE_DIGITS: [(f32, f32, f32, f32); 10] = [
    (1904.0, 869.0, 10.0, 16.0),
    (1958.0, 893.0, 10.0, 16.0),
    (1940.0, 893.0, 10.0, 16.0),
    (1922.0, 893.0, 10.0, 16.0),
    (1862.0, 902.0, 10.0, 16.0),
    (1866.0, 280.0, 10.0, 16.0),
    (1904.0, 893.0, 10.0, 16.0),
    (2026.0, 901.0, 10.0, 16.0),
    (2008.0, 901.0, 10.0, 16.0),
    (1883.0, 897.0, 10.0, 16.0),
];

pub(crate) const SPRITE_BLOCK_DIGITS: [(f32, f32, f32, f32); 10] = [
    (2024.0, 336.0, 20.0, 24.0),
    (2021.0, 423.0, 20.0, 24.0),
    (2021.0, 455.0, 20.0, 24.0),
    (2021.0, 487.0, 20.0, 24.0),
    (2021.0, 519.0, 20.0, 24.0),
    (2021.0, 551.0, 20.0, 24.0),
    (2021.0, 583.0, 20.0, 24.0),
    (509.0, 1496.0, 20.0, 24.0),
    (537.0, 1496.0, 20.0, 24.0),
    (2021.0, 391.0, 20.0, 24.0),
];

pub(crate) const SPRITE_LEVEL_DIGITS: [(f32, f32, f32, f32); 10] = [
    (1886.0, 821.0, 30.0, 40.0),
    (1924.0, 817.0, 30.0, 40.0),
    (2007.0, 769.0, 30.0, 40.0),
    (1931.0, 721.0, 30.0, 40.0),
    (1886.0, 773.0, 30.0, 40.0),
    (1931.0, 769.0, 30.0, 40.0),
    (2007.0, 721.0, 30.0, 40.0),
    (1969.0, 721.0, 30.0, 40.0),
    (1969.0, 769.0, 30.0, 40.0),
    (1962.0, 817.0, 30.0, 40.0),
];

pub(crate) const fn header_base_y(difficulty: Difficulty) -> f32 {
    match difficulty {
        Difficulty::Basic => 1192.0,
        Difficulty::Advanced => 4.0,
        Difficulty::Expert => 202.0,
        Difficulty::Master => 400.0,
        Difficulty::Ultima => 796.0,
        Difficulty::WorldsEnd => 994.0,
    }
}

/// Blits a right-aligned string of `numJudge` sprites (`0-9` and `.`).
pub(crate) fn blit_judge_number(
    framebuffer: &mut Framebuffer,
    texture: &GpuTexture,
    digits: &[(f32, f32, f32, f32); 10],
    dot: (f32, f32, f32, f32),
    layout: HudLayout,
    right_vx: f32,
    vy: f32,
    text: &str,
) {
    let mut cursor = right_vx;
    for ch in text.chars().rev() {
        let sprite = match ch {
            '0'..='9' => digits[(ch as u8 - b'0') as usize],
            '.' => dot,
            _ => continue,
        };
        cursor -= sprite.2;
        framebuffer.blit_2d_sprite(texture, sprite, layout.rectangle(cursor, vy, sprite.2, sprite.3), [1.0; 4], BlendMode::Alpha);
    }
}

/// Blits a right-aligned string of `numFrame` sprites (`0-9` and `,`).
pub(crate) fn blit_frame_number(
    framebuffer: &mut Framebuffer,
    texture: &GpuTexture,
    digits: &[(f32, f32, f32, f32); 10],
    comma: (f32, f32, f32, f32),
    layout: HudLayout,
    right_vx: f32,
    vy: f32,
    text: &str,
) {
    let mut cursor = right_vx;
    for ch in text.chars().rev() {
        let (sprite, adv) = match ch {
            '0'..='9' => (digits[(ch as u8 - b'0') as usize], FRAME_DIGIT_ADVANCE),
            ',' => (comma, FRAME_COMMA_ADVANCE),
            _ => continue,
        };
        cursor -= adv;
        let x_draw = cursor - (sprite.2 - adv) * 0.5;
        framebuffer.blit_2d_sprite(texture, sprite, layout.rectangle(x_draw, vy, sprite.2, sprite.3), [1.0; 4], BlendMode::Alpha);
    }
}

pub(crate) fn hud_static_key(framebuffer: &Framebuffer, metadata: &ChartInformation, settings: &PlaySettings) -> u64 {
    let mut h = FNV_OFFSET_BASIS;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(FNV_PRIME);
    };
    mix(u64::from(framebuffer.width));
    mix(u64::from(framebuffer.height));
    mix(metadata.difficulty as u64);
    mix(framebuffer.jacket_key);
    mix(u64::from(framebuffer.track_number));
    for b in metadata.level.bytes() {
        mix(u64::from(b));
    }
    mix(u64::from(settings.scroll_speed));
    mix(u64::from(settings.mirror));
    h | 1
}

pub(crate) fn hud_full_key(static_key: u64, engine: &GameEngine) -> u64 {
    let mut h = static_key;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(FNV_PRIME);
    };
    mix(engine.summary.justice_critical as u64);
    mix(engine.summary.justice as u64);
    mix(engine.summary.attack as u64);
    mix(engine.summary.miss as u64);
    mix(engine.summary.max_combo as u64);
    mix(u64::from(engine.display_score_u32()));
    let (blocks, partial) = engine.display_gauge_parts();
    mix(u64::from(blocks));
    mix(u64::from(partial.to_bits()));
    h | 1
}

/// Composites UMIGURI's authentic `playerHeader.rsb` DDS sprites using a two-tier cached HUD layer.
pub(crate) fn paint_hud_sprites(
    framebuffer: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    metadata: &ChartInformation,
    engine: &GameEngine,
    settings: &PlaySettings,
) {
    let static_key = hud_static_key(framebuffer, metadata, settings);
    let full_key = hud_full_key(static_key, engine);
    let layout = HudLayout::for_size(framebuffer.width as f32, framebuffer.height as f32);
    let base_y = header_base_y(metadata.difficulty);
    let white = [1.0, 1.0, 1.0, 1.0];
    let custom_jacket = framebuffer.custom_jacket.clone();
    let track_number = framebuffer.track_number;

    framebuffer.render_and_composite_hud(
        static_key,
        full_key,
        |framebuffer| {
            let header = UmiguriAssets::decode_player_header();
            let hud_frame = UmiguriAssets::decode_hud_frame();

            // 1. Left & right difficulty-colored header bases (`base_<DIFF>` split at x = 578).
            framebuffer.blit_2d_sprite(header, (header_base::LEFT_SOURCE_X, base_y, header_base::WIDTH, header_base::HEIGHT), layout.rectangle(0.0, 0.0, header_base::WIDTH, header_base::HEIGHT), white, BlendMode::Alpha);
            framebuffer.blit_2d_sprite(header, (header_base::RIGHT_SOURCE_X, base_y, header_base::WIDTH, header_base::HEIGHT), layout.rectangle(header_base::RIGHT_X, 0.0, header_base::WIDTH, header_base::HEIGHT), white, BlendMode::Alpha);

            // 2. Center panel drop shadow (`frameShadow`) & pink-to-violet gradient frame (`frame0000.dds`).
            framebuffer.blit_2d_sprite(header, SPRITE_FRAME_SHADOW, layout.rectangle(frame_shadow::X, 0.0, frame_shadow::WIDTH, frame_shadow::HEIGHT), white, BlendMode::Alpha);
            framebuffer.blit_2d_sprite(
                hud_frame,
                (0.0, 0.0, hud_frame.width as f32, hud_frame.height as f32),
                layout.rectangle(center_frame::X, center_frame::Y, center_frame::WIDTH, center_frame::HEIGHT),
                white,
                BlendMode::Alpha,
            );

            // 3. Top black status ticker (`statusBar`: JC | J | A | M + NOTE SPEED | MIRROR).
            framebuffer.blit_2d_sprite(header, SPRITE_STATUS_BAR, layout.rectangle(status_bar::X, 0.0, status_bar::WIDTH, status_bar::HEIGHT), white, BlendMode::Alpha);

            // Speed & Mirror indicators in `statusBar` (static for a given settings snapshot).
            let speed = settings.scroll_speed_label();
            if speed.eq_ignore_ascii_case("SONIC") {
                framebuffer.blit_2d_sprite(header, SPRITE_JUDGE_SONIC, layout.rectangle(status_bar::SONIC_X, status_bar::LABEL_Y, status_bar::LABEL_WIDTH, status_bar::LABEL_HEIGHT), white, BlendMode::Alpha);
            } else {
                blit_judge_number(framebuffer, header, &SPRITE_JUDGE_DIGITS, SPRITE_JUDGE_DOT, layout, status_bar::SPEED_RIGHT, status_bar::NUMBER_Y, &speed);
            }
            let mirror_sprite = if settings.mirror { SPRITE_JUDGE_ON } else { SPRITE_JUDGE_OFF };
            framebuffer.blit_2d_sprite(header, mirror_sprite, layout.rectangle(status_bar::MIRROR_X, status_bar::LABEL_Y, status_bar::LABEL_WIDTH, status_bar::LABEL_HEIGHT), white, BlendMode::Alpha);

            // Static empty/base gauge blocks + CLEAR marker.
            for i in 0..gauge_blocks::SLOTS {
                let bx = gauge_blocks::X - gauge_blocks::SPRITE_MARGIN_X + f32::from(i) * gauge_blocks::SPACING;
                let by = gauge_blocks::Y - gauge_blocks::SPRITE_MARGIN_Y;
                let background_sprite = if i >= gauge_blocks::FILLABLE {
                    SPRITE_GAUGE_BLOCK_EMPTY
                } else if i < gauge_blocks::FAILED {
                    SPRITE_GAUGE_BLOCK_FAILED
                } else {
                    SPRITE_GAUGE_BLOCK_CLEAR
                };
                framebuffer.blit_2d_sprite(header, background_sprite, layout.rectangle(bx, by, gauge_blocks::SPRITE_WIDTH, gauge_blocks::SPRITE_HEIGHT), white, BlendMode::Alpha);
            }
            framebuffer.blit_2d_sprite(header, SPRITE_GAUGE_BLOCK_CLEAR_POSITION, layout.rectangle(gauge_blocks::X + clear_marker::X_OFFSET, gauge_blocks::Y - clear_marker::Y_OFFSET, clear_marker::WIDTH, clear_marker::HEIGHT), white, BlendMode::Alpha);

            // 8. Right-side Music Info Card: Custom or Dummy Jacket + dynamic Track number + Level digits & `+` (or WE stars).
            let jacket_texture = custom_jacket.as_ref().unwrap_or_else(|| UmiguriAssets::decode_dummy_jacket());
            framebuffer.blit_2d_sprite(
                jacket_texture,
                (0.0, 0.0, jacket_texture.width as f32, jacket_texture.height as f32),
                layout.rectangle(jacket::X, jacket::Y, jacket::SIZE, jacket::SIZE),
                white,
                BlendMode::Alpha,
            );
            if track_number <= 1 {
                framebuffer.blit_2d_sprite(header, SPRITE_TRACK_1, layout.rectangle(track_number::ONE_X, track_number::ONE_Y, track_number::ONE_WIDTH, track_number::ONE_HEIGHT), white, BlendMode::Alpha);
            } else {
                let mut track_buffer = [0u8; NUMBER_BUFFER_LENGTH];
                let tbytes = format_u32_stack(u32::from(track_number), &mut track_buffer);
                for (i, &b) in tbytes.iter().enumerate() {
                    let d = (b - b'0') as usize;
                    let sprite = SPRITE_BLOCK_DIGITS[d];
                    framebuffer.blit_2d_sprite(
                        header,
                        sprite,
                        layout.rectangle(track_number::X + i as f32 * track_number::ADVANCE, track_number::Y, track_number::DIGIT_WIDTH, track_number::DIGIT_HEIGHT),
                        white,
                        BlendMode::Alpha,
                    );
                }
            }

            if metadata.difficulty == Difficulty::WorldsEnd {
                let stars = metadata.level.trim().parse::<usize>().unwrap_or(1).clamp(1, worlds_end_stars::COUNT_MAX);
                for i in 0..stars {
                    framebuffer.blit_2d_sprite(
                        header,
                        SPRITE_WORLDS_END_STAR,
                        layout.rectangle(worlds_end_stars::X + i as f32 * worlds_end_stars::ADVANCE, worlds_end_stars::Y, worlds_end_stars::WIDTH, worlds_end_stars::HEIGHT),
                        white,
                        BlendMode::Alpha,
                    );
                }
            } else if !metadata.level.is_empty() {
                let has_plus = metadata.level.contains('+');
                let mut digits = [0usize; level_number::DIGITS_MAX];
                let mut d_length = 0usize;
                for c in metadata.level.chars() {
                    if let Some(d) = c.to_digit(10)
                        && d_length < digits.len()
                    {
                        digits[d_length] = d as usize;
                        d_length += 1;
                    }
                }
                if d_length > 0 {
                    let adv = level_number::ADVANCE;
                    let total_width = d_length as f32 * adv;
                    let box_cx = if has_plus { level_number::CENTER_X_WITH_PLUS } else { level_number::CENTER_X };
                    let start_x = box_cx - total_width * 0.5;
                    for (index, &d) in digits[..d_length].iter().enumerate() {
                        let sprite = SPRITE_LEVEL_DIGITS[d];
                        framebuffer.blit_2d_sprite(
                            header,
                            sprite,
                            layout.rectangle(start_x + index as f32 * adv, level_number::Y, sprite.2, sprite.3),
                            white,
                            BlendMode::Alpha,
                        );
                    }
                    if has_plus {
                        framebuffer.blit_2d_sprite(header, SPRITE_LEVEL_PLUS, layout.rectangle(level_number::PLUS_X, level_number::PLUS_Y, level_number::PLUS_SIZE, level_number::PLUS_SIZE), white, BlendMode::Alpha);
                    }
                }
            }
        },
        |framebuffer| {
            let dynamic_hud = assets.hud_dynamic();
            let dynamic_texture = &dynamic_hud.texture;

            // 4. Dynamic judgment counts in `statusBar` (`maskJ/A/M` cover unused zero fields).
            let mut buffer = [0u8; NUMBER_BUFFER_LENGTH];
            let jc_bytes = format_u32_stack(engine.summary.justice_critical.min(COUNTER_MAX) as u32, &mut buffer);
            if let Ok(s) = std::str::from_utf8(jc_bytes) {
                blit_judge_number(framebuffer, dynamic_texture, &dynamic_hud.judge_digits, dynamic_hud.judge_dot, layout, status_bar::JUSTICE_CRITICAL_RIGHT, status_bar::NUMBER_Y, s);
            }
            let mask_if_zero = |framebuffer: &mut Framebuffer, count: usize, right_x: f32, mask_rectangle: (f32, f32, f32, f32)| {
                if count > 0 {
                    let mut b = [0u8; NUMBER_BUFFER_LENGTH];
                    let bytes = format_u32_stack(count.min(COUNTER_MAX) as u32, &mut b);
                    if let Ok(s) = std::str::from_utf8(bytes) {
                        blit_judge_number(framebuffer, dynamic_texture, &dynamic_hud.judge_digits, dynamic_hud.judge_dot, layout, right_x, status_bar::NUMBER_Y, s);
                    }
                } else {
                    let (mx, my, mw, mh) = layout.rectangle(mask_rectangle.0, mask_rectangle.1, mask_rectangle.2, mask_rectangle.3);
                    framebuffer.fill_2d_rectangle(mx.floor() as i32, my.floor() as i32, (mx + mw).ceil() as i32, (my + mh).ceil() as i32, [0, 0, 0, 255], BlendMode::Alpha);
                }
            };
            mask_if_zero(framebuffer, engine.summary.justice, status_bar::JUSTICE_RIGHT, (status_bar::JUSTICE_MASK_X, status_bar::MASK_Y, status_bar::MASK_WIDTH, status_bar::MASK_HEIGHT));
            mask_if_zero(framebuffer, engine.summary.attack, status_bar::ATTACK_RIGHT, (status_bar::ATTACK_MASK_X, status_bar::MASK_Y, status_bar::MASK_WIDTH, status_bar::MASK_HEIGHT));
            mask_if_zero(framebuffer, engine.summary.miss, status_bar::MISS_RIGHT, (status_bar::MISS_MASK_X, status_bar::MASK_Y, status_bar::MASK_WIDTH, status_bar::MASK_HEIGHT));

            // 5. MAX COMBO & Rolling SCORE in `frame0000` (`numFrame0..9` + `numFrameC`).
            let combo_bytes = format_u32_stack(engine.summary.max_combo.min(COUNTER_MAX) as u32, &mut buffer);
            if let Ok(s) = std::str::from_utf8(combo_bytes) {
                blit_frame_number(framebuffer, dynamic_texture, &dynamic_hud.frame_digits, dynamic_hud.frame_comma, layout, frame_number::MAX_COMBO_RIGHT, frame_number::Y, s);
            }
            let mut score_buffer = [0u8; SCORE_TEXT_LENGTH];
            let score_text = format_score_stack(engine.display_score_u32(), &mut score_buffer);
            blit_frame_number(framebuffer, dynamic_texture, &dynamic_hud.frame_digits, dynamic_hud.frame_comma, layout, frame_number::SCORE_RIGHT, frame_number::Y, score_text);

            // 6. Rolling Clear/Life Gauge Bar (`gaugeBarFailed` cyan when < 4 blocks, `gaugeBarClear` gold when >= 4) + Grid.
            let (blocks, partial) = engine.display_gauge_parts();
            let cleared = blocks >= gauge_blocks::CLEARED;
            let fill_fraction = if blocks >= gauge_blocks::FILLABLE { 1.0 } else { partial.clamp(0.0, 1.0) };
            if fill_fraction > gauge_bar::VISIBLE_FRACTION_MIN {
                let bar_sprite = if cleared { dynamic_hud.gauge_bar_clear } else { dynamic_hud.gauge_bar_failed };
                let source_width = bar_sprite.2 * fill_fraction;
                framebuffer.blit_2d_sprite(
                    dynamic_texture,
                    (bar_sprite.0, bar_sprite.1, source_width, bar_sprite.3),
                    layout.rectangle(gauge_bar::X, gauge_bar::Y, gauge_bar::WIDTH * fill_fraction, gauge_bar::HEIGHT),
                    white,
                    BlendMode::Alpha,
                );
            }
            framebuffer.blit_2d_sprite(dynamic_texture, dynamic_hud.gauge_bar_grid, layout.rectangle(gauge_bar::GRID_X, gauge_bar::GRID_Y, gauge_bar::GRID_WIDTH, gauge_bar::GRID_HEIGHT), white, BlendMode::Alpha);

            // 7. Filled Clear Blocks + block number.
            for i in 0..blocks.min(gauge_blocks::FILLABLE) {
                let bx = gauge_blocks::X - gauge_blocks::SPRITE_MARGIN_X + f32::from(i) * gauge_blocks::SPACING;
                let by = gauge_blocks::Y - gauge_blocks::SPRITE_MARGIN_Y;
                let foreground_sprite = if i < gauge_blocks::FAILED { dynamic_hud.gauge_block_failed_foreground } else { dynamic_hud.gauge_block_clear_foreground };
                framebuffer.blit_2d_sprite(dynamic_texture, foreground_sprite, layout.rectangle(bx, by, gauge_blocks::SPRITE_WIDTH, gauge_blocks::SPRITE_HEIGHT), white, BlendMode::Alpha);
            }
            if blocks > 0 {
                let b_number = blocks.min(gauge_blocks::FILLABLE);
                let number_x = gauge_blocks::X + gauge_blocks::SPACING * f32::from(b_number) - block_number::X_OFFSET + if cleared { block_number::CLEARED_X_OFFSET } else { 0.0 };
                let number_y = gauge_blocks::Y + if cleared { block_number::CLEARED_Y_OFFSET } else { block_number::FAILED_Y_OFFSET };
                let tint = if cleared { block_number::CLEARED_TINT } else { block_number::FAILED_TINT };
                let number_bytes = format_u32_stack(u32::from(b_number), &mut buffer);
                let mut cursor = number_x + block_number::RIGHT_OFFSET;
                for &b in number_bytes.iter().rev() {
                    let d = (b - b'0') as usize;
                    let sprite = dynamic_hud.block_digits[d];
                    cursor -= block_number::ADVANCE;
                    framebuffer.blit_2d_sprite(dynamic_texture, sprite, layout.rectangle(cursor, number_y, sprite.2, sprite.3), tint, BlendMode::Alpha);
                }
            }
        },
    );
}

/// Paints crisp UTF-8 text overlays on top of UMIGURI's `playerHeader.rsb` HUD sprites
/// (scrolling song title/artist marquee and `commonPlayerPlate`-style left player card).
pub fn paint_play_header_hud(
    bounds: Bounds<Pixels>,
    metadata: &ChartInformation,
    _chart_end_time: f64,
    engine: &GameEngine,
    settings: &PlaySettings,
    focused: bool,
    text_cache: &mut HudTextCache,
    window: &mut Window,
    context: &mut App,
) {
    let w = f32::from(bounds.size.width);
    let h = f32::from(bounds.size.height);
    let ox = f32::from(bounds.origin.x);
    let oy = f32::from(bounds.origin.y);
    let layout = HudLayout::for_size(w, h);

    // 1. Song title & artist inside `headerBaseRight` white info strip (`(1506, 121)` & `(1506, 152)`),
    // with smooth looping marquee scrolling whenever text exceeds the 342px clip width.
    let info_width = layout.s(song_text::CLIP_WIDTH);
    let info_clip = Bounds::new(
        point(px(ox + layout.x(song_text::CLIP_X)), px(oy + layout.y(song_text::CLIP_Y))),
        size(px(info_width), px(layout.s(song_text::CLIP_HEIGHT))),
    );
    window.with_content_mask(Some(ContentMask { bounds: info_clip }), |window| {
        let title = if metadata.title.is_empty() { "Untitled" } else { metadata.title.as_str() };
        paint_marquee_text(
            text_cache,
            window,
            context,
            point(px(ox + layout.x(song_text::X)), px(oy + layout.y(song_text::TITLE_Y))),
            info_width - layout.s(song_text::RIGHT_MARGIN),
            layout.s(song_text::TITLE_SCROLL_SPEED),
            engine.animation_time as f32,
            title,
            layout.s(song_text::TITLE_SIZE).max(song_text::TITLE_SIZE_MIN),
            rgb_a(song_text::TITLE_COLOR, song_text::TITLE_OPACITY),
            FontWeight::BOLD,
        );
        if !metadata.artist.is_empty() {
            paint_marquee_text(
                text_cache,
                window,
                context,
                point(px(ox + layout.x(song_text::X)), px(oy + layout.y(song_text::ARTIST_Y))),
                info_width - layout.s(song_text::RIGHT_MARGIN),
                layout.s(song_text::ARTIST_SCROLL_SPEED),
                engine.animation_time as f32,
                &metadata.artist,
                layout.s(song_text::ARTIST_SIZE).max(song_text::ARTIST_SIZE_MIN),
                rgb_a(song_text::ARTIST_COLOR, song_text::ARTIST_OPACITY),
                FontWeight::MEDIUM,
            );
        }
    });

    // 2. Left-wing UMIGURI `commonPlayerPlate`-style Player Card:
    // Portrait slot on left + title ribbon, nameplate, live rating & rank, and FC/AJ/AutoPlay badge.
    let rank = engine.summary.rank();
    let card_x = ox + layout.x(player_card::X);
    let card_y = oy + layout.y(player_card::Y);
    let card_width = layout.s(player_card::WIDTH);
    let card_height = layout.s(player_card::HEIGHT);
    let bw_px = layout.s(player_card::BORDER).max(player_card::BORDER_MIN);
    window.paint_quad(fill(
        Bounds::new(point(px(card_x), px(card_y)), size(px(card_width), px(card_height))),
        rgb_a(player_card::BORDER_COLOR, player_card::BORDER_OPACITY),
    ));
    window.paint_quad(fill(
        Bounds::new(point(px(card_x + bw_px), px(card_y + bw_px)), size(px(card_width - bw_px * 2.0), px(card_height - bw_px * 2.0))),
        rgb_a(player_card::COLOR, player_card::OPACITY),
    ));

    // Portrait slot (left side of plate).
    let port_x = card_x + layout.s(portrait::INSET);
    let port_y = card_y + layout.s(portrait::INSET);
    let port_width = layout.s(portrait::WIDTH);
    let port_height = card_height - layout.s(portrait::HEIGHT_MARGIN);
    window.paint_quad(fill(
        Bounds::new(point(px(port_x), px(port_y)), size(px(port_width), px(port_height))),
        rgb_a(portrait::BORDER_COLOR, portrait::OPACITY),
    ));
    let port_in = layout.s(portrait::BORDER).max(portrait::BORDER_MIN);
    window.paint_quad(fill(
        Bounds::new(
            point(px(port_x + port_in), px(port_y + port_in)),
            size(px(port_width - port_in * 2.0), px(port_height - port_in * 2.0)),
        ),
        rgb_a(portrait::COLOR, portrait::OPACITY),
    ));
    paint_centered_text(
        text_cache,
        window,
        context,
        point(px(port_x + port_width * 0.5), px(port_y + port_height * portrait::RANK_CENTER_Y)),
        rank.label(),
        layout.s(portrait::RANK_SIZE).max(portrait::RANK_SIZE_MIN),
        rgb_a(rank.color(), portrait::RANK_OPACITY),
        FontWeight::EXTRA_BOLD,
    );
    paint_centered_text(
        text_cache,
        window,
        context,
        point(px(port_x + port_width * 0.5), px(port_y + port_height * portrait::CAPTION_CENTER_Y)),
        "RANK",
        layout.s(portrait::CAPTION_SIZE).max(portrait::CAPTION_SIZE_MIN),
        rgb_a(portrait::CAPTION_COLOR, portrait::CAPTION_OPACITY),
        FontWeight::BOLD,
    );

    // Right column: title ribbon + FC/AJ/AutoPlay badge + centered player nameplate.
    let column_x = port_x + port_width + layout.s(ribbon::GAP);
    let column_width = card_x + card_width - column_x - layout.s(ribbon::RIGHT_MARGIN);
    let rib_y = card_y + layout.s(ribbon::Y);
    let rib_height = layout.s(ribbon::HEIGHT);
    let (badge_label, badge_background) = if engine.summary.is_all_justice() {
        ("ALL JUSTICE", badge::ALL_JUSTICE_COLOR)
    } else if engine.summary.is_full_combo() {
        ("FULL COMBO", badge::FULL_COMBO_COLOR)
    } else if settings.auto_play {
        ("AUTOPLAY", badge::AUTO_PLAY_COLOR)
    } else if focused {
        ("PLAY MODE", badge::PLAY_MODE_COLOR)
    } else {
        ("CLICK TO PLAY", badge::CLICK_TO_PLAY_COLOR)
    };
    window.paint_quad(fill(
        Bounds::new(point(px(column_x), px(rib_y)), size(px(column_width), px(rib_height))),
        rgb_a(ribbon::COLOR, ribbon::OPACITY),
    ));
    let badge_width = layout.s(badge::WIDTH).min(column_width * badge::WIDTH_FRACTION_MAX);
    window.paint_quad(fill(
        Bounds::new(point(px(column_x + column_width - badge_width), px(rib_y)), size(px(badge_width), px(rib_height))),
        rgb_a(badge_background, badge::OPACITY),
    ));
    paint_left_text(
        text_cache,
        window,
        context,
        point(px(column_x + layout.s(ribbon::LABEL_X)), px(rib_y + layout.s(ribbon::LABEL_Y))),
        "UMIGURI PLAYER",
        layout.s(ribbon::LABEL_SIZE).max(ribbon::LABEL_SIZE_MIN),
        rgb_a(ribbon::LABEL_COLOR, ribbon::LABEL_OPACITY),
        FontWeight::BOLD,
    );
    paint_centered_text(
        text_cache,
        window,
        context,
        point(px(column_x + column_width - badge_width * 0.5), px(rib_y + rib_height * 0.5)),
        badge_label,
        layout.s(badge::LABEL_SIZE).max(badge::LABEL_SIZE_MIN),
        rgb_a(badge::LABEL_COLOR, badge::LABEL_OPACITY),
        FontWeight::BOLD,
    );

    // Player nameplate vertically balanced in the remaining space below the ribbon.
    paint_left_text(
        text_cache,
        window,
        context,
        point(px(column_x + layout.s(player_name::X)), px(card_y + layout.s(player_name::Y))),
        "MARGRETE",
        layout.s(player_name::SIZE).max(player_name::SIZE_MIN),
        rgb_a(player_name::COLOR, player_name::OPACITY),
        FontWeight::BOLD,
    );
}

/// Formats a score with comma separators and no leading zeros (`976,480` or `0`) into a stack buffer.
pub(crate) fn format_score_stack(mut score: u32, buffer: &mut [u8; SCORE_TEXT_LENGTH]) -> &str {
    if score == 0 {
        buffer[SCORE_TEXT_LAST_INDEX] = b'0';
        return std::str::from_utf8(&buffer[SCORE_TEXT_LAST_INDEX..]).expect("ascii");
    }
    let mut position = buffer.len();
    let mut digits = 0u32;
    while score > 0 {
        if digits > 0 && digits.is_multiple_of(DIGITS_PER_GROUP) {
            position -= 1;
            buffer[position] = b',';
        }
        position -= 1;
        buffer[position] = b'0' + (score % 10) as u8;
        score /= 10;
        digits += 1;
    }
    std::str::from_utf8(&buffer[position..]).expect("ascii")
}

#[inline]
pub(crate) fn rgb_a(hex: u32, alpha: f32) -> Hsla {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u32;
    rgba((hex << 8) | a).into()
}
