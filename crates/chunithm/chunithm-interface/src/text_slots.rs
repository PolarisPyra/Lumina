//! Paints the text boxes of the SurfRide layers with the system font, including rich text, outlines, shadows and marquees.

use chunithm_surfride::{SurfRideTextSlot, TextSlotAlign, TextSlotVAlign};
use gpui::{App, Bounds, ContentMask, Font, FontWeight, Hsla, Pixels, SharedString, TextAlign, TextRun, Window, font, point, px, size};
use lumina_graphics::raster::HudTextCache;
use lumina_graphics::text_painting::{paint_centered_text, paint_left_text, paint_marquee_text, paint_right_text};

use crate::{SCENE_HEIGHT, SCENE_WIDTH};

/// Font size (a share of the box height, limited in pixels) and colour of the `TEXT` casts when
/// the system font draws them.
mod slot_style {
    /// `T_music_title`.
    pub mod music_title {
        pub const HEIGHT_SHARE: f32 = 0.78;
        pub const MINIMUM_SIZE: f32 = 8.0;
        pub const MAXIMUM_SIZE: f32 = 28.0;
        pub const RED: f32 = 0.08;
        pub const GREEN: f32 = 0.08;
        pub const BLUE: f32 = 0.12;
    }
    /// `T_music_artist`.
    pub mod music_artist {
        pub const HEIGHT_SHARE: f32 = 0.78;
        pub const MINIMUM_SIZE: f32 = 6.0;
        pub const MAXIMUM_SIZE: f32 = 20.0;
        pub const RED: f32 = 0.32;
        pub const GREEN: f32 = 0.34;
        pub const BLUE: f32 = 0.40;
    }
    /// `T_player_name`.
    pub mod player_name {
        pub const HEIGHT_SHARE: f32 = 0.78;
        pub const MINIMUM_SIZE: f32 = 11.0;
        pub const MAXIMUM_SIZE: f32 = 34.0;
        pub const RED: f32 = 0.09;
        pub const GREEN: f32 = 0.10;
        pub const BLUE: f32 = 0.14;
    }
    /// `T_team_name`.
    pub mod team_name {
        pub const HEIGHT_SHARE: f32 = 0.72;
        pub const MINIMUM_SIZE: f32 = 8.0;
        pub const MAXIMUM_SIZE: f32 = 20.0;
        pub const RED: f32 = 0.98;
        pub const GREEN: f32 = 0.98;
        pub const BLUE: f32 = 1.0;
    }
    /// `T_player_title`.
    pub mod player_title {
        pub const HEIGHT_SHARE: f32 = 0.68;
        pub const MINIMUM_SIZE: f32 = 8.0;
        pub const MAXIMUM_SIZE: f32 = 20.0;
        pub const RED: f32 = 0.10;
        pub const GREEN: f32 = 0.11;
        pub const BLUE: f32 = 0.15;
    }
    /// `T_music_box_jacket_level_world_end`.
    pub mod worlds_end_attribute {
        pub const HEIGHT_SHARE: f32 = 1.15;
        pub const MINIMUM_SIZE: f32 = 14.0;
        pub const MAXIMUM_SIZE: f32 = 44.0;
        pub const RED: f32 = 0.10;
        pub const GREEN: f32 = 0.12;
        pub const BLUE: f32 = 0.20;
    }
    /// `TXT_skill_name`.
    pub mod skill_name {
        pub const HEIGHT_SHARE: f32 = 0.72;
        pub const MINIMUM_SIZE: f32 = 10.0;
        pub const MAXIMUM_SIZE: f32 = 24.0;
        pub const RED: f32 = 1.0;
        pub const GREEN: f32 = 0.984;
        pub const BLUE: f32 = 0.902;
    }
    /// `TXT_skill_detail`.
    pub mod skill_detail {
        pub const HEIGHT_SHARE: f32 = 0.40;
        pub const MINIMUM_SIZE: f32 = 8.0;
        pub const MAXIMUM_SIZE: f32 = 18.0;
        pub const RED: f32 = 0.173;
        pub const GREEN: f32 = 0.251;
        pub const BLUE: f32 = 0.337;
    }
    /// Every other cast, which takes its colour from the scene.
    pub mod other {
        pub const HEIGHT_SHARE: f32 = 0.74;
        pub const MINIMUM_SIZE: f32 = 8.0;
        pub const MAXIMUM_SIZE: f32 = 28.0;
    }
}

