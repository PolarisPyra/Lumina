//! A plain player of short sounds: every start adds a play, and plays only end with their sound.
//!
//! It adds nothing to the sounds beyond the gain of the start. An engine whose game shapes, limits
//! or steals its voices has a source of its own instead.

// Rust guideline compliant 2026-12-24

use std::sync::Arc;

use crate::output::{OUTPUT_RATE, Output, Track};
use crate::sample::SoundSample;
use crate::start_queue::{StartQueue, StartReader};

/// Plays that can sound at once; past it the oldest makes room, so the mixer never allocates.
const PLAY_COUNT: usize = 256;

/// Starts the sounds of one track.
#[derive(Debug)]
pub struct SamplePlayer {
    queue: Arc<StartQueue>,
    _track: Track,
}

impl SamplePlayer {
    /// Puts `sounds` on a track of `output`, or `None` when every track is taken.
    #[must_use]
    pub fn install<'a>(
        output: &Output,
        sounds: impl IntoIterator<Item = &'a SoundSample>,
    ) -> Option<Self> {
        let track = output.track()?;
        let queue = Arc::new(StartQueue::default());
        track.install(SampleSource::new(
            sounds,
            StartReader::new(Arc::clone(&queue), Some(output.clock())),
        ));
        Some(Self {
            queue,
            _track: track,
        })
    }

    /// Plays the sound at `index` at `gain`, starting on mixer frame `due` (0: the next one).
    pub fn play(&self, index: usize, gain: f32, due: u64) {
        if gain > 0.0
            && let Ok(sound) = u32::try_from(index)
        {
            self.queue.start(sound, gain, due);
        }
    }

    /// Holds the sounds where they are, or runs them on.
    pub fn set_paused(&self, paused: bool) {
        self.queue.set_paused(paused);
    }

    /// Cuts off every sound and lifts a pause.
    pub fn stop_all(&self) {
        self.queue.stop_all();
    }
}

#[derive(Debug)]
struct Play {
    sound: usize,
    /// The next interleaved stereo sample.
    at: usize,
    gain: f32,
}

struct SampleSource {
    /// Interleaved stereo at [`OUTPUT_RATE`].
    sounds: Vec<Vec<f32>>,
    /// Oldest first.
    plays: Vec<Play>,
    starts: StartReader,
}

impl SampleSource {
    fn new<'a>(sounds: impl IntoIterator<Item = &'a SoundSample>, starts: StartReader) -> Self {
        Self {
            sounds: sounds
                .into_iter()
                .map(|sound| sound.stereo_at(OUTPUT_RATE))
                .collect(),
            plays: Vec::with_capacity(PLAY_COUNT),
            starts,
        }
    }
}

impl Iterator for SampleSource {
    type Item = [f32; 2];

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.starts.take_stop() {
            self.plays.clear();
        }
        if self.starts.is_paused() {
            return Some([0.; 2]);
        }
        while let Some(start) = self.starts.next_due() {
            if self.plays.len() == PLAY_COUNT {
                self.plays.remove(0);
            }
            self.plays.push(Play {
                sound: start.sound as usize,
                at: 0,
                gain: start.gain,
            });
        }
        let mut frame = [0.; 2];
        let sounds = &self.sounds;
        self.plays.retain_mut(|play| {
            let Some(&[left, right]) = sounds
                .get(play.sound)
                .and_then(|samples| samples.get(play.at..))
                .and_then(<[f32]>::first_chunk)
            else {
                return false;
            };
            frame[0] += left * play.gain;
            frame[1] += right * play.gain;
            play.at += 2;
            true
        });
        Some(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::{Mailbox, Mixer};
    use std::time::{Duration, Instant};

    fn source(samples: &[&[f32]]) -> (Arc<StartQueue>, SampleSource) {
        let sounds: Vec<_> = samples
            .iter()
            .map(|s| SoundSample::new(s.to_vec(), 1, OUTPUT_RATE))
            .collect();
        let queue = Arc::new(StartQueue::default());
        let reader = StartReader::new(Arc::clone(&queue), None);
        (queue, SampleSource::new(&sounds, reader))
    }

    #[test]
    fn plays_overlap_and_end_with_their_sound() {
        let (queue, mut source) = source(&[&[0.5, 0.25]]);
        assert_eq!(source.next(), Some([0.; 2]));
        queue.start(0, 1., 0);
        assert_eq!(source.next(), Some([0.5; 2]));
        queue.start(0, 0.5, 0);
        assert_eq!(source.next(), Some([0.5; 2]));
        assert_eq!(source.next(), Some([0.125; 2]));
        assert_eq!(source.next(), Some([0.; 2]));
        assert!(source.plays.is_empty());
    }

    #[test]
    fn a_pause_holds_the_sounds_and_a_stop_drops_them() {
        let (queue, mut source) = source(&[&[0.5, 0.25, 0.125]]);
        queue.start(0, 1., 0);
        assert_eq!(source.next(), Some([0.5; 2]));
        queue.set_paused(true);
        queue.start(0, 1., 0);
        assert_eq!(source.next(), Some([0.; 2]));
        queue.set_paused(false);
        assert_eq!(source.next(), Some([0.75; 2]));
        queue.stop_all();
        assert_eq!(source.next(), Some([0.; 2]));
        queue.start(0, 1., 0);
        assert_eq!(source.next(), Some([0.5; 2]), "a start after the stop plays");
    }

    #[test]
    fn a_full_player_drops_its_oldest_play() {
        let (queue, mut source) = source(&[&[1.; 8], &[0.; 1024]]);
        queue.start(0, 1., 0);
        for _ in 1..PLAY_COUNT {
            queue.start(1, 1., 0);
        }
        assert_eq!(source.next(), Some([1.; 2]));
        queue.start(1, 1., 0);
        assert_eq!(source.next(), Some([0.; 2]));
        assert_eq!(source.plays.len(), PLAY_COUNT);
    }

    #[test]
    fn a_timed_start_lands_on_its_exact_frame() {
        let (mailbox, mut mixer) = Mixer::new();
        let track = Mailbox::track(&mailbox).unwrap();
        let queue = Arc::new(StartQueue::default());
        let reader = StartReader::new(Arc::clone(&queue), Some(mailbox.clock()));
        let click = SoundSample::new(vec![1.], 1, OUTPUT_RATE);
        track.install(SampleSource::new([&click], reader));
        let mut data = vec![[0.; 2]; 480];
        mixer.render(&mut data);
        let now = Instant::now();
        let (first, second) = (
            mailbox.clock().due(now),
            mailbox.clock().due(now + Duration::from_millis(1)),
        );
        queue.start(0, 1., first);
        queue.start(0, 1., second);
        let mut later = vec![[0.; 2]; 4800];
        mixer.render(&mut later);
        let clicks: Vec<u64> = (480..)
            .zip(&later)
            .filter_map(|(frame, pcm)| (pcm[0] > 0.).then_some(frame))
            .collect();
        assert_eq!(clicks, [first, second]);
        assert_eq!(second - first, 48);
    }
}
