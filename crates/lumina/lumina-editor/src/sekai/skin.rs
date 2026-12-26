use gpui::{MeshMip, MeshTexture, RenderImage};
use sekai_charting::kinds::{Action, NoteType, Role};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, OnceLock, RwLock};

/// Offset basis of the 64-bit FNV-1a hash.
pub(super) const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
/// Prime of the 64-bit FNV-1a hash.
pub(super) const FNV_PRIME: u64 = 0x0100_0000_01b3;
/// Binary logarithm of the smallest mip's shorter side: no mip gets smaller than 8 pixels.
const SMALLEST_MIP_LOGARITHM: u32 = 3;
/// Most mips made of one sprite.
const MIP_LIMIT: u32 = 5;
/// The baked custom stages are dropped once more than this many are kept.
const CUSTOM_STAGE_LIMIT: usize = 8;
/// How many directories below the chosen one are searched for sprites.
const SEARCH_DEPTH: usize = 4;
/// Pictures in the trace effect animation.
const TRACE_EFFECT_FRAMES: u8 = 4;

pub(super) struct Sprite {
    pixels: Arc<image::RgbaImage>,
    mips: Arc<Vec<MeshMip>>,
    mesh: OnceLock<Arc<MeshTexture>>,
    images: Mutex<HashMap<(u8, u32), Arc<RenderImage>>>,
}

impl Sprite {
    fn decode(bytes: &[u8]) -> Option<Self> {
        image::load_from_memory(bytes)
            .ok()
            .map(|image| Self::new(image.into_rgba8()))
    }

    pub(super) fn new(pixels: image::RgbaImage) -> Self {
        let (width, height) = pixels.dimensions();
        let mips: Vec<MeshMip> = (1..=Self::lod_count(width, height))
            .map(|level| {
                let mip = image::imageops::thumbnail(
                    &pixels,
                    (width >> level).max(1),
                    (height >> level).max(1),
                );
                MeshMip {
                    width: mip.width(),
                    height: mip.height(),
                    rgba: mip.into_raw(),
                }
            })
            .collect();
        Self {
            pixels: Arc::new(pixels),
            mips: Arc::new(mips),
            mesh: OnceLock::new(),
            images: Mutex::default(),
        }
    }

    fn lod_count(width: u32, height: u32) -> u32 {
        width
            .min(height)
            .ilog2()
            .saturating_sub(SMALLEST_MIP_LOGARITHM)
            .min(MIP_LIMIT)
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

    pub(super) fn texture(&self) -> Arc<MeshTexture> {
        Arc::clone(self.mesh.get_or_init(|| {
            let (width, height) = self.pixels.dimensions();
            let pixels = Arc::clone(&self.pixels);
            let mips = Arc::clone(&self.mips);
            Arc::new(MeshTexture::new(
                width,
                height,
                Box::new(move || {
                    let base = MeshMip {
                        width,
                        height,
                        rgba: pixels.as_raw().clone(),
                    };
                    std::iter::once(base).chain(mips.iter().cloned()).collect()
                }),
            ))
        }))
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "texture widths are far below 2^24"
    )]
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
        let mut images = self
            .images
            .lock()
            .expect("sprite image cache lock is never poisoned");
        Arc::clone(images.entry((bucket, level)).or_insert_with(|| {
            let mut pixels = if level == 0 {
                (*self.pixels).clone()
            } else {
                image::imageops::thumbnail(&*self.pixels, full_width >> level, full_height >> level)
            };
            for pixel in pixels.pixels_mut() {
                pixel.0.swap(0, 2);
                pixel[3] = (f32::from(pixel[3]) * alpha).round() as u8;
            }
            Arc::new(RenderImage::new(vec![image::Frame::new(pixels)]))
        }))
    }
}

macro_rules! sekai_keys {
    ($($id:ident => $file:literal),* $(,)?) => {
        $(pub(super) const $id: &str = $file;)*

        pub(super) const ALL_KEYS: &[&str] = &[$($file),*];
    };
}