/// Smallest width and height given to a text box, in pixels.
const MINIMUM_BOX_SIZE: f32 = 8.0;

/// Limits of the font scale of a cast when it is applied to the point size of the scene's font.
pub(crate) const MINIMUM_SCENE_FONT_SCALE: f32 = 0.5;
pub(crate) const MAXIMUM_SCENE_FONT_SCALE: f32 = 2.0;
/// Smallest cast scale the marquee speed and the glyphs are multiplied by.
pub(crate) const MINIMUM_CAST_SCALE: f32 = 0.05;

/// A shadow closer than this on both axes, in pixels, is moved to [`REPLACED_SHADOW_OFFSET`].
pub(crate) const MINIMUM_SHADOW_OFFSET: f32 = 0.25;
pub(crate) const REPLACED_SHADOW_OFFSET: f32 = 1.25;
/// Shadow of the casts that always get one, for scenes that set none.
pub(crate) const DEFAULT_SHADOW_OFFSET: f32 = 1.0;
pub(crate) const DEFAULT_SHADOW_ALPHA: f32 = 0.78;

/// Thinner outlines in the scene's font are not drawn.
pub(crate) const MINIMUM_OUTLINE: f32 = 0.05;
/// Limits of the drawn outline, in pixels.
pub(crate) const MINIMUM_OUTLINE_RADIUS: f32 = 0.75;
pub(crate) const MAXIMUM_OUTLINE_RADIUS: f32 = 4.0;

/// `noWrapPutMode` of fonts whose text scrolls when it is too long.
pub(crate) const NO_WRAP_MODE_MARQUEE: u8 = 4;
/// Slower speeds in the scene's font are replaced by [`DEFAULT_SCROLL_SPEED`].
pub(crate) const MINIMUM_SCROLL_SPEED: f32 = 0.5;
/// `scrollSpeed` of the marquee in scene pixels per second.
pub(crate) const DEFAULT_SCROLL_SPEED: f32 = 40.0;

/// Line heights assumed when a line is placed in the middle or at the bottom of its box, in font sizes.
const MIDDLE_ALIGNED_LINE_HEIGHT: f32 = 1.05;
const BOTTOM_ALIGNED_LINE_HEIGHT: f32 = 1.12;
/// Distance between two lines of rich text, in font sizes.
const RICH_LINE_HEIGHT: f32 = 1.22;
const MINIMUM_RICH_FONT_SIZE: f32 = 6.5;
/// Largest font size taken from the box height and the number of lines.
const MAXIMUM_FITTED_RICH_FONT_SIZE: f32 = 22.0;
/// Largest font size taken from the scene's font.
const MAXIMUM_SCENE_RICH_FONT_SIZE: f32 = 24.0;
/// Smallest font size of rich text that is shrunk to the width of its box.
const MINIMUM_SHRUNK_RICH_FONT_SIZE: f32 = 6.0;

/// Bytes of the tags `$n` and `$c`.
pub(crate) const MARKUP_TAG_LENGTH: usize = 2;
/// Bytes of `$c[`, the start of a tag that sets a colour.
pub(crate) const COLOR_TAG_START_LENGTH: usize = 3;
/// Digits of the colours `RRGGBB` and `RRGGBBAA`.
pub(crate) const RGB_HEX_LENGTH: usize = 6;
pub(crate) const RGBA_HEX_LENGTH: usize = 8;
pub(crate) const HEX_RADIX: u32 = 16;

