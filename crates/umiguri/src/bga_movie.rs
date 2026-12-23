//! Pure-Rust CRI USM (`CRID` / `@SFV`) BGA movie demuxer & asynchronous `ffmpeg` frame streamer.
//!
//! CHUNITHM BGA movies (`A000/movie/movie*/MOVIE_*.enc`) are standard CRI Sofdec2 USM containers
//! holding raw MPEG-1/2 elementary video packets inside `@SFV` (`dtype == 0`) chunks. This module
//! demuxes `@SFV` packets on a background thread, pipes them into `ffmpeg` to decode downscaled
//! 640×360 RGBA frames (fast to upload, crisp behind the 3D highway), and serves the frame nearest
//! to the current song timestamp without ever blocking the 120 FPS render thread.

use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufReader, Read as _, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;

use crate::dds::Texture;
use crate::raster::GpuTexture;

/// Decoded BGA video resolution (16:9, lightweight for 120 FPS software/GPU compositing).
const BGA_W: u32 = 640;
const BGA_H: u32 = 360;
const BGA_FPS: f64 = 24.0;
const BGA_MAX_BUFFERED_FRAMES: usize = 90;

/// CHUNITHM CRI Sofdec2 USM decryption key (`chusanApp.exe`, shared with CRI HCA BGM).
const CHUNITHM_USM_KEY: u64 = 0x0074_FF1F_CE26_4700;

/// Derives the 32-byte CRI Sofdec2 USM video XOR masks `(mask1, mask2)` from a 64-bit key.
fn derive_usm_video_masks(key64: u64) -> ([u8; 32], [u8; 32]) {
    let k = key64.to_le_bytes();
    let mut t = [0u8; 32];
    t[0] = k[0];
    t[1] = k[1];
    t[2] = k[2];
    t[3] = k[3].wrapping_sub(0x34);
    t[4] = k[4].wrapping_add(0xF9);
    t[5] = k[5] ^ 0x13;
    t[6] = k[6].wrapping_add(0x61);
    t[7] = !t[0];
    t[8] = t[2].wrapping_add(t[1]);
    t[9] = t[1].wrapping_sub(t[7]);
    t[10] = !t[2];
    t[11] = !t[1];
    t[12] = t[11].wrapping_add(t[9]);
    t[13] = t[8].wrapping_sub(t[3]);
    t[14] = !t[13];
    t[15] = t[10].wrapping_sub(t[11]);
    t[16] = t[8].wrapping_sub(t[15]);
    t[17] = t[16] ^ t[7];
    t[18] = !t[15];
    t[19] = t[3] ^ 0x10;
    t[20] = t[4].wrapping_sub(0x32);
    t[21] = t[5].wrapping_add(0xED);
    t[22] = t[6] ^ 0xF3;
    t[23] = t[19].wrapping_sub(t[15]);
    t[24] = t[21].wrapping_add(t[7]);
    t[25] = 0x21u8.wrapping_sub(t[19]);
    t[26] = t[20] ^ t[23];
    t[27] = t[22].wrapping_add(t[22]);
    t[28] = t[23].wrapping_add(0x44);
    t[29] = t[3].wrapping_add(t[4]);
    t[30] = t[5].wrapping_sub(t[22]);
    t[31] = t[29] ^ t[19];
    let m2 = t.map(|b| !b);
    (t, m2)
}

/// Decrypts one `@SFV` (`dtype == 0`) CRI USM video packet in place.
fn decrypt_usm_sfv_packet(buf: &mut [u8], m1: &[u8; 32], m2: &[u8; 32]) {
    if buf.len() < 0x240 {
        return;
    }
    let size = buf.len() - 0x40;
    let mut vm2 = *m2;
    for i in 0x100..size {
        let j = i & 0x1F;
        buf[0x40 + i] ^= vm2[j];
        vm2[j] = buf[0x40 + i] ^ m2[j];
    }
    let mut vm1 = *m1;
    for i in 0..0x100 {
        let j = i & 0x1F;
        vm1[j] ^= buf[0x140 + i];
        buf[0x40 + i] ^= vm1[j];
    }
}

