//! The sound device and the mixer every engine plays through.
//!
//! The process opens the device once ([`Output::shared`]) and each engine takes its own
//! [`Track`]s of it, so no engine can replace or change what another plays. The mixer runs on the
//! device's render thread, reads complete stereo frames at [`OUTPUT_RATE`] from every track and
//! adds them up without a limiter. The control thread owns allocation and reclamation.

// Rust guideline compliant 2026-12-24

use crate::ring::{Latest, Ring};
use crate::sample::{SoundSample, stereo_frames};
use std::sync::{
    Arc, Mutex, OnceLock, PoisonError, Weak,
    atomic::{AtomicI64, AtomicU32, AtomicU64, Ordering, fence},
};
use std::time::Instant;

#[cfg(target_os = "linux")]
#[path = "output/linux.rs"]
mod platform;
#[cfg(windows)]
#[path = "output/windows.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "output/macos.rs"]
mod platform;
#[cfg(not(any(target_os = "linux", windows, target_os = "macos")))]
#[path = "output/none.rs"]
mod platform;

/// Sample rate of the mixer and of everything installed in it, in Hz.
pub const OUTPUT_RATE: u32 = 48_000;

/// Floats from the start up to but excluding the end convert to an `i32`.
const I32_RANGE_START: f32 = -2_147_483_648.0;
const I32_RANGE_END: f32 = 2_147_483_648.0;
/// Full scale and limits of signed 16-bit samples (`0x13bc6d3`).
const FULL_SCALE_16_BIT: f32 = 32_768.;
const MINIMUM_16_BIT: i32 = -32_768;
const MAXIMUM_16_BIT: i32 = 32_767;
/// Full scale and limits of signed 24-bit samples (`0x13bc7c0`).
const FULL_SCALE_24_BIT: f32 = 8_388_608.;
const MINIMUM_24_BIT: i32 = -0x80_0000;
const MAXIMUM_24_BIT: i32 = 0x7f_ffff;

/// `cvttss2si`: truncates toward zero; NaN and out-of-range values give the
/// "integer indefinite" `i32::MIN`, as on x86.
#[inline]
fn cvttss2si(v: f32) -> i32 {
    #[expect(clippy::cast_possible_truncation, reason = "range checked above")]
    if v.is_nan() || !(I32_RANGE_START..I32_RANGE_END).contains(&v) {
        i32::MIN
    } else {
        v as i32
    }
}

/// CRI NcVoice's float to signed 16-bit output conversion (`0x13bc6d3`): scale
/// by 32768.0, truncate, then clamp the integer to [-32768, 32767]. CRI has no
/// limiter; this clamp is its only overload handling.
#[inline]
#[must_use]
pub fn sample_to_i16(x: f32) -> i16 {
    #[expect(clippy::cast_possible_truncation, reason = "clamped to the i16 range")]
    let s = cvttss2si(x * FULL_SCALE_16_BIT).clamp(MINIMUM_16_BIT, MAXIMUM_16_BIT) as i16;
    s
}

/// CRI NcVoice's float to 24-bit output conversion (`0x13bc7c0`): scale by
/// 8388608.0, truncate, clamp to [-0x800000, 0x7fffff]. The game then shifts
/// left by 8 into a 32-bit container.
#[inline]
#[must_use]
pub fn sample_to_i24(x: f32) -> i32 {
    cvttss2si(x * FULL_SCALE_24_BIT).clamp(MINIMUM_24_BIT, MAXIMUM_24_BIT)
}

/// Tracks the mixer has. The set of tracks in use is one 64-bit word.
const TRACK_COUNT: usize = u64::BITS as usize;

type Source = Box<dyn Iterator<Item = [f32; 2]> + Send>;