/// Paints all [`SurfRideTextSlot`]s emitted by SurfRide layers onto the GPUI `window`, honoring
/// [`chunithm_surfride::SrdFontParam`] outlines, drop shadows, weights, point sizes, and scroll speeds.
#[expect(clippy::too_many_arguments, reason = "GPUI text painting context")]
pub fn paint_surfride_text_slots(
    bounds: Bounds<Pixels>,
    framebuffer_width: u32,
    framebuffer_height: u32,
    slots: &[SurfRideTextSlot],
    animation_time: f32,
    text_cache: &mut HudTextCache,
    window: &mut Window,
    context: &mut App,
) {
    if slots.is_empty() || framebuffer_width == 0 || framebuffer_height == 0 {
        return;
    }
    let sx = f32::from(bounds.size.width) / framebuffer_width as f32;
    let sy = f32::from(bounds.size.height) / framebuffer_height as f32;
    let ox = f32::from(bounds.origin.x);
    let oy = f32::from(bounds.origin.y);
    let scene_to_px_x = f32::from(bounds.size.width) / SCENE_WIDTH;
    let scene_to_px_y = f32::from(bounds.size.height) / SCENE_HEIGHT;

    for slot in slots {
        if slot.text.is_empty() || slot.rendered_by_rfo {
            continue;
        }
        let x = ox + slot.rectangle[0] * sx;
        let y = oy + slot.rectangle[1] * sy;
        let w = (slot.rectangle[2] * sx).max(MINIMUM_BOX_SIZE);
        let raw_height = slot.rectangle[3] * sy;
        let h = raw_height.max(MINIMUM_BOX_SIZE);
        let font_parameter = slot.font_parameter.as_ref();

        // Pick authentic per-slot styling (music title/artist, player name, team, trophy, skills)
        // while honoring `FontParamData` point size, weight, outline, shadow, and marquee speed.
        let (base_font_size, color, base_weight, use_marquee, default_shadow) = match slot.cast_name.as_str() {
            "T_music_title" => (
                (raw_height * slot_style::music_title::HEIGHT_SHARE).clamp(slot_style::music_title::MINIMUM_SIZE, slot_style::music_title::MAXIMUM_SIZE),
                rgba_to_hsla([slot_style::music_title::RED, slot_style::music_title::GREEN, slot_style::music_title::BLUE, slot.color[3]]),
                FontWeight::BOLD,
                true,
                false,
            ),
            "T_music_artist" => (
                (raw_height * slot_style::music_artist::HEIGHT_SHARE).clamp(slot_style::music_artist::MINIMUM_SIZE, slot_style::music_artist::MAXIMUM_SIZE),
                rgba_to_hsla([slot_style::music_artist::RED, slot_style::music_artist::GREEN, slot_style::music_artist::BLUE, slot.color[3]]),
                FontWeight::MEDIUM,
                true,
                false,
            ),
            "T_player_name" => (
                (h * slot_style::player_name::HEIGHT_SHARE).clamp(slot_style::player_name::MINIMUM_SIZE, slot_style::player_name::MAXIMUM_SIZE),
                rgba_to_hsla([slot_style::player_name::RED, slot_style::player_name::GREEN, slot_style::player_name::BLUE, slot.color[3]]),
                FontWeight::BOLD,
                false,
                false,
            ),
            "T_team_name" => (
                (h * slot_style::team_name::HEIGHT_SHARE).clamp(slot_style::team_name::MINIMUM_SIZE, slot_style::team_name::MAXIMUM_SIZE),
                rgba_to_hsla([slot_style::team_name::RED, slot_style::team_name::GREEN, slot_style::team_name::BLUE, slot.color[3]]),
                FontWeight::BOLD,
                false,
                true,
            ),
            "T_player_title" => (
                (h * slot_style::player_title::HEIGHT_SHARE).clamp(slot_style::player_title::MINIMUM_SIZE, slot_style::player_title::MAXIMUM_SIZE),
                rgba_to_hsla([slot_style::player_title::RED, slot_style::player_title::GREEN, slot_style::player_title::BLUE, slot.color[3]]),
                FontWeight::BOLD,
                true,
                false,
            ),
            "T_music_box_jacket_level_world_end" => (
                (h * slot_style::worlds_end_attribute::HEIGHT_SHARE).clamp(slot_style::worlds_end_attribute::MINIMUM_SIZE, slot_style::worlds_end_attribute::MAXIMUM_SIZE),
                rgba_to_hsla([slot_style::worlds_end_attribute::RED, slot_style::worlds_end_attribute::GREEN, slot_style::worlds_end_attribute::BLUE, slot.color[3]]),
                FontWeight::BOLD,
                false,
                false,
            ),
            "TXT_skill_name" => (
                (h * slot_style::skill_name::HEIGHT_SHARE).clamp(slot_style::skill_name::MINIMUM_SIZE, slot_style::skill_name::MAXIMUM_SIZE),
                rgba_to_hsla([slot_style::skill_name::RED, slot_style::skill_name::GREEN, slot_style::skill_name::BLUE, slot.color[3]]),
                FontWeight::BOLD,
                true,
                true,
            ),
            "TXT_skill_detail" => (
                (h * slot_style::skill_detail::HEIGHT_SHARE).clamp(slot_style::skill_detail::MINIMUM_SIZE, slot_style::skill_detail::MAXIMUM_SIZE),
                rgba_to_hsla([slot_style::skill_detail::RED, slot_style::skill_detail::GREEN, slot_style::skill_detail::BLUE, slot.color[3]]),
                FontWeight::BOLD,
                false,
                false,
            ),
            _ => {
                let fp_size = font_parameter
                    .filter(|p| p.point_size[1] > 1.0)
                    .map_or((h * slot_style::other::HEIGHT_SHARE).clamp(slot_style::other::MINIMUM_SIZE, slot_style::other::MAXIMUM_SIZE), |p| {
                        (p.point_size[1] * scene_to_px_y * slot.font_scale.clamp(MINIMUM_SCENE_FONT_SCALE, MAXIMUM_SCENE_FONT_SCALE)).clamp(slot_style::other::MINIMUM_SIZE, h.max(slot_style::other::MAXIMUM_SIZE))
                    });
                (fp_size, rgba_to_hsla(slot.color), FontWeight::BOLD, false, false)
            }
        };

        let weight = if font_parameter.is_some_and(|p| p.bold) {
            FontWeight::EXTRA_BOLD
        } else {
            base_weight
        };
        let font_size = base_font_size;

        let shadow_specification = if let Some(p) = font_parameter.filter(|p| p.display_shadow) {
            let mut delta_x = p.shadow_offset[0] * scene_to_px_x;
            let mut delta_y = p.shadow_offset[1] * scene_to_px_y;
            if delta_x.abs() < MINIMUM_SHADOW_OFFSET && delta_y.abs() < MINIMUM_SHADOW_OFFSET {
                delta_x = REPLACED_SHADOW_OFFSET;
                delta_y = REPLACED_SHADOW_OFFSET;
            }
            let scale = [
                p.shadow_color[0],
                p.shadow_color[1],
                p.shadow_color[2],
                p.shadow_color[3] * slot.color[3],
            ];
            Some((delta_x, delta_y, rgba_to_hsla(scale)))
        } else if default_shadow {
            Some((DEFAULT_SHADOW_OFFSET, DEFAULT_SHADOW_OFFSET, rgba_to_hsla([0.0, 0.0, 0.0, slot.color[3] * DEFAULT_SHADOW_ALPHA])))
        } else {
            None
        };

        let outline_specification = font_parameter.filter(|p| p.outline > MINIMUM_OUTLINE).map(|p| {
            let r = (p.outline * scene_to_px_y).clamp(MINIMUM_OUTLINE_RADIUS, MAXIMUM_OUTLINE_RADIUS);
            let oc = [
                p.outline_color[0],
                p.outline_color[1],
                p.outline_color[2],
                p.outline_color[3] * slot.color[3],
            ];
            (r, rgba_to_hsla(oc))
        });

        let marquee_speed = font_parameter
            .filter(|p| p.scroll_speed > MINIMUM_SCROLL_SPEED)
            .map_or(DEFAULT_SCROLL_SPEED, |p| p.scroll_speed)
            * slot.cast_scale[0].max(MINIMUM_CAST_SCALE);
        let use_marquee = use_marquee || font_parameter.is_some_and(|p| p.no_wrap_put_mode == NO_WRAP_MODE_MARQUEE);

        let clip = Bounds::new(point(px(x), px(y - 0.5 * h)), size(px(w), px(h * 2.0)));
        let is_rich = slot.cast_name == "TXT_skill_detail" || slot.text.contains("$n") || slot.text.contains("$c");
        window.with_content_mask(Some(ContentMask { bounds: clip }), |window| {
            if is_rich {
                let base_rgba = if slot.cast_name == "TXT_skill_detail" {
                    [slot_style::skill_detail::RED, slot_style::skill_detail::GREEN, slot_style::skill_detail::BLUE, slot.color[3]]
                } else {
                    slot.color
                };
                let parsed = parse_chunithm_rich_text(&slot.text, base_rgba);
                if parsed.is_empty() {
                    return;
                }
                let line_count = parsed.len().max(1) as f32;
                let max_line_font = (h / (line_count * RICH_LINE_HEIGHT)).clamp(MINIMUM_RICH_FONT_SIZE, MAXIMUM_FITTED_RICH_FONT_SIZE);
                let rich_font_size = font_parameter
                    .filter(|p| p.point_size[1] > 1.0)
                    .map_or(font_size, |p| (p.point_size[1] * scene_to_px_y * slot.font_scale.clamp(MINIMUM_SCENE_FONT_SCALE, MAXIMUM_SCENE_FONT_SCALE)).clamp(MINIMUM_RICH_FONT_SIZE, MAXIMUM_SCENE_RICH_FONT_SIZE))
                    .min(max_line_font);
                let paint_rich = |delta_x: f32, delta_y: f32, override_color: Option<Hsla>, window: &mut Window, context: &mut App| {
                    paint_rich_surfride_text(
                        window,
                        context,
                        x + delta_x,
                        y + delta_y,
                        w,
                        h,
                        slot.align,
                        &parsed,
                        rich_font_size,
                        weight,
                        override_color,
                    );
                };
                if let Some((delta_x, delta_y, shadow_color)) = shadow_specification {
                    paint_rich(delta_x, delta_y, Some(shadow_color), window, context);
                }
                if let Some((r, oc)) = outline_specification {
                    const DIRECTIONS: [(f32, f32); 8] = [
                        (-1.0, 0.0),
                        (1.0, 0.0),
                        (0.0, -1.0),
                        (0.0, 1.0),
                        (-0.707, -0.707),
                        (0.707, -0.707),
                        (-0.707, 0.707),
                        (0.707, 0.707),
                    ];
                    for (ox_direction, oy_direction) in DIRECTIONS {
                        paint_rich(ox_direction * r, oy_direction * r, Some(oc), window, context);
                    }
                }
                paint_rich(0.0, 0.0, None, window, context);
                return;
            }
            let box_height = if slot.cast_name == "T_music_artist" { raw_height } else { h };
            let text_y = match slot.valign {
                TextSlotVAlign::Top => y,
                TextSlotVAlign::Middle => y + (box_height - font_size * MIDDLE_ALIGNED_LINE_HEIGHT).max(0.0) * 0.5,
                TextSlotVAlign::Bottom => y + (box_height - font_size * BOTTOM_ALIGNED_LINE_HEIGHT).max(0.0),
            };
            let paint_one = |delta_x: f32, delta_y: f32, c: Hsla, text_cache: &mut HudTextCache, window: &mut Window, context: &mut App| {
                if use_marquee {
                    paint_marquee_text(
                        text_cache,
                        window,
                        context,
                        point(px(x + delta_x), px(text_y + delta_y)),
                        w,
                        marquee_speed,
                        animation_time,
                        &slot.text,
                        font_size,
                        c,
                        weight,
                    );
                } else {
                    match slot.align {
                        TextSlotAlign::Center => paint_centered_text(
                            text_cache,
                            window,
                            context,
                            point(px(x + w * 0.5 + delta_x), px(y + h * 0.5 + delta_y)),
                            &slot.text,
                            font_size,
                            c,
                            weight,
                        ),
                        TextSlotAlign::Right => paint_right_text(
                            text_cache,
                            window,
                            context,
                            point(px(x + w + delta_x), px(text_y + delta_y)),
                            &slot.text,
                            font_size,
                            c,
                            weight,
                        ),
                        TextSlotAlign::Left => paint_left_text(
                            text_cache,
                            window,
                            context,
                            point(px(x + delta_x), px(text_y + delta_y)),
                            &slot.text,
                            font_size,
                            c,
                            weight,
                        ),
                    }
                }
            };

            if let Some((delta_x, delta_y, shadow_color)) = shadow_specification {
                paint_one(delta_x, delta_y, shadow_color, text_cache, window, context);
            }
            if let Some((r, oc)) = outline_specification {
                const DIRECTIONS: [(f32, f32); 8] = [
                    (-1.0, 0.0),
                    (1.0, 0.0),
                    (0.0, -1.0),
                    (0.0, 1.0),
                    (-0.707, -0.707),
                    (0.707, -0.707),
                    (-0.707, 0.707),
                    (0.707, 0.707),
                ];
                for (ox_direction, oy_direction) in DIRECTIONS {
                    paint_one(ox_direction * r, oy_direction * r, oc, text_cache, window, context);
                }
            }
            paint_one(0.0, 0.0, color, text_cache, window, context);
        });
    }
}