/// Metadata parsed from a CRI USM (`CRID`) file header.
#[derive(Debug, Clone, Copy)]
pub struct UsmProbe {
    pub has_video: bool,
    pub fps: f64,
    pub sfv_packet_count: usize,
}

/// Probes a CRI USM (`.enc` / `.usm`) file to verify it contains valid `CRID` + `@SFV` video chunks.
#[must_use]
pub fn probe_usm_file(path: &Path) -> Option<UsmProbe> {
    let file = File::open(path).ok()?;
    let mut reader = BufReader::new(file);
    let mut hdr = [0u8; 32];
    reader.read_exact(&mut hdr).ok()?;
    if &hdr[0..4] != b"CRID" {
        return None;
    }
    let first_size = i64::from(u32::from_be_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]));
    reader.seek(SeekFrom::Current((first_size - 24).max(0))).ok()?;

    let mut has_video = false;
    let mut fps = BGA_FPS;
    let mut sfv_packet_count = 0usize;
    for _ in 0..256 {
        if reader.read_exact(&mut hdr).is_err() {
            break;
        }
        let magic = &hdr[0..4];
        let size = i64::from(u32::from_be_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]));
        let dtype = hdr[15];
        let rate = u32::from_be_bytes([hdr[20], hdr[21], hdr[22], hdr[23]]);
        if magic == b"@SFV" && dtype == 0 {
            has_video = true;
            sfv_packet_count += 1;
            if (100..=12000).contains(&rate) {
                fps = f64::from(rate) / 100.0;
            }
            if sfv_packet_count >= 4 {
                break;
            }
        }
        if size < 24 || reader.seek(SeekFrom::Current(size - 24)).is_err() {
            break;
        }
    }
    Some(UsmProbe { has_video, fps, sfv_packet_count })
}

struct DecodedFrame {
    time_secs: f64,
    tex: GpuTexture,
}

struct BgaSharedState {
    frames: VecDeque<DecodedFrame>,
    last_frame: Option<DecodedFrame>,
}

/// Background-streaming BGA movie player synced to chart playback time.
pub struct BgaMoviePlayer {
    path: PathBuf,
    fps: f64,
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    shared: Arc<Mutex<BgaSharedState>>,
    _worker: Option<thread::JoinHandle<()>>,
}

impl std::fmt::Debug for BgaMoviePlayer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BgaMoviePlayer")
            .field("path", &self.path)
            .field("fps", &self.fps)
            .finish_non_exhaustive()
    }
}

impl BgaMoviePlayer {
    /// Starts streaming `path` in the background (returns `None` if not a valid CRI USM video).
    #[must_use]
    pub fn open(path: &Path) -> Option<Self> {
        let probe = probe_usm_file(path)?;
        if !probe.has_video {
            return None;
        }
        let fps = if (10.0..=60.0).contains(&probe.fps) { probe.fps } else { BGA_FPS };
        let stop = Arc::new(AtomicBool::new(false));
        let paused = Arc::new(AtomicBool::new(false));
        let shared = Arc::new(Mutex::new(BgaSharedState {
            frames: VecDeque::with_capacity(BGA_MAX_BUFFERED_FRAMES),
            last_frame: None,
        }));

        let path_owned = path.to_path_buf();
        let stop_bg = Arc::clone(&stop);
        let paused_bg = Arc::clone(&paused);
        let shared_bg = Arc::clone(&shared);
        let worker = thread::Builder::new()
            .name("lumina-bga-usm".to_owned())
            .spawn(move || run_usm_decoder(&path_owned, fps, &stop_bg, &paused_bg, &shared_bg))
            .ok();

        Some(Self {
            path: path.to_path_buf(),
            fps,
            stop,
            paused,
            shared,
            _worker: worker,
        })
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Relaxed);
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    #[must_use]
    pub const fn fps(&self) -> f64 {
        self.fps
    }

