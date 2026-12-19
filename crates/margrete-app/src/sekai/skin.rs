use gpui::{MeshMip, MeshTexture, RenderImage};
use margrete_sekai::kinds::{Action, NoteType, Role};
use std::sync::{Arc, LazyLock, OnceLock};

pub(super) struct Sprite {
    pixels: image::RgbaImage,
    mips: Vec<MeshMip>,
    mesh: OnceLock<Arc<MeshTexture>>,
    images: [OnceLock<Arc<RenderImage>>; 3],
}

impl Sprite {
    fn decode(bytes: &[u8]) -> Self {
        let pixels = image::load_from_memory(bytes).expect("embedded SEKAI sprite must decode").into_rgba8();
        let (width, height) = pixels.dimensions();
        let mips = (1..=Self::lod_count(width, height))
            .map(|level| {
                let mip = image::imageops::thumbnail(&pixels, (width >> level).max(1), (height >> level).max(1));
                MeshMip { width: mip.width(), height: mip.height(), rgba: mip.into_raw() }
            })
            .collect();
        Self { pixels, mips, mesh: OnceLock::new(), images: Default::default() }
    }

    fn lod_count(width: u32, height: u32) -> u32 {
        width.min(height).ilog2().saturating_sub(3).min(5)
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

    pub(super) fn image(&self, alpha: f32) -> Arc<RenderImage> {
        let index = if alpha < 0.5 {
            0
        } else if alpha < 1.0 {
            1
        } else {
            2
        };
        Arc::clone(self.images[index].get_or_init(|| {
            let mut pixels = self.pixels.clone();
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
        }
    };
}

sprites! {
    RING => "tex_tap_texturesheet_1", FLASH => "tex_tap_flare", PERFECT => "judge_perfect",
    ART => "miku", LOGO => "tex_title_logo_mult_01", FLOOR => "mask_2dmode_floor_grd",
    SCREEN => "tex_2dmode_jacket_nml_main", REFLECTION => "tex_2dmode_jacket_mirror_main",
    LEFT => "tex_2dmode_jacket_nml_l", RIGHT => "tex_2dmode_jacket_nml_r",
    BACKGROUND => "bg_sekai", LANE => "lane_base", DIVISIONS => "lane_line", JUDGE => "judgeLine",
    TAP => "notes_normal", FLICK => "notes_flick", CRITICAL => "notes_crtc", HOLD => "notes_long",
    TRACE => "notes_trace_long", TRACE_FLICK => "notes_trace_flick", TRACE_CRITICAL => "notes_trace_long_crtc",
    TICK => "notes_friction_among_long", TICK_CRITICAL => "notes_friction_among_crtcl",
    ARROW => "notes_flick_arrow_06", ARROW_CRITICAL => "notes_flick_arrow_crtcl_06",
}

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
