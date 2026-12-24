//! Playback controls and bounded read-ahead. Only the producer touches files,
//! codecs and the sinc filter. Queue depth never advances the playback clock.
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use crate::decoder::Decoder;
use crate::output::OUTPUT_RATE;
use crate::resample::SincKernel;
use crate::ring::Ring;
use crate::sample::stereo_frames;

/// Frames decoded ahead of the mixer.
const READ_AHEAD_FRAMES: usize = 16_384;
/// Frames decoded before a prepared player is handed out.
const PREPARED_FRAMES: usize = 2_048;
/// How long the decoder sleeps when the read-ahead is full.
const FULL_QUEUE_WAIT: Duration = Duration::from_millis(4);
const MILLISECONDS_PER_SECOND: u64 = 1000;

/// How much of a player's music the mixer has pulled, like the sample counter the game reads
/// from its audio renderer (`chusanApp.exe` `0x13c5597`).
#[derive(Debug, Default)]
pub struct MusicProgress {
    frames: AtomicU64,
    rate: AtomicU32,
    ended: AtomicBool,
}

impl MusicProgress {
    /// Whole milliseconds of the file pulled so far, or `None` once it has played to its end.
    #[must_use]
    pub fn position_ms(&self) -> Option<u64> {
        if self.ended.load(Ordering::Acquire) {
            return None;
        }
        let rate = u64::from(self.rate.load(Ordering::Acquire)).max(1);
        Some(self.frames.load(Ordering::Acquire) * MILLISECONDS_PER_SECOND / rate)
    }
}

/// Controls a stream on its way to the mixer. Dropping it ends the stream.
#[derive(Debug)]
pub struct Player(Arc<Controls>);

#[derive(Debug)]
struct Controls {
    stopped: AtomicBool,
    paused: AtomicBool,
    /// The volume, as the bits of an `f32`.
    volume: AtomicU32,
}

impl Player {
    /// Sets the volume, on top of the gain the player was made with.
    pub fn set_volume(&self, volume: f32) {
        self.0.volume.store(volume.to_bits(), Ordering::Relaxed);
    }

    /// Holds the stream where it is.
    pub fn pause(&self) {
        self.0.paused.store(true, Ordering::Release);
    }

    /// Runs the stream on.
    pub fn play(&self) {
        self.0.paused.store(false, Ordering::Release);
    }

    /// Ends the stream for good.
    pub fn stop(&self) {
        self.0.stopped.store(true, Ordering::Release);
    }

    /// A paused player of `source` and the frames to install on a track. `gain` is asked once per
    /// played frame, which lets an engine duck its music.
    pub fn new(
        mut source: impl Iterator<Item = [f32; 2]>,
        volume: f32,
        mut gain: impl FnMut() -> f32,
    ) -> (Self, impl Iterator<Item = [f32; 2]>) {
        let controls = Arc::new(Controls {
            stopped: AtomicBool::new(false),
            paused: AtomicBool::new(true),
            volume: AtomicU32::new(volume.to_bits()),
        });
        let player = Self(Arc::clone(&controls));
        let output = std::iter::from_fn(move || {
            if controls.stopped.load(Ordering::Acquire) {
                return None;
            }
            if controls.paused.load(Ordering::Acquire) {
                return Some([0.; 2]);
            }
            let frame = source.next()?;
            let gain =
                f32::from_bits(controls.volume.load(Ordering::Relaxed)) * gain();
            Some(frame.map(|sample| sample * gain))
        });
        (player, output)
    }

    /// [`Player::new`] over a file at `speed` times its rate, decoded ahead on a thread of its own.
    ///
    /// A speed that is not above 0 plays at the normal rate, as a BASS frequency of 0 does.
    /// `starvation` counts the frames the decoder came too late for. `None` when the thread cannot
    /// start.
    pub fn stream(
        decoder: Decoder,
        speed: f32,
        volume: f32,
        gain: impl FnMut() -> f32,
        progress: Arc<MusicProgress>,
        starvation: Arc<AtomicU64>,
    ) -> Option<(Self, impl Iterator<Item = [f32; 2]>)> {
        let rate = decoder.sample_rate().get();
        let channels = usize::from(decoder.channels().get());
        progress.rate.store(rate, Ordering::Release);
        let speed = if speed.is_finite() && speed > 0. {
            f64::from(speed)
        } else {
            1.
        };
        let step = speed * f64::from(rate) / f64::from(OUTPUT_RATE);
        let queue = Arc::new(ReadAhead {
            frames: Ring::new(READ_AHEAD_FRAMES),
            done: AtomicBool::new(false),
        });
        let reader = Reader {
            queue: Arc::clone(&queue),
            progress,
            starvation,
        };
        let (player, output) = Self::new(reader, volume, gain);
        let controls = Arc::clone(&player.0);
        let (ready, start) = std::sync::mpsc::sync_channel(1);
        thread::Builder::new()
            .name("audio-decode".into())
            .spawn(move || {
                let mut ready = Some(ready);
                let mut input = stereo_frames(decoder, channels);
                let mut converter =
                    (step.to_bits() != 1_f64.to_bits()).then(|| Converter::new(step));
                let mut count = 0;
                while !controls.stopped.load(Ordering::Acquire) {
                    if queue.frames.is_full() {
                        thread::sleep(FULL_QUEUE_WAIT);
                        continue;
                    }
                    let frame = if let Some(filter) = &mut converter {
                        filter.read(&mut input)
                    } else {
                        input.next().map(|pcm| (pcm, count + 1))
                    };
                    let Some(frame) = frame else { break };
                    // Only this producer adds frames, so there is still room.
                    let _ = queue.frames.push(frame);
                    count += 1;
                    if count == PREPARED_FRAMES as u64
                        && let Some(tx) = ready.take()
                    {
                        let _ = tx.send(());
                    }
                }
                queue.done.store(true, Ordering::Release);
                if let Some(tx) = ready {
                    let _ = tx.send(());
                }
            })
            .ok()?;
        // Preparation runs outside the render thread. Never wait during play.
        start.recv().ok()?;
        Some((player, output))
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.stop();
    }
}