pub(crate) fn rgba_to_hsla(c: [f32; 4]) -> Hsla {
    gpui::Rgba { r: c[0].clamp(0.0, 1.0), g: c[1].clamp(0.0, 1.0), b: c[2].clamp(0.0, 1.0), a: c[3].clamp(0.0, 1.0) }
        .into()
}

pub(crate) fn ui_rich_font(weight: FontWeight) -> Font {
    Font { weight, ..font(".SystemUIFont") }
}

/// One parsed line of CHUNITHM rich text (`$n` line breaks + `$c[RRGGBBAA]...$c` inline colors).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RichTextLine {
    text: String,
    /// `(byte_len, rgba)` runs covering `text.len()`.
    runs: Vec<(usize, [f32; 4])>,
}

/// Parses CHUNITHM rich markup (`$n` newline, `$c[RRGGBBAA]` or `$c[RRGGBB]` color push, `$c`
/// color reset) into lines of colored spans.
pub(crate) fn parse_chunithm_rich_text(raw: &str, base_color: [f32; 4]) -> Vec<RichTextLine> {
    let mut lines: Vec<RichTextLine> = Vec::new();
    let mut current_text = String::new();
    let mut current_runs: Vec<(usize, [f32; 4])> = Vec::new();
    let mut active_color = base_color;
    let bytes = raw.as_bytes();
    let mut i = 0usize;

    let push_chunk = |text: &mut String, runs: &mut Vec<(usize, [f32; 4])>, chunk: &str, color: [f32; 4]| {
        if chunk.is_empty() {
            return;
        }
        text.push_str(chunk);
        if let Some((last_length, last_color)) = runs.last_mut()
            && last_color.map(f32::to_bits) == color.map(f32::to_bits)
        {
            *last_length += chunk.len();
        } else {
            runs.push((chunk.len(), color));
        }
    };

    let flush_line = |lines: &mut Vec<RichTextLine>, text: &mut String, runs: &mut Vec<(usize, [f32; 4])>| {
        lines.push(RichTextLine { text: std::mem::take(text), runs: std::mem::take(runs) });
    };

    let mut plain_start = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            push_chunk(&mut current_text, &mut current_runs, &raw[plain_start..i], active_color);
            flush_line(&mut lines, &mut current_text, &mut current_runs);
            i += 1;
            plain_start = i;
        } else if bytes[i] == b'$' && i + 1 < bytes.len() {
            match bytes[i + 1] {
                b'n' | b'N' => {
                    push_chunk(&mut current_text, &mut current_runs, &raw[plain_start..i], active_color);
                    flush_line(&mut lines, &mut current_text, &mut current_runs);
                    i += MARKUP_TAG_LENGTH;
                    plain_start = i;
                }
                b'c' | b'C' => {
                    push_chunk(&mut current_text, &mut current_runs, &raw[plain_start..i], active_color);
                    if i + MARKUP_TAG_LENGTH < bytes.len()
                        && bytes[i + MARKUP_TAG_LENGTH] == b'['
                        && let Some(close_relative) = raw[i + COLOR_TAG_START_LENGTH..].find(']')
                    {
                        let hex = &raw[i + COLOR_TAG_START_LENGTH..i + COLOR_TAG_START_LENGTH + close_relative];
                        if let Some(parsed_color) = parse_hex_color(hex, base_color[3]) {
                            active_color = parsed_color;
                        }
                        i = i + COLOR_TAG_START_LENGTH + close_relative + 1;
                        plain_start = i;
                        continue;
                    }
                    active_color = base_color;
                    i += MARKUP_TAG_LENGTH;
                    plain_start = i;
                }
                _ => {
                    i += 1;
                }
            }
        } else {
            i += 1;
        }
    }
    if plain_start < bytes.len() {
        push_chunk(&mut current_text, &mut current_runs, &raw[plain_start..], active_color);
    }
    if !current_text.is_empty() || !lines.is_empty() {
        flush_line(&mut lines, &mut current_text, &mut current_runs);
    }
    lines.retain(|l| !l.text.is_empty());
    lines
}