sekai_keys! {
    RING_2 => "tex_tap_texturesheet",
    RING => "tex_tap_texturesheet_1",
    FLASH => "tex_tap_flare",
    PERFECT => "judge_perfect",
    ART => "miku",
    FLOOR => "mask_2dmode_floor_grd",
    WINDOW => "bg_2dmode_window_nml",
    WINDOW_MIRROR => "bg_2dmode_window_mirror",
    SCREEN => "tex_2dmode_jacket_nml_main",
    REFLECTION => "tex_2dmode_jacket_mirror_main",
    SCREEN_MASK => "mask_2dmode_jacket_nml_main",
    REFLECTION_MASK => "mask_2dmode_jacket_mirror_main",
    LEFT => "tex_2dmode_jacket_nml_l",
    LEFT_MIRROR => "tex_2dmode_jacket_mirror_l",
    RIGHT => "tex_2dmode_jacket_nml_r",
    RIGHT_MIRROR => "tex_2dmode_jacket_mirror_r",
    RIGHT_MASK => "mask_2dmode_jacket_nml_r",
    RIGHT_MIRROR_MASK => "mask_2dmode_jacket_mirror_r",
    BACKGROUND => "bg_2dmode_default",
    LANE => "lane_base",
    DIVISIONS => "lane_line",
    JUDGE => "judgeLine",
    SIMULTANEOUS_LINE => "simultaneousLine",
    LONG_LINE_NORMAL => "longNoteLine_0",
    LONG_LINE_CRITICAL => "longNoteLine_1",
    TRACE_EFFECT_0 => "traceLine_eff_0",
    TRACE_EFFECT_1 => "traceLine_eff_1",
    TRACE_EFFECT_2 => "traceLine_eff_2",
    TRACE_EFFECT_3 => "traceLine_eff_3",
    TAP => "notes_normal",
    FLICK => "notes_flick",
    CRITICAL => "notes_crtc",
    HOLD => "notes_long",
    TRACE => "notes_trace_long",
    TRACE_FLICK => "notes_trace_flick",
    TRACE_CRITICAL => "notes_trace_long_crtc",
    TICK => "notes_friction_among_long",
    TICK_CRITICAL => "notes_friction_among_crtcl",
    TICK_FLICK => "notes_friction_among_flick",
    ARROW => "notes_flick_arrow_06",
    ARROW_DIAG => "notes_flick_arrow_06_diagonal",
    ARROW_CRITICAL => "notes_flick_arrow_crtcl_06",
    ARROW_DIAG_CRITICAL => "notes_flick_arrow_crtcl_06_diagonal",
    HUD_SCORE_BASE => "hud_bg_scoreGauge",
    HUD_LIFE_BASE => "hud_bg_lifeGauge",
    HUD_GAUGE_BASE => "hud_gauge_base_h16_dbl",
    HUD_LIFE_BAR => "hud_bar_lifeGauge_gn",
    HUD_SCORE_BAR => "hud_gauge_bar_ingame_freeLive_s",
    HUD_HEART => "hud_icon_heart_gn",
    HUD_PAUSE => "hud_btn_stop",
    HUD_MARK => "hud_meter_mark",
    HUD_S => "hud_S",
    HUD_A => "hud_A",
    HUD_B => "hud_B",
    HUD_C => "hud_C",
    HUD_RANK_S => "hud_score_S",
    HUD_RANK_A => "hud_score_A",
    HUD_RANK_B => "hud_score_B",
    HUD_RANK_C => "hud_score_C",
    HUD_RANK_D => "hud_score_D",
    HUD_RANK_LABEL => "hud_txt_scoreRank_ingame_wh",
    HUD_COMBO => "hud_txt_combo_pr",
    HUD_COMBO_GLOW => "hud_eff_combo",
    DIGIT_0 => "hud_number_48px_0_wh",
    DIGIT_1 => "hud_number_48px_1_wh",
    DIGIT_2 => "hud_number_48px_2_wh",
    DIGIT_3 => "hud_number_48px_3_wh",
    DIGIT_4 => "hud_number_48px_4_wh",
    DIGIT_5 => "hud_number_48px_5_wh",
    DIGIT_6 => "hud_number_48px_6_wh",
    DIGIT_7 => "hud_number_48px_7_wh",
    DIGIT_8 => "hud_number_48px_8_wh",
    DIGIT_9 => "hud_number_48px_9_wh",
    DIGIT_SHADOW_0 => "hud_number_48px_shadow_0",
    DIGIT_SHADOW_1 => "hud_number_48px_shadow_1",
    DIGIT_SHADOW_2 => "hud_number_48px_shadow_2",
    DIGIT_SHADOW_3 => "hud_number_48px_shadow_3",
    DIGIT_SHADOW_4 => "hud_number_48px_shadow_4",
    DIGIT_SHADOW_5 => "hud_number_48px_shadow_5",
    DIGIT_SHADOW_6 => "hud_number_48px_shadow_6",
    DIGIT_SHADOW_7 => "hud_number_48px_shadow_7",
    DIGIT_SHADOW_8 => "hud_number_48px_shadow_8",
    DIGIT_SHADOW_9 => "hud_number_48px_shadow_9",
    COMBO_0 => "hud_number_combo_ap_154px_0_rbw",
    COMBO_1 => "hud_number_combo_ap_154px_1_rbw",
    COMBO_2 => "hud_number_combo_ap_154px_2_rbw",
    COMBO_3 => "hud_number_combo_ap_154px_3_rbw",
    COMBO_4 => "hud_number_combo_ap_154px_4_rbw",
    COMBO_5 => "hud_number_combo_ap_154px_5_rbw",
    COMBO_6 => "hud_number_combo_ap_154px_6_rbw",
    COMBO_7 => "hud_number_combo_ap_154px_7_rbw",
    COMBO_8 => "hud_number_combo_ap_154px_8_rbw",
    COMBO_9 => "hud_number_combo_ap_154px_9_rbw",
}