    /// Returns the decoded [`GpuTexture`] closest to `song_time` without blocking.
    #[must_use]
    pub fn frame_at(&self, song_time: f64) -> Option<GpuTexture> {
        if song_time < 0.0 {
            return None;
        }
        let mut guard = self.shared.lock().ok()?;
        while let Some(front) = guard.frames.front() {
            if front.time_secs <= song_time {
                let popped = guard.frames.pop_front();
                if popped.is_some() {
                    guard.last_frame = popped;
                }
            } else {
                break;
            }
        }
        guard
            .last_frame
            .as_ref()
            .or_else(|| guard.frames.front())
            .map(|f| f.tex.clone())
    }
}

impl Drop for BgaMoviePlayer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn run_usm_decoder(
    path: &Path,
    fps: f64,
    stop: &AtomicBool,
    paused: &AtomicBool,
    shared: &Mutex<BgaSharedState>,
) {
    let scale_arg = format!("scale={BGA_W}:{BGA_H}");
    let fps_arg = format!("{fps:.3}");
    let Ok(mut child) = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-f",
            "mpegvideo",
            "-i",
            "pipe:0",
            "-vf",
            &format!("{scale_arg},fps={fps_arg}"),
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return;
    };

    let Some(mut stdin) = child.stdin.take() else {
        let _ = child.kill();
        return;
    };
    let Some(mut stdout) = child.stdout.take() else {
        let _ = child.kill();
        return;
    };

    // Feeder thread: demux and decrypt `@SFV` (`dtype == 0`) MPEG-1/2 elementary packets into ffmpeg stdin.
    let feed_path = path.to_path_buf();
    let is_encrypted = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("enc"));
    let (mask1, mask2) = derive_usm_video_masks(CHUNITHM_USM_KEY);
    let feed_stop = Arc::new(AtomicBool::new(false));
    let feed_stop_ref = Arc::clone(&feed_stop);
    let feeder = thread::Builder::new()
        .name("lumina-bga-demux".to_owned())
        .spawn(move || {
            let Ok(file) = File::open(&feed_path) else { return };
            let mut reader = BufReader::with_capacity(256 * 1024, file);
            let mut hdr = [0u8; 32];
            let mut payload = Vec::with_capacity(64 * 1024);
            while !feed_stop_ref.load(Ordering::Relaxed) {
                if reader.read_exact(&mut hdr).is_err() {
                    break;
                }
                let magic = &hdr[0..4];
                let size = u32::from_be_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as usize;
                let data_off = usize::from(u16::from_be_bytes([hdr[8], hdr[9]]));
                let pad_size = usize::from(u16::from_be_bytes([hdr[10], hdr[11]]));
                let dtype = hdr[15];
                if size < 24 {
                    break;
                }
                let rem = size - 24;
                if magic == b"@SFV" && dtype == 0 && data_off >= 24 {
                    let skip_head = data_off - 24;
                    let body_len = rem.saturating_sub(skip_head).saturating_sub(pad_size);
                    if skip_head > 0 && reader.seek(SeekFrom::Current(skip_head as i64)).is_err() {
                        break;
                    }
                    payload.resize(body_len, 0);
                    if reader.read_exact(&mut payload).is_err() {
                        break;
                    }
                    if pad_size > 0 && reader.seek(SeekFrom::Current(pad_size as i64)).is_err() {
                        break;
                    }
                    if is_encrypted {
                        decrypt_usm_sfv_packet(&mut payload, &mask1, &mask2);
                    }
                    if stdin.write_all(&payload).is_err() {
                        break;
                    }
                } else if reader.seek(SeekFrom::Current(rem as i64)).is_err() {
                    break;
                }
            }
            let _ = stdin.flush();
        })
        .ok();

    let frame_bytes = (BGA_W as usize) * (BGA_H as usize) * 4;
    let mut frame_idx = 0u64;
    while !stop.load(Ordering::Relaxed) {
        // Back-pressure + pause gate so we don't decode frames while paused or fill RAM.
        loop {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            if !paused.load(Ordering::Relaxed) {
                let len = shared.lock().map_or(0, |g| g.frames.len());
                if len < BGA_MAX_BUFFERED_FRAMES {
                    break;
                }
            }
            thread::sleep(std::time::Duration::from_millis(8));
        }
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let mut buf = vec![0u8; frame_bytes];
        if stdout.read_exact(&mut buf).is_err() {
            break;
        }
        let tex = GpuTexture::from_texture(Arc::new(Texture {
            width: BGA_W,
            height: BGA_H,
            rgba: buf,
            mips: Vec::new(),
        }));
        let time_secs = frame_idx as f64 / fps.max(1.0);
        frame_idx += 1;
        if let Ok(mut guard) = shared.lock() {
            guard.frames.push_back(DecodedFrame { time_secs, tex });
        }
    }

    feed_stop.store(true, Ordering::Relaxed);
    let _ = child.kill();
    let _ = child.wait();
    if let Some(h) = feeder {
        let _ = h.join();
    }
}