/// Frames added to a scheduled start beyond one render quantum, covering callback wake-up jitter.
const SCHEDULE_MARGIN_FRAMES: u64 = 48;
/// A callback this far off the predicted time restarts the clock estimate (an xrun or a pause).
const CLOCK_RESET_NS: u64 = 20_000_000;
/// The clock estimate moves this fraction of the way to each measured callback time.
const CLOCK_SMOOTHING_DIVISOR: i64 = 16;

/// The monotonic origin of [`Clock`] timestamps.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(Instant::now)
}

/// Nanoseconds from [`epoch`] to `at`, negative before it.
fn nanos_since_epoch(at: Instant) -> i64 {
    let origin = epoch();
    let nanos = |d: std::time::Duration| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX);
    at.checked_duration_since(origin)
        .map_or_else(|| -nanos(origin.duration_since(at)), nanos)
}

/// The mixer's frame clock, published by the render thread.
///
/// `frame`, `nanos` and `quantum` describe the latest callback: the index of its first mixer
/// frame, its start time smoothed by a first-order delay-locked loop, and its length. They are
/// written under the `sequence` lock. `now` is the frame being mixed, for sources on the
/// render thread itself.
#[derive(Default)]
#[derive(Debug)]
pub struct Clock {
    sequence: AtomicU32,
    frame: AtomicU64,
    nanos: AtomicI64,
    quantum: AtomicU64,
    now: AtomicU64,
}

impl Clock {
    /// The mixer frame now being mixed, read from the render thread.
    #[must_use]
    pub fn now(&self) -> u64 {
        self.now.load(Ordering::Relaxed)
    }

    fn publish(&self, frame: u64, nanos: i64, quantum: u64) {
        self.sequence.fetch_add(1, Ordering::Relaxed);
        fence(Ordering::Release);
        self.frame.store(frame, Ordering::Relaxed);
        self.nanos.store(nanos, Ordering::Relaxed);
        self.quantum.store(quantum, Ordering::Relaxed);
        self.sequence.fetch_add(1, Ordering::Release);
    }

    fn read(&self) -> Option<(u64, i64, u64)> {
        loop {
            let before = self.sequence.load(Ordering::Acquire);
            if before == 0 {
                return None;
            }
            if before % 2 == 1 {
                std::hint::spin_loop();
                continue;
            }
            let snapshot = (
                self.frame.load(Ordering::Relaxed),
                self.nanos.load(Ordering::Relaxed),
                self.quantum.load(Ordering::Relaxed),
            );
            fence(Ordering::Acquire);
            if self.sequence.load(Ordering::Relaxed) == before {
                return Some(snapshot);
            }
        }
    }

    /// The mixer frame on which a sound due at `when` starts, or 0 (now) before the first callback.
    ///
    /// The start lies one render quantum (plus [`SCHEDULE_MARGIN_FRAMES`]) after the frame that was
    /// rendering at `when`. A request made at `when` therefore always reaches the render thread
    /// before its frame, and every start lands a constant latency after its time instead of
    /// wherever the next callback happens to begin.
    #[must_use]
    pub fn due(&self, when: Instant) -> u64 {
        const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;
        let Some((frame, nanos, quantum)) = self.read() else {
            return 0;
        };
        let offset = i128::from(nanos_since_epoch(when) - nanos) * i128::from(OUTPUT_RATE) / NANOSECONDS_PER_SECOND;
        let at =
            i128::from(frame) + offset + i128::from(quantum) + i128::from(SCHEDULE_MARGIN_FRAMES);
        u64::try_from(at.max(1)).unwrap_or(u64::MAX)
    }
}

/// Snapshot of real callback activity. The quantum is not total output latency.
#[derive(Clone, Copy, Debug)]
pub struct OutputStatistics {
    pub backend: &'static str,
    pub sample_rate: u32,
    pub callback_frames: u64,
    pub callbacks: u64,
    pub rendered_frames: u64,
    pub starved_music_frames: u64,
    pub stream_errors: u64,
    /// PipeWire graph delay or the longest reported JACK playback path.
    pub graph_delay_ms: Option<f64>,
    /// Queued and resampler frames in the PipeWire stream at query time.
    pub stream_queue_ms: Option<f64>,
}