pub(super) const DIGITS: [&str; 10] = [
    DIGIT_0, DIGIT_1, DIGIT_2, DIGIT_3, DIGIT_4, DIGIT_5, DIGIT_6, DIGIT_7, DIGIT_8, DIGIT_9,
];
pub(super) const DIGIT_SHADOWS: [&str; 10] = [
    DIGIT_SHADOW_0,
    DIGIT_SHADOW_1,
    DIGIT_SHADOW_2,
    DIGIT_SHADOW_3,
    DIGIT_SHADOW_4,
    DIGIT_SHADOW_5,
    DIGIT_SHADOW_6,
    DIGIT_SHADOW_7,
    DIGIT_SHADOW_8,
    DIGIT_SHADOW_9,
];
pub(super) const COMBO_DIGITS: [&str; 10] = [
    COMBO_0, COMBO_1, COMBO_2, COMBO_3, COMBO_4, COMBO_5, COMBO_6, COMBO_7, COMBO_8, COMBO_9,
];

pub(crate) struct SekaiSkin {
    sprites: HashMap<&'static str, Arc<Sprite>>,
    stage: OnceLock<Option<Arc<Sprite>>>,
    custom_stages: std::sync::Mutex<HashMap<u64, Option<Arc<Sprite>>>>,
}

impl SekaiSkin {
    fn empty() -> Self {
        Self {
            sprites: HashMap::new(),
            stage: OnceLock::new(),
            custom_stages: std::sync::Mutex::new(HashMap::new()),
        }
    }

