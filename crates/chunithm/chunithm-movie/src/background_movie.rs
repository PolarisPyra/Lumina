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

use lumina_graphics::dds::Texture;
use lumina_graphics::raster::GpuTexture;

/// Decoded BGA video resolution (16:9, lightweight for 120 FPS software/GPU compositing).
const BGA_WIDTH: u32 = 640;
const BGA_HEIGHT: u32 = 360;
const BGA_FPS: f64 = 24.0;
const BGA_MAX_BUFFERED_FRAMES: usize = 90;

/// CHUNITHM CRI Sofdec2 USM decryption key (`chusanApp.exe`, shared with CRI HCA BGM).
const CHUNITHM_USM_KEY: u64 = 0x0074_FF1F_CE26_4700;

/// Bytes per pixel of the `rgba` frames that `ffmpeg` writes.
const RGBA_BYTES_PER_PIXEL: usize = 4;

/// Most chunks after the `CRID` header that a probe looks at.
const PROBE_MAX_CHUNKS: usize = 256;
/// Video packets after which a probe has seen enough.
const PROBE_SUFFICIENT_VIDEO_PACKETS: usize = 4;
/// Values of the frame rate field that a probe believes, 1 to 120 frames per second.
const PLAUSIBLE_FRAME_RATE_FIELD: std::ops::RangeInclusive<u32> = 100..=12000;
/// The frame rate field counts hundredths of a frame per second.
const FRAME_RATE_FIELD_UNITS_PER_FRAME: f64 = 100.0;
/// Frame rates a movie plays at; any other falls back to [`BGA_FPS`].
const ACCEPTED_FRAMES_PER_SECOND: std::ops::RangeInclusive<f64> = 10.0..=60.0;
/// Lower limit of the frame rate that turns a frame number into a time.
const MINIMUM_FRAMES_PER_SECOND: f64 = 1.0;

const DEMUX_READ_BUFFER_BYTES: usize = 256 * 1024;
const DEMUX_INITIAL_PAYLOAD_BYTES: usize = 64 * 1024;
/// Pause between two looks at the frame buffer while it is full or playback is paused.
const DECODER_IDLE_WAIT_MILLISECONDS: u64 = 8;
/// How far the song time may go back before the movie starts again from the beginning.
const SEEK_BACK_TOLERANCE_SECONDS: f64 = 1.0;

/// The big-endian header in front of every chunk of a CRI USM file.
mod usm_chunk {
    pub const HEADER_LENGTH: usize = 32;
    /// Four letters, such as `CRID` or `@SFV`.
    pub const MAGIC: std::ops::Range<usize> = 0..4;
    /// Length of the chunk without the magic and this field itself.
    pub const SIZE: usize = 4;
    /// Start of the payload, counted from the end of the size field.
    pub const PAYLOAD_OFFSET: usize = 8;
    /// Filler bytes after the payload.
    pub const PADDING_SIZE: usize = 10;
    pub const PAYLOAD_TYPE: usize = 15;
    /// Frames per second times 100.
    pub const FRAME_RATE: usize = 20;

    /// Payload type of the packets that hold the stream itself.
    pub const PAYLOAD_TYPE_STREAM: u8 = 0;
    /// Header bytes that the size field and the payload offset count.
    pub const HEADER_LENGTH_AFTER_SIZE: usize = 24;
    /// [`HEADER_LENGTH_AFTER_SIZE`] for seeking.
    pub const HEADER_LENGTH_AFTER_SIZE_SIGNED: i64 = 24;
}

/// Layout of an encrypted video packet.
mod usm_cipher {
    pub const MASK_LENGTH: usize = 32;
    /// Keeps the part of a position that selects a mask byte.
    pub const MASK_INDEX_BITS: usize = 0x1F;
    /// Shorter packets are not encrypted.
    pub const MINIMUM_PACKET_LENGTH: usize = 0x240;
    /// Bytes at the start of a packet that are never encrypted.
    pub const CLEAR_LENGTH: usize = 0x40;
    /// Length of the section after the clear bytes, which uses the first mask. The rest of the
    /// packet uses the second mask.
    pub const FIRST_SECTION_LENGTH: usize = 0x100;
    /// Start of the decrypted bytes that change the first mask, right after the first section.
    pub const FIRST_SECTION_FEEDBACK_OFFSET: usize = 0x140;
}