#[derive(Default)]
struct Counters {
    rate: AtomicU32,
    frames: AtomicU64,
    callbacks: AtomicU64,
    rendered: AtomicU64,
    starvation: Arc<AtomicU64>,
    errors: AtomicU64,
}

/// The open sound device.
pub struct Output {
    stream: Mutex<platform::Stream>,
    backend: &'static str,
    mailbox: Arc<Mailbox>,
}

impl std::fmt::Debug for Output {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Output")
            .field("backend", &self.backend)
            .finish_non_exhaustive()
    }
}

impl Output {
    /// The device all engines of this process share, opened by the first and closed with the last.
    ///
    /// `None` when no device can be opened; the next call tries again.
    #[must_use]
    pub fn shared() -> Option<Arc<Self>> {
        static DEVICE: Mutex<Weak<Output>> = Mutex::new(Weak::new());
        let mut device = DEVICE.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(open) = device.upgrade() {
            return Some(open);
        }
        let opened = Arc::new(Self::open()?);
        *device = Arc::downgrade(&opened);
        Some(opened)
    }

    fn open() -> Option<Self> {
        let (mailbox, mixer) = Mixer::new();
        let (stream, backend) = platform::open(mixer)?;
        Some(Self {
            stream: Mutex::new(stream),
            backend,
            mailbox,
        })
    }

    /// A free track of the mixer, or `None` when every track is taken.
    #[must_use]
    pub fn track(&self) -> Option<Track> {
        Mailbox::track(&self.mailbox)
    }

    /// The frame clock scheduled sounds are placed by.
    #[must_use]
    pub fn clock(&self) -> Arc<Clock> {
        self.mailbox.clock()
    }

    /// Counts the frames the music fell behind by.
    #[must_use]
    pub fn starvation(&self) -> Arc<AtomicU64> {
        Arc::clone(&self.mailbox.statistics.starvation)
    }

    /// The backend, its callback size and what it has done so far.
    #[must_use]
    pub fn statistics(&self) -> OutputStatistics {
        let statistics = &self.mailbox.statistics;
        let (graph_delay_ms, stream_queue_ms) = platform::delay(&self.stream.lock().unwrap_or_else(PoisonError::into_inner));
        OutputStatistics {
            graph_delay_ms,
            stream_queue_ms,
            backend: self.backend,
            sample_rate: statistics.rate.load(Ordering::Relaxed),
            callback_frames: statistics.frames.load(Ordering::Relaxed),
            callbacks: statistics.callbacks.load(Ordering::Relaxed),
            rendered_frames: statistics.rendered.load(Ordering::Relaxed),
            starved_music_frames: statistics.starvation.load(Ordering::Relaxed),
            stream_errors: statistics.errors.load(Ordering::Relaxed),
        }
    }
}

/// What the control side and the [`Mixer`] share: sources on their way in and out, and the clock.
pub struct Mailbox {
    pending: [Latest<Source>; TRACK_COUNT],
    retired: Ring<Box<Source>>,
    /// Bit `n` is set while a [`Track`] owns track `n`.
    taken: AtomicU64,
    statistics: Counters,
    clock: Arc<Clock>,
}

impl std::fmt::Debug for Mailbox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Mailbox")
            .field("taken", &self.taken)
            .finish_non_exhaustive()
    }
}

impl Mailbox {
    /// The mixer's frame clock.
    #[must_use]
    pub fn clock(&self) -> Arc<Clock> {
        Arc::clone(&self.clock)
    }