pub(crate) fn parse_hex_color(hex: &str, parent_alpha: f32) -> Option<[f32; 4]> {
    let h = hex.trim();
    if h.len() != RGB_HEX_LENGTH && h.len() != RGBA_HEX_LENGTH {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], HEX_RADIX).ok()?;
    let g = u8::from_str_radix(&h[2..4], HEX_RADIX).ok()?;
    let b = u8::from_str_radix(&h[4..6], HEX_RADIX).ok()?;
    let a = if h.len() == RGBA_HEX_LENGTH { u8::from_str_radix(&h[6..8], HEX_RADIX).ok()? } else { 255 };
    Some([
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0,
        (f32::from(a) / 255.0) * parent_alpha.clamp(0.0, 1.0),
    ])
}

#[expect(clippy::too_many_arguments, reason = "multi-run GPUI rich text painter")]
pub(crate) fn paint_rich_surfride_text(
    window: &mut Window,
    context: &mut App,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    align: TextSlotAlign,
    lines: &[RichTextLine],
    font_size: f32,
    weight: FontWeight,
    override_color: Option<Hsla>,
) {
    let font = ui_rich_font(weight);
    let shape_all = |size: f32, window: &mut Window| {
        lines
            .iter()
            .map(|line| {
                let runs: Vec<TextRun> = line
                    .runs
                    .iter()
                    .map(|&(length, color)| TextRun {
                        len: length,
                        font: font.clone(),
                        color: override_color.unwrap_or_else(|| rgba_to_hsla(color)),
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    })
                    .collect();
                window.text_system().shape_line(SharedString::from(line.text.clone()), px(size), &runs, None)
            })
            .collect::<Vec<_>>()
    };

    let mut effective_size = font_size;
    let mut shaped_lines = shape_all(effective_size, window);
    let max_line_width = shaped_lines
        .iter()
        .map(|s| f32::from(s.width))
        .fold(0.0_f32, f32::max);
    if max_line_width > w && w > 1.0 {
        effective_size = (effective_size * (w / max_line_width)).clamp(MINIMUM_SHRUNK_RICH_FONT_SIZE, effective_size);
        shaped_lines = shape_all(effective_size, window);
    }

    let line_height = effective_size * RICH_LINE_HEIGHT;
    let total_height = line_height * shaped_lines.len() as f32;
    let start_y = y + (h - total_height).max(0.0) * 0.5;
    for (index, shaped) in shaped_lines.iter().enumerate() {
        let line_x = match align {
            TextSlotAlign::Center => x + (w - f32::from(shaped.width)) * 0.5,
            TextSlotAlign::Right => x + w - f32::from(shaped.width),
            TextSlotAlign::Left => x,
        };
        let line_y = start_y + index as f32 * line_height;
        let _ = shaped.paint(point(px(line_x), px(line_y)), px(line_height), TextAlign::Left, None, window, context);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_chunithm_skill_rich_text_colors_and_newlines() {
        let base = [0.2, 0.3, 0.4, 0.5];
        let raw = "ゲージ上昇UP $c[0000FFFF](230.00%)$c$nMISS判定10回で強制終了";
        let lines = parse_chunithm_rich_text(raw, base);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text, "ゲージ上昇UP (230.00%)");
        assert_eq!(lines[0].runs.len(), 2);
        assert_eq!(lines[0].runs[0].1, base);
        assert_eq!(lines[0].runs[1].1, [0.0, 0.0, 1.0, 0.5]);
        assert_eq!(lines[1].text, "MISS判定10回で強制終了");
        assert_eq!(lines[1].runs.len(), 1);
        assert_eq!(lines[1].runs[0].1, base);
    }
}