/// Fixed numbers that the mask derivation mixes in, named after the byte of the key or of the
/// first mask that they are combined with or produce.
mod mask_derivation {
    pub const KEY_BYTE_3_SUBTRAHEND: u8 = 0x34;
    pub const KEY_BYTE_4_ADDEND: u8 = 0xF9;
    pub const KEY_BYTE_5_XOR: u8 = 0x13;
    pub const KEY_BYTE_6_ADDEND: u8 = 0x61;
    pub const MASK_BYTE_19_XOR: u8 = 0x10;
    pub const MASK_BYTE_20_SUBTRAHEND: u8 = 0x32;
    pub const MASK_BYTE_21_ADDEND: u8 = 0xED;
    pub const MASK_BYTE_22_XOR: u8 = 0xF3;
    pub const MASK_BYTE_25_MINUEND: u8 = 0x21u8;
    pub const MASK_BYTE_28_ADDEND: u8 = 0x44;
}

/// Derives the 32-byte CRI Sofdec2 USM video XOR masks `(mask1, mask2)` from a 64-bit key.
fn derive_usm_video_masks(key64: u64) -> ([u8; usm_cipher::MASK_LENGTH], [u8; usm_cipher::MASK_LENGTH]) {
    let k = key64.to_le_bytes();
    let mut t = [0u8; usm_cipher::MASK_LENGTH];
    t[0] = k[0];
    t[1] = k[1];
    t[2] = k[2];
    t[3] = k[3].wrapping_sub(mask_derivation::KEY_BYTE_3_SUBTRAHEND);
    t[4] = k[4].wrapping_add(mask_derivation::KEY_BYTE_4_ADDEND);
    t[5] = k[5] ^ mask_derivation::KEY_BYTE_5_XOR;
    t[6] = k[6].wrapping_add(mask_derivation::KEY_BYTE_6_ADDEND);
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
    t[19] = t[3] ^ mask_derivation::MASK_BYTE_19_XOR;
    t[20] = t[4].wrapping_sub(mask_derivation::MASK_BYTE_20_SUBTRAHEND);
    t[21] = t[5].wrapping_add(mask_derivation::MASK_BYTE_21_ADDEND);
    t[22] = t[6] ^ mask_derivation::MASK_BYTE_22_XOR;
    t[23] = t[19].wrapping_sub(t[15]);
    t[24] = t[21].wrapping_add(t[7]);
    t[25] = mask_derivation::MASK_BYTE_25_MINUEND.wrapping_sub(t[19]);
    t[26] = t[20] ^ t[23];
    t[27] = t[22].wrapping_add(t[22]);
    t[28] = t[23].wrapping_add(mask_derivation::MASK_BYTE_28_ADDEND);
    t[29] = t[3].wrapping_add(t[4]);
    t[30] = t[5].wrapping_sub(t[22]);
    t[31] = t[29] ^ t[19];
    let m2 = t.map(|b| !b);
    (t, m2)
}

/// Decrypts one `@SFV` (`dtype == 0`) CRI USM video packet in place.
fn decrypt_usm_video_packet(buffer: &mut [u8], m1: &[u8; usm_cipher::MASK_LENGTH], m2: &[u8; usm_cipher::MASK_LENGTH]) {
    if buffer.len() < usm_cipher::MINIMUM_PACKET_LENGTH {
        return;
    }
    let size = buffer.len() - usm_cipher::CLEAR_LENGTH;
    let mut vm2 = *m2;
    for i in usm_cipher::FIRST_SECTION_LENGTH..size {
        let j = i & usm_cipher::MASK_INDEX_BITS;
        buffer[usm_cipher::CLEAR_LENGTH + i] ^= vm2[j];
        vm2[j] = buffer[usm_cipher::CLEAR_LENGTH + i] ^ m2[j];
    }
    let mut vm1 = *m1;
    for i in 0..usm_cipher::FIRST_SECTION_LENGTH {
        let j = i & usm_cipher::MASK_INDEX_BITS;
        vm1[j] ^= buffer[usm_cipher::FIRST_SECTION_FEEDBACK_OFFSET + i];
        buffer[usm_cipher::CLEAR_LENGTH + i] ^= vm1[j];
    }
}

/// Metadata parsed from a CRI USM (`CRID`) file header.
#[derive(Debug, Clone, Copy)]
pub struct UsmProbe {
    pub has_video: bool,
    pub fps: f64,
    pub video_packet_count: usize,
}