    fn load_external(directory: &Path) -> Self {
        let mut index: HashMap<String, PathBuf> = HashMap::new();
        collect_pngs(&resolve_asset_directory(directory), &mut index, 0);
        let jobs: Vec<(&'static str, PathBuf)> = ALL_KEYS
            .iter()
            .filter_map(|&key| {
                index
                    .get(&key.to_ascii_lowercase())
                    .map(|path| (key, path.clone()))
            })
            .collect();
        let worker_count = std::thread::available_parallelism()
            .map(std::num::NonZeroUsize::get)
            .unwrap_or(4)
            .clamp(1, 8)
            .min(jobs.len().max(1));
        let chunk_size = jobs.len().div_ceil(worker_count).max(1);
        let mut sprites = HashMap::with_capacity(jobs.len());
        std::thread::scope(|scope| {
            let handles: Vec<_> = jobs
                .chunks(chunk_size)
                .map(|chunk| {
                    scope.spawn(move || {
                        let mut decoded = Vec::with_capacity(chunk.len());
                        for (key, path) in chunk {
                            if let Ok(bytes) = std::fs::read(path)
                                && let Some(sprite) = Sprite::decode(&bytes)
                            {
                                decoded.push((*key, Arc::new(sprite)));
                            }
                        }
                        decoded
                    })
                })
                .collect();
            for handle in handles {
                if let Ok(decoded) = handle.join() {
                    sprites.extend(decoded);
                }
            }
        });
        Self {
            sprites,
            stage: OnceLock::new(),
            custom_stages: std::sync::Mutex::new(HashMap::new()),
        }
    }

    pub(crate) fn has_sprites(&self) -> bool {
        !self.sprites.is_empty()
    }

    pub(super) fn get(&self, key: &str) -> Option<&Arc<Sprite>> {
        self.sprites.get(key)
    }

    pub(super) fn stage(&self) -> Option<&Arc<Sprite>> {
        self.stage
            .get_or_init(|| super::stage::bake(self, None).map(|image| Arc::new(Sprite::new(image))))
            .as_ref()
    }

    pub(super) fn stage_for(&self, jacket_bytes: Option<&[u8]>) -> Option<Arc<Sprite>> {
        let Some(bytes) = jacket_bytes else {
            return self.stage().cloned();
        };
        let mut hash: u64 = FNV_OFFSET_BASIS;
        for &b in bytes {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(FNV_PRIME);
        }
        if let Ok(guard) = self.custom_stages.lock()
            && let Some(cached) = guard.get(&hash)
        {
            return cached.clone();
        }
        let baked = Sprite::decode(bytes)
            .and_then(|sprite| super::stage::bake(self, Some(&sprite)))
            .map(|image| Arc::new(Sprite::new(image)));
        if let Ok(mut guard) = self.custom_stages.lock() {
            if guard.len() > CUSTOM_STAGE_LIMIT {
                guard.clear();
            }
            guard.insert(hash, baked.clone());
        }
        baked
    }

    pub(super) fn body(&self, note_type: NoteType) -> Option<&Arc<Sprite>> {
        let key = match note_type.action {
            Action::Damage | Action::Anchor | Action::HiddenDamageTick | Action::HiddenTick => {
                return None;
            }
            Action::Tick if note_type.critical => TICK_CRITICAL,
            Action::Tick => TICK,
            action if action.is_trace() && note_type.critical => TRACE_CRITICAL,
            Action::TraceFlick => TRACE_FLICK,
            Action::Trace => TRACE,
            _ if note_type.critical => CRITICAL,
            Action::Flick => FLICK,
            _ if note_type.role != Role::Single => HOLD,
            _ => TAP,
        };
        self.get(key)
    }

    pub(super) fn tick_diamond(&self, note_type: NoteType) -> Option<&Arc<Sprite>> {
        let key = if note_type.critical {
            TICK_CRITICAL
        } else if note_type.action == Action::TraceFlick {
            TICK_FLICK
        } else {
            TICK
        };
        self.get(key)
    }

    pub(super) fn arrow(&self, critical: bool) -> Option<&Arc<Sprite>> {
        self.get(if critical { ARROW_CRITICAL } else { ARROW })
    }

    pub(super) fn arrow_for(&self, critical: bool, diagonal: bool) -> Option<&Arc<Sprite>> {
        let key = match (critical, diagonal) {
            (false, false) => ARROW,
            (false, true) => ARROW_DIAG,
            (true, false) => ARROW_CRITICAL,
            (true, true) => ARROW_DIAG_CRITICAL,
        };
        self.get(key)
    }

    pub(super) fn long_line(&self, critical: bool) -> Option<&Arc<Sprite>> {
        self.get(if critical {
            LONG_LINE_CRITICAL
        } else {
            LONG_LINE_NORMAL
        })
    }

    pub(super) fn trace_effect(&self, frame: u8) -> Option<&Arc<Sprite>> {
        const FRAMES: [&str; 4] = [TRACE_EFFECT_0, TRACE_EFFECT_1, TRACE_EFFECT_2, TRACE_EFFECT_3];
        self.get(FRAMES[usize::from(frame % TRACE_EFFECT_FRAMES)])
    }
}

fn resolve_asset_directory(path: &Path) -> PathBuf {
    if path.is_file()
        && let Some(parent) = path.parent()
    {
        let extracted = parent.join("extracted");
        if extracted.is_dir() {
            return extracted;
        }
        return parent.to_path_buf();
    }
    let extracted = path.join("extracted");
    if extracted.is_dir() {
        return extracted;
    }
    path.to_path_buf()
}

fn collect_pngs(directory: &Path, out: &mut HashMap<String, PathBuf>, depth: usize) {
    if depth > SEARCH_DEPTH {
        return;
    }
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_pngs(&path, out, depth + 1);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("png"))
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
        {
            out.entry(stem.to_ascii_lowercase()).or_insert(path);
        }
    }
}