struct ActiveBgaSlot {
    player: Option<BgaMoviePlayer>,
    last_time: f64,
    paused: bool,
}

static ACTIVE_BGA: OnceLock<Mutex<ActiveBgaSlot>> = OnceLock::new();

/// Samples the global cached BGA movie player for `movie_path` at `song_time`.
/// Automatically starts streaming when a new movie is requested and restarts cleanly on seek-back.
#[must_use]
pub fn sample_global_bga_frame(movie_path: &Path, song_time: f64) -> Option<GpuTexture> {
    if song_time < 0.0 {
        return None;
    }
    let lock = ACTIVE_BGA.get_or_init(|| Mutex::new(ActiveBgaSlot { player: None, last_time: 0.0, paused: false }));
    let mut slot = lock.lock().ok()?;
    let need_reopen = slot.player.as_ref().is_none_or(|p| p.path() != movie_path)
        || (song_time + 1.0 < slot.last_time);
    if need_reopen {
        let player = BgaMoviePlayer::open(movie_path);
        if let Some(p) = &player {
            p.set_paused(slot.paused);
        }
        slot.player = player;
    }
    slot.last_time = song_time;
    slot.player.as_ref()?.frame_at(song_time)
}

/// Pauses or resumes background decoding for the active global BGA movie player while preserving
/// the currently frozen frame.
pub fn set_global_bga_paused(paused: bool) {
    let lock = ACTIVE_BGA.get_or_init(|| Mutex::new(ActiveBgaSlot { player: None, last_time: 0.0, paused: false }));
    if let Ok(mut slot) = lock.lock() {
        slot.paused = paused;
        if let Some(player) = &slot.player {
            player.set_paused(paused);
        }
    }
}

/// Stops any active global BGA movie decoder (e.g. when BGA is disabled or returning to editor).
pub fn stop_global_bga() {
    if let Some(lock) = ACTIVE_BGA.get()
        && let Ok(mut slot) = lock.lock()
    {
        slot.player = None;
        slot.last_time = 0.0;
        slot.paused = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probes_real_chunithm_usm_bga_movies() {
        let p = Path::new("/home/polaris/Documents/Chunithm Mate Plus/App/data/A000/movie/movie003998/MOVIE_Melodiniq.enc");
        if !p.is_file() {
            return;
        }
        let probe = probe_usm_file(p).expect("MOVIE_Melodiniq.enc is valid CRID USM");
        assert!(probe.has_video);
        assert!(probe.sfv_packet_count >= 4);
        assert!((probe.fps - 24.0).abs() < 1.0, "expected ~24fps, got {}", probe.fps);
    }
}