/// Probes a CRI USM (`.enc` / `.usm`) file to verify it contains valid `CRID` + `@SFV` video chunks.
#[must_use]
pub fn probe_usm_file(path: &Path) -> Option<UsmProbe> {
    let file = File::open(path).ok()?;
    let mut reader = BufReader::new(file);
    let mut header = [0u8; usm_chunk::HEADER_LENGTH];
    reader.read_exact(&mut header).ok()?;
    if &header[usm_chunk::MAGIC] != b"CRID" {
        return None;
    }
    let first_size = i64::from(u32::from_be_bytes([header[usm_chunk::SIZE], header[usm_chunk::SIZE + 1], header[usm_chunk::SIZE + 2], header[usm_chunk::SIZE + 3]]));
    reader.seek(SeekFrom::Current((first_size - usm_chunk::HEADER_LENGTH_AFTER_SIZE_SIGNED).max(0))).ok()?;

    let mut has_video = false;
    let mut fps = BGA_FPS;
    let mut video_packet_count = 0usize;
    for _ in 0..PROBE_MAX_CHUNKS {
        if reader.read_exact(&mut header).is_err() {
            break;
        }
        let magic = &header[usm_chunk::MAGIC];
        let size = i64::from(u32::from_be_bytes([header[usm_chunk::SIZE], header[usm_chunk::SIZE + 1], header[usm_chunk::SIZE + 2], header[usm_chunk::SIZE + 3]]));
        let dtype = header[usm_chunk::PAYLOAD_TYPE];
        let rate = u32::from_be_bytes([header[usm_chunk::FRAME_RATE], header[usm_chunk::FRAME_RATE + 1], header[usm_chunk::FRAME_RATE + 2], header[usm_chunk::FRAME_RATE + 3]]);
        if magic == b"@SFV" && dtype == usm_chunk::PAYLOAD_TYPE_STREAM {
            has_video = true;
            video_packet_count += 1;
            if (PLAUSIBLE_FRAME_RATE_FIELD).contains(&rate) {
                fps = f64::from(rate) / FRAME_RATE_FIELD_UNITS_PER_FRAME;
            }
            if video_packet_count >= PROBE_SUFFICIENT_VIDEO_PACKETS {
                break;
            }
        }
        if size < usm_chunk::HEADER_LENGTH_AFTER_SIZE_SIGNED || reader.seek(SeekFrom::Current(size - usm_chunk::HEADER_LENGTH_AFTER_SIZE_SIGNED)).is_err() {
            break;
        }
    }
    Some(UsmProbe { has_video, fps, video_packet_count })
}

struct DecodedFrame {
    time_seconds: f64,
    texture: GpuTexture,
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
        let fps = if (ACCEPTED_FRAMES_PER_SECOND).contains(&probe.fps) { probe.fps } else { BGA_FPS };
        let stop = Arc::new(AtomicBool::new(false));
        let paused = Arc::new(AtomicBool::new(false));
        let shared = Arc::new(Mutex::new(BgaSharedState {
            frames: VecDeque::with_capacity(BGA_MAX_BUFFERED_FRAMES),
            last_frame: None,
        }));

        let path_owned = path.to_path_buf();
        let stop_background = Arc::clone(&stop);
        let paused_background = Arc::clone(&paused);
        let shared_background = Arc::clone(&shared);
        let worker = thread::Builder::new()
            .name("lumina-bga-usm".to_owned())
            .spawn(move || run_usm_decoder(&path_owned, fps, &stop_background, &paused_background, &shared_background))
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
            if front.time_seconds <= song_time {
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
            .map(|f| f.texture.clone())
    }
}

impl Drop for BgaMoviePlayer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Lowers the calling Linux thread's scheduling priority so BGA demuxing and child `ffmpeg`
/// processes never inherit elevated UI-thread priority or starve 120 FPS rendering.
#[cfg(target_os = "linux")]
fn lower_decoder_priority() {
    const PRIO_PROCESS: std::ffi::c_int = 0;
    const BACKGROUND_DECODER_NICE: std::ffi::c_int = 10;
    unsafe extern "C" {
        fn setpriority(which: std::ffi::c_int, who: u32, prio: std::ffi::c_int) -> std::ffi::c_int;
    }
    // SAFETY: POSIX `setpriority(PRIO_PROCESS, 0, 10)` adjusts only the calling thread on Linux
    // and any child threads/processes it subsequently spawns; errors are safely ignored.
    unsafe {
        let _ = setpriority(PRIO_PROCESS, 0, BACKGROUND_DECODER_NICE);
    }
}