struct ActiveSkin {
    loaded: bool,
    directory: String,
    skin: Arc<SekaiSkin>,
}

static ACTIVE: LazyLock<RwLock<ActiveSkin>> = LazyLock::new(|| {
    RwLock::new(ActiveSkin {
        loaded: false,
        directory: String::new(),
        skin: Arc::new(SekaiSkin::empty()),
    })
});

const EXTRACT_SCRIPT: &str = include_str!("extract_sekai.py");

pub(crate) fn default_data_directory() -> PathBuf {
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME")
        && !xdg.is_empty()
    {
        return PathBuf::from(xdg).join("lumina").join("sekai");
    }
    if let Some(home) = std::env::var_os("HOME")
        && !home.is_empty()
    {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("lumina")
            .join("sekai");
    }
    PathBuf::from("sekai")
}

pub(crate) fn effective_data_directory(configured: &str) -> PathBuf {
    let trimmed = configured.trim();
    if trimmed.is_empty() {
        default_data_directory()
    } else {
        PathBuf::from(trimmed)
    }
}

pub(crate) fn extract_xapk(source: &Path, destination: &Path) -> Result<(usize, usize), String> {
    use std::io::Write as _;
    use std::process::{Command, Stdio};

    if !source.exists() {
        return Err(format!("File not found: {}", source.display()));
    }
    std::fs::create_dir_all(destination)
        .map_err(|e| format!("Failed to create {}: {e}", destination.display()))?;

    let mut child = Command::new("uv")
        .args([
            "run", "--with", "UnityPy", "--with", "pillow", "python3", "-",
        ])
        .arg(source)
        .arg(destination)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to launch uv: {e}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(EXTRACT_SCRIPT.as_bytes())
            .map_err(|e| format!("Failed to write extractor script: {e}"))?;
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("Extractor failed: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let message = stderr
            .lines()
            .last()
            .unwrap_or("Unknown extraction error")
            .trim();
        return Err(format!("Extraction failed: {message}"));
    }

    Ok(scan_directory(&destination.to_string_lossy()))
}

pub(crate) fn configure(directory: &str) {
    configure_inner(directory, false);
}

pub(crate) fn reload(directory: &str) {
    configure_inner(directory, true);
}

fn configure_inner(directory: &str, force: bool) {
    let resolved = effective_data_directory(directory);
    let resolved_text = resolved.to_string_lossy().into_owned();
    if !force {
        let guard = ACTIVE.read().expect("sekai skin lock is never poisoned");
        if guard.loaded && guard.directory == resolved_text {
            return;
        }
    }
    let skin = Arc::new(SekaiSkin::load_external(&resolved));
    let mut guard = ACTIVE.write().expect("sekai skin lock is never poisoned");
    guard.loaded = true;
    guard.directory = resolved_text;
    guard.skin = skin;
}

pub(crate) fn current() -> Arc<SekaiSkin> {
    Arc::clone(
        &ACTIVE
            .read()
            .expect("sekai skin lock is never poisoned")
            .skin,
    )
}

pub(crate) fn scan_directory(directory: &str) -> (usize, usize) {
    let target = effective_data_directory(directory);
    let mut index = HashMap::new();
    collect_pngs(&resolve_asset_directory(&target), &mut index, 0);
    let found = ALL_KEYS
        .iter()
        .filter(|k| index.contains_key(&k.to_ascii_lowercase()))
        .count();
    (found, ALL_KEYS.len())
}

pub(super) fn preload() {
    let skin = current();
    let _ = skin.stage();
}