struct ReadAhead {
    frames: Ring<([f32; 2], u64)>,
    done: AtomicBool,
}

struct Reader {
    queue: Arc<ReadAhead>,
    progress: Arc<MusicProgress>,
    starvation: Arc<AtomicU64>,
}

impl Iterator for Reader {
    type Item = [f32; 2];
    fn next(&mut self) -> Option<Self::Item> {
        let done = self.queue.done.load(Ordering::Acquire);
        if let Some((frame, position)) = self.queue.frames.pop() {
            self.progress.frames.store(position, Ordering::Release);
            Some(frame)
        } else if done {
            self.progress.ended.store(true, Ordering::Release);
            None
        } else {
            self.starvation.fetch_add(1, Ordering::Relaxed);
            Some([0.; 2])
        }
    }
}

/// Sliding source window for fractional speeds and non-48 kHz files.
/// Position is derived from the absolute output index to avoid accumulated drift.
struct Converter {
    kernel: SincKernel,
    step: f64,
    index: u64,
    first: u64,
    window: VecDeque<[f32; 2]>,
}

impl Converter {
    fn new(step: f64) -> Self {
        let kernel = SincKernel::new(step);
        Self {
            window: VecDeque::with_capacity(kernel.half * 2),
            kernel,
            step,
            index: 0,
            first: 0,
        }
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "source frame positions fit within 52 bits"
    )]
    fn read(&mut self, source: &mut impl Iterator<Item = [f32; 2]>) -> Option<([f32; 2], u64)> {
        let position = self.index as f64 * self.step;
        let center = position as u64;
        let half = self.kernel.half as u64;
        let start = center.saturating_sub(half - 1);
        while self.first < start {
            self.window.pop_front().or_else(|| source.next())?;
            self.first += 1;
        }
        while self.first + (self.window.len() as u64) <= center.saturating_add(half) {
            let Some(frame) = source.next() else { break };
            self.window.push_back(frame);
        }
        let end = self.first + self.window.len() as u64;
        if center >= end {
            return None;
        }
        let mut frame = [0.; 2];
        let skip = half - 1 - (center - self.first);
        for (v, w) in self
            .window
            .iter()
            .zip(self.kernel.weights(position).skip(skip as usize))
        {
            frame[0] += v[0] * w;
            frame[1] += v[1] * w;
        }
        self.index += 1;
        let consumed = (self.index as f64 * self.step) as u64;
        Some((frame, consumed.min(end)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streaming_and_offline_filters_agree_at_fractional_positions() {
        let samples = Decoder::from_bytes(
            std::fs::read(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../test-data/sine-1s.flac"),
            )
            .unwrap(),
        )
        .unwrap()
        .take(8192)
        .collect::<Vec<_>>();
        for step in [0.5, 44100. / 48000., 1.25, 2.0] {
            let mut converter = Converter::new(step);
            let mut source = stereo_frames(samples.iter().copied(), 2);
            let frames = std::iter::from_fn(|| converter.read(&mut source)).collect::<Vec<_>>();
            let reference = crate::resample::resample_interleaved(&samples, 2, step, frames.len());
            assert_eq!(frames.last().unwrap().1, (samples.len() / 2) as u64);
            let pcm: Vec<_> = frames.into_iter().flat_map(|(frame, _)| frame).collect();
            assert_eq!(pcm, reference);
        }
    }

    #[test]
    fn underrun_is_silence_and_eof_drains_every_queued_frame() {
        let mut reader = Reader {
            queue: Arc::new(ReadAhead {
                frames: Ring::new(2),
                done: AtomicBool::new(false),
            }),
            progress: Arc::default(),
            starvation: Arc::default(),
        };
        assert_eq!(reader.next(), Some([0.; 2]));
        assert_eq!(reader.starvation.load(Ordering::Relaxed), 1);
        assert_eq!(reader.progress.frames.load(Ordering::Relaxed), 0);
        reader.queue.frames.push(([0.25, 0.5], 1)).unwrap();
        reader.queue.done.store(true, Ordering::Release);
        assert_eq!(reader.next(), Some([0.25, 0.5]));
        assert!(!reader.progress.ended.load(Ordering::Acquire));
        assert_eq!(reader.next(), None);
        assert!(reader.progress.ended.load(Ordering::Acquire));
    }
}