fn run_usm_decoder(
    path: &Path,
    fps: f64,
    stop: &AtomicBool,
    paused: &AtomicBool,
    shared: &Mutex<BgaSharedState>,
) {
    #[cfg(target_os = "linux")]
    lower_decoder_priority();
    let scale_argument = format!("scale={BGA_WIDTH}:{BGA_HEIGHT}");
    let fps_argument = format!("{fps:.3}");
    let Ok(mut child) = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-f",
            "mpegvideo",
            "-i",
            "pipe:0",
            "-vf",
            &format!("{scale_argument},fps={fps_argument}"),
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
    let feed_stop_reference = Arc::clone(&feed_stop);
    let feeder = thread::Builder::new()
        .name("lumina-bga-demux".to_owned())
        .spawn(move || {
            let Ok(file) = File::open(&feed_path) else { return };
            let mut reader = BufReader::with_capacity(DEMUX_READ_BUFFER_BYTES, file);
            let mut header = [0u8; usm_chunk::HEADER_LENGTH];
            let mut payload = Vec::with_capacity(DEMUX_INITIAL_PAYLOAD_BYTES);
            while !feed_stop_reference.load(Ordering::Relaxed) {
                if reader.read_exact(&mut header).is_err() {
                    break;
                }
                let magic = &header[usm_chunk::MAGIC];
                let size = u32::from_be_bytes([header[usm_chunk::SIZE], header[usm_chunk::SIZE + 1], header[usm_chunk::SIZE + 2], header[usm_chunk::SIZE + 3]]) as usize;
                let data_offset = usize::from(u16::from_be_bytes([header[usm_chunk::PAYLOAD_OFFSET], header[usm_chunk::PAYLOAD_OFFSET + 1]]));
                let pad_size = usize::from(u16::from_be_bytes([header[usm_chunk::PADDING_SIZE], header[usm_chunk::PADDING_SIZE + 1]]));
                let dtype = header[usm_chunk::PAYLOAD_TYPE];
                if size < usm_chunk::HEADER_LENGTH_AFTER_SIZE {
                    break;
                }
                let remainder = size - usm_chunk::HEADER_LENGTH_AFTER_SIZE;
                if magic == b"@SFV" && dtype == usm_chunk::PAYLOAD_TYPE_STREAM && data_offset >= usm_chunk::HEADER_LENGTH_AFTER_SIZE {
                    let skip_head = data_offset - usm_chunk::HEADER_LENGTH_AFTER_SIZE;
                    let body_length = remainder.saturating_sub(skip_head).saturating_sub(pad_size);
                    if skip_head > 0 && reader.seek(SeekFrom::Current(skip_head as i64)).is_err() {
                        break;
                    }
                    payload.resize(body_length, 0);
                    if reader.read_exact(&mut payload).is_err() {
                        break;
                    }
                    if pad_size > 0 && reader.seek(SeekFrom::Current(pad_size as i64)).is_err() {
                        break;
                    }
                    if is_encrypted {
                        decrypt_usm_video_packet(&mut payload, &mask1, &mask2);
                    }
                    if stdin.write_all(&payload).is_err() {
                        break;
                    }
                } else if reader.seek(SeekFrom::Current(remainder as i64)).is_err() {
                    break;
                }
            }
            let _ = stdin.flush();
        })
        .ok();

    let frame_bytes = (BGA_WIDTH as usize) * (BGA_HEIGHT as usize) * RGBA_BYTES_PER_PIXEL;
    let mut frame_index = 0u64;
    while !stop.load(Ordering::Relaxed) {
        // Back-pressure + pause gate so we don't decode frames while paused or fill RAM.
        loop {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            if !paused.load(Ordering::Relaxed) {
                let length = shared.lock().map_or(0, |g| g.frames.len());
                if length < BGA_MAX_BUFFERED_FRAMES {
                    break;
                }
            }
            thread::sleep(std::time::Duration::from_millis(DECODER_IDLE_WAIT_MILLISECONDS));
        }
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let mut buffer = vec![0u8; frame_bytes];
        if stdout.read_exact(&mut buffer).is_err() {
            break;
        }
        let texture = GpuTexture::from_texture(Arc::new(Texture {
            width: BGA_WIDTH,
            height: BGA_HEIGHT,
            rgba: buffer,
            mips: Vec::new(),
        }));
        let time_seconds = frame_index as f64 / fps.max(MINIMUM_FRAMES_PER_SECOND);
        frame_index += 1;
        if let Ok(mut guard) = shared.lock() {
            guard.frames.push_back(DecodedFrame { time_seconds, texture });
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
        || (song_time + SEEK_BACK_TOLERANCE_SECONDS < slot.last_time);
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
        assert!(probe.video_packet_count >= 4);
        assert!((probe.fps - 24.0).abs() < 1.0, "expected ~24fps, got {}", probe.fps);
    }
}