    /// Takes the first free track, or `None` when every track is taken.
    #[must_use]
    pub fn track(mailbox: &Arc<Self>) -> Option<Track> {
        let before = mailbox
            .taken
            .try_update(Ordering::AcqRel, Ordering::Acquire, |taken| {
                let free = !taken & taken.wrapping_add(1);
                (free != 0).then_some(taken | free)
            })
            .ok()?;
        Some(Track {
            mailbox: Arc::clone(mailbox),
            index: before.trailing_ones() as usize,
        })
    }

    fn install(&self, index: usize, source: Source) {
        while self.retired.pop().is_some() {}
        // A seek or bank change can supersede another before the next callback.
        drop(self.pending[index].put(Box::new(source)));
    }
}

/// One engine's place in the mixer. It holds one source, and goes silent when dropped.
#[derive(Debug)]
pub struct Track {
    mailbox: Arc<Mailbox>,
    index: usize,
}

impl Track {
    /// Plays the stereo frames of `source` from the next callback on, in place of what played here.
    pub fn install(&self, source: impl Iterator<Item = [f32; 2]> + Send + 'static) {
        self.mailbox.install(self.index, Box::new(source));
    }

    /// Plays `sample` once at `gain` from the next callback on, in place of what played here.
    pub fn play_sample(&self, sample: &SoundSample, gain: f32) {
        let samples = sample.stereo_at(OUTPUT_RATE).into_iter();
        self.install(stereo_frames(samples, 2).map(move |frame| frame.map(|s| s * gain)));
    }
}

impl Drop for Track {
    fn drop(&mut self) {
        self.install(std::iter::empty());
        self.mailbox
            .taken
            .fetch_and(!(1 << self.index), Ordering::AcqRel);
    }
}

/// Adds up the tracks. The device's render thread owns it.
pub struct Mixer {
    mailbox: Arc<Mailbox>,
    sources: [Option<Box<Source>>; TRACK_COUNT],
    /// Bit `n` is set while `sources[n]` holds a source.
    playing: u64,
    #[cfg_attr(
        target_os = "macos",
        expect(dead_code, reason = "Core Audio converts the rate itself")
    )]
    phase: u64,
    /// Mixer frames mixed so far.
    mixed: u64,
    /// The smoothed start of the previous callback and the mixed count at that time.
    estimate: Option<(i64, u64)>,
    #[cfg_attr(
        target_os = "macos",
        expect(dead_code, reason = "Core Audio converts the rate itself")
    )]
    pair: Option<[[f32; 2]; 2]>,
}

impl std::fmt::Debug for Mixer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Mixer")
            .field("playing", &self.playing)
            .field("mixed", &self.mixed)
            .finish_non_exhaustive()
    }
}

impl Mixer {
    /// A silent mixer and the mailbox that feeds it.
    #[must_use]
    pub fn new() -> (Arc<Mailbox>, Self) {
        let mailbox = Arc::new(Mailbox {
            pending: std::array::from_fn(|_| Latest::new()),
            retired: Ring::new(TRACK_COUNT * 2),
            taken: AtomicU64::new(0),
            statistics: Counters::default(),
            clock: Arc::default(),
        });
        (
            Arc::clone(&mailbox),
            Self {
                mailbox,
                sources: std::array::from_fn(|_| None),
                playing: 0,
                phase: 0,
                mixed: 0,
                estimate: None,
                pair: None,
            },
        )
    }

    fn begin(&mut self, frames: usize, rate: u32) {
        self.begin_at(frames, rate, Instant::now());
    }

    fn begin_at(&mut self, frames: usize, rate: u32, at: Instant) {
        const NANOSECONDS_PER_SECOND: u64 = 1_000_000_000;
        let statistics = &self.mailbox.statistics;
        statistics.rate.store(rate, Ordering::Relaxed);
        statistics.frames.store(frames as u64, Ordering::Relaxed);
        statistics.callbacks.fetch_add(1, Ordering::Relaxed);
        statistics.rendered.fetch_add(frames as u64, Ordering::Relaxed);
        // `Instant::now` reads the vDSO clock: no system call, lock or allocation.
        let now = nanos_since_epoch(at);
        let start = match self.estimate {
            Some((nanos, at)) => {
                let elapsed = (self.mixed - at) * NANOSECONDS_PER_SECOND / u64::from(OUTPUT_RATE);
                let predicted = nanos.saturating_add(i64::try_from(elapsed).unwrap_or(i64::MAX));
                if now.abs_diff(predicted) > CLOCK_RESET_NS {
                    now
                } else {
                    predicted + (now - predicted) / CLOCK_SMOOTHING_DIVISOR
                }
            }
            None => now,
        };
        self.estimate = Some((start, self.mixed));
        let quantum = frames as u64 * u64::from(OUTPUT_RATE) / u64::from(rate.max(1));
        self.mailbox.clock.publish(self.mixed, start, quantum);
        for (index, (slot, pending)) in self
            .sources
            .iter_mut()
            .zip(&self.mailbox.pending)
            .enumerate()
        {
            if !self.mailbox.retired.is_full()
                && let Some(new) = pending.take()
            {
                self.playing |= 1 << index;
                if let Some(old) = slot.replace(new) {
                    // Only the render thread pushes here. Capacity was checked above.
                    let _ = self.mailbox.retired.push(old);
                }
            }
        }
    }

    fn mix(&mut self) -> [f32; 2] {
        self.mailbox.clock.now.store(self.mixed, Ordering::Relaxed);
        self.mixed += 1;
        let mut frame = [0.; 2];
        let mut playing = self.playing;
        while playing != 0 {
            let index = playing.trailing_zeros() as usize;
            playing &= playing - 1;
            let slot = &mut self.sources[index];
            let Some(source) = slot else { continue };
            if let Some([l, r]) = source.next() {
                frame[0] += l;
                frame[1] += r;
            } else if !self.mailbox.retired.is_full()
                && let Some(old) = slot.take()
            {
                self.playing &= !(1 << index);
                let _ = self.mailbox.retired.push(old);
            }
        }
        // CRI's float output path (`0x13bc3e2`) copies samples as they are: no
        // clamp, no limiter. Integer devices clamp in `sample_to_i16` / `sample_to_i24`.
        // Non-finite samples cannot come from the mix; zeroing them only guards
        // the device.
        frame.map(|s| if s.is_finite() { s } else { 0. })
    }

    // JACK owns its graph rate. Never change the user's server settings.
    #[cfg_attr(
        target_os = "macos",
        expect(dead_code, reason = "Core Audio converts the rate itself")
    )]
    fn at_rate(&mut self, rate: u32) -> [f32; 2] {
        if rate == OUTPUT_RATE {
            return self.mix();
        }
        let [a, b] = self.pair.unwrap_or_else(|| [self.mix(), self.mix()]);
        #[expect(clippy::cast_precision_loss, reason = "ratio of audio rates")]
        let t = self.phase as f32 / rate as f32;
        let frame = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
        let mut pair = [a, b];
        self.phase += u64::from(OUTPUT_RATE);
        while self.phase >= u64::from(rate) {
            self.phase -= u64::from(rate);
            pair = [pair[1], self.mix()];
        }
        self.pair = Some(pair);
        frame
    }

    /// Mixes the next frames into `data`.
    pub fn render(&mut self, data: &mut [[f32; 2]]) {
        self.begin(data.len(), OUTPUT_RATE);
        for frame in data {
            *frame = self.mix();
        }
    }

    /// [`Mixer::render`] for a callback that started at `at`.
    #[cfg(test)]
    fn render_at(&mut self, data: &mut [[f32; 2]], at: Instant) {
        self.begin_at(data.len(), OUTPUT_RATE, at);
        for frame in data {
            *frame = self.mix();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_without_clipping_and_replaces_only_the_selected_track() {
        let (mailbox, mut mixer) = Mixer::new();
        let effects = Mailbox::track(&mailbox).unwrap();
        let music = Mailbox::track(&mailbox).unwrap();
        effects.install([[0.25, -0.25], [0.75, -0.75]].into_iter());
        music.install([[0.5, -0.5]; 4].into_iter());
        let mut data = [[9.; 2]; 4];
        mixer.render(&mut data[..2]);
        music.install([[0.5; 2]].into_iter());
        music.install([[0.125, 0.25]].into_iter());
        mixer.render(&mut data[2..]);
        assert_eq!(data, [[0.75, -0.75], [1.25, -1.25], [0.125, 0.25], [0.; 2]]);
    }

    #[test]
    fn a_dropped_track_goes_silent_and_is_handed_out_again() {
        let (mailbox, mut mixer) = Mixer::new();
        let tracks: Vec<_> = std::iter::from_fn(|| Mailbox::track(&mailbox)).collect();
        assert_eq!(tracks.len(), TRACK_COUNT);
        for track in &tracks {
            track.install(std::iter::repeat([1., 0.]));
        }
        let mut data = [[0.; 2]];
        mixer.render(&mut data);
        assert_eq!(data, [[64., 0.]]);
        let mut tracks = tracks;
        drop(tracks.remove(3));
        mixer.render(&mut data);
        assert_eq!(data, [[63., 0.]]);
        assert_eq!(Mailbox::track(&mailbox).unwrap().index, 3);
    }

    #[test]
    fn integer_output_matches_cri_ncvoice() {
        // 0x13bc6d3: x * 32768.0, cvttss2si, clamp.
        assert_eq!(sample_to_i16(0.), 0);
        assert_eq!(sample_to_i16(1.), 32_767);
        assert_eq!(sample_to_i16(-1.), -32_768);
        assert_eq!(sample_to_i16(1.5 / 32_768.), 1);
        assert_eq!(sample_to_i16(-1.5 / 32_768.), -1);
        assert_eq!(sample_to_i16(-2.), -32_768);
        // Past i32 range cvttss2si yields 0x80000000, which clamps low.
        assert_eq!(sample_to_i16(1.0e6), -32_768);
        assert_eq!(sample_to_i16(f32::NAN), -32_768);
        // 0x13bc7c0: x * 8388608.0, cvttss2si, clamp to 24 bits.
        assert_eq!(sample_to_i24(1.), 0x7f_ffff);
        assert_eq!(sample_to_i24(-1.), -0x80_0000);
        assert_eq!(sample_to_i24(0.5), 0x40_0000);
        assert_eq!(sample_to_i24(-1.5 / 8_388_608.), -1);
    }

    #[test]
    fn the_clock_schedules_one_quantum_after_the_request() {
        use std::time::Duration;
        let (mailbox, mut mixer) = Mixer::new();
        assert_eq!(
            mailbox.clock.due(Instant::now()),
            0,
            "no callback yet: start at once"
        );
        let mut out = [[0.; 2]; 512];
        let period = Duration::from_nanos(512 * 1_000_000_000 / 48_000);
        let t0 = Instant::now();
        mixer.render_at(&mut out, t0);
        // A wake-up 2 ms late moves the smoothed callback time by 1/16 of that.
        mixer.render_at(&mut out, t0 + period + Duration::from_millis(2));
        let anchor = t0 + period + Duration::from_micros(125);
        // The second callback starts at frame 512 and lasts 512 frames; 48 frames of margin.
        assert_eq!(mailbox.clock.due(anchor), 512 + 512 + 48);
        assert_eq!(
            mailbox.clock.due(anchor + Duration::from_millis(10)),
            512 + 512 + 48 + 480
        );
        // An xrun-sized jump resets the estimate to the measured time.
        let t2 = t0 + Duration::from_secs(1);
        mixer.render_at(&mut out, t2);
        assert_eq!(mailbox.clock.due(t2), 1024 + 512 + 48);
    }
}
