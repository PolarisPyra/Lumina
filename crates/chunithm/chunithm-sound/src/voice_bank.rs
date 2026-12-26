//! CRI's voice pool: plays the cues of a sound bank under the voice limits of the game.

// Rust guideline compliant 2026-12-24

use std::sync::Arc;

use lumina_audio::{Clock, OUTPUT_RATE, Start, StartQueue, StartReader};

use crate::ducking::{DuckEnvelope, DuckSlot};
use crate::envelope::{MAX_SOUND_LAYERS, SoundLayer};
use crate::sound_bank::{VoiceLimit, VoiceLimitScope};

/// Voices in CRI's SE voice pool. `SoundManager::init` (`0xaaabf0`) makes six voice pools; SE
/// channels (type 0) play from pool 1, which has 153 voices. Every play holds a voice from its
/// start until its last sample or the end of its release, whatever its cue.
///
/// A fixed bound, so the mixer never allocates.
pub const VOICE_POOL_SIZE: usize = 153;

/// Plays one word of the bit set holds.
const PLAYS_PER_WORD: usize = u64::BITS as usize;

/// Words of the bit set of sounding [`VoiceBankSource::plays`].
const POOL_WORDS: usize = VOICE_POOL_SIZE.div_ceil(PLAYS_PER_WORD);
/// One play: a voice of the pool playing a bank voice.
#[derive(Clone, Copy, Default)]
struct Play {
    /// The bank voice played.
    voice: u16,
    /// The next interleaved stereo sample.
    at: usize,
    gain: f32,
    /// Frames since the play was stopped; `None` while it has not been.
    stopped: Option<u32>,
    /// The EG level of each layer when the play was stopped, which its release falls from.
    from: [f32; MAX_SOUND_LAYERS],
    /// When the play took its pool voice, in [`VoiceBankSource`] start order. CRI stamps each voice
    /// with a serial counter (`0x1d3b67c`) that counts voice requests.
    order: u64,
}
/// One sound of the bank as interleaved stereo at [`OUTPUT_RATE`].
pub(crate) struct BankVoice {
    /// The layers of the sound, each with its EG; at most [`MAX_SOUND_LAYERS`].
    layers: Box<[SoundLayer]>,
    /// The longest of the layers, in interleaved samples.
    len: usize,
    /// The longest release of the layers, in frames.
    release: u32,
    /// Whether the sound follows the ducking of the sound effects.
    ducked: bool,
    /// Indexes into [`VoiceBankSource::limits`] of the voice limits this voice plays under.
    limits: Box<[u16]>,
}

impl BankVoice {
    /// A voice playing `layers` (at [`OUTPUT_RATE`]) with no voice limits.
    pub(crate) fn new(mut layers: Vec<SoundLayer>, ducked: bool) -> Self {
        layers.truncate(MAX_SOUND_LAYERS);
        let length = layers.iter().map(|l| l.stereo.len()).max().unwrap_or(0);
        let release = layers.iter().map(|l| l.envelope.release).max().unwrap_or(0);
        Self {
            layers: layers.into_boxed_slice(),
            len: length,
            release,
            ducked,
            limits: Box::default(),
        }
    }
}

/// A CRI AtomEx voice limit ([`VoiceLimit`]): how many unstopped plays the bank voices under
/// it may have between them.
pub(crate) struct VoiceLimitGroup {
    limit: usize,
}

impl VoiceLimitGroup {
    /// Groups the limits of each voice (`limits[i]` for `voices[i]`) by scope, and points every
    /// voice at the groups it plays under.
    pub(crate) fn group(voices: &mut [BankVoice], limits: &[Vec<VoiceLimit>]) -> Box<[Self]> {
        let mut scopes: Vec<(VoiceLimitScope, Self)> = Vec::new();
        for (voice, voice_limits) in voices.iter_mut().zip(limits) {
            let mut own = Vec::with_capacity(voice_limits.len());
            for limit in voice_limits {
                let at = scopes
                    .iter()
                    .position(|(scope, _)| *scope == limit.scope)
                    .unwrap_or_else(|| {
                        scopes.push((
                            limit.scope,
                            Self {
                                limit: usize::from(limit.limit.max(1)),
                            },
                        ));
                        scopes.len() - 1
                    });
                own.extend(u16::try_from(at));
            }
            voice.limits = own.into_boxed_slice();
        }
        scopes.into_iter().map(|(_, group)| group).collect()
    }
}
/// The bank as one source of the mixer. A start names a voice by its place in the bank.
pub(crate) struct VoiceBankSource {
    voices: Vec<BankVoice>,
    /// The voice limits the voices play under.
    limits: Box<[VoiceLimitGroup]>,
    /// The voice pool.
    plays: [Play; VOICE_POOL_SIZE],
    /// Bit `n` is set while `plays[n]` sounds.
    live: [u64; POOL_WORDS],
    /// Starts made so far, which orders the plays.
    order: u64,
    starts: StartReader,
    ducking: Option<DuckEnvelope>,
}

/// The indexes of the set bits of `live`, lowest first.
fn live_plays(live: [u64; POOL_WORDS]) -> impl Iterator<Item = usize> {
    live.into_iter().enumerate().flat_map(|(w, mut bits)| {
        std::iter::from_fn(move || {
            (bits != 0).then(|| {
                let n = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                w * PLAYS_PER_WORD + n
            })
        })
    })
}
impl VoiceBankSource {
    pub(crate) fn new(
        voices: Vec<BankVoice>,
        queue: Arc<StartQueue>,
        ducking: Option<Arc<DuckSlot>>,
        clock: Option<Arc<Clock>>,
    ) -> Self {
        Self {
            voices,
            limits: Box::default(),
            plays: [Play::default(); VOICE_POOL_SIZE],
            live: [0; POOL_WORDS],
            order: 0,
            starts: StartReader::new(queue, clock),
            ducking: ducking.map(DuckEnvelope::new),
        }
    }

    /// Applies the voice limits made by [`VoiceLimitGroup::group`] for these voices.
    pub(crate) fn with_limits(mut self, limits: Box<[VoiceLimitGroup]>) -> Self {
        self.limits = limits;
        self
    }

    /// Stops `plays[n]`: each layer releases from the level its EG is at (`0x13c5dbe` ->
    /// `0x13d5127`); a layer without an EG fades out over one ASR block.
    fn stop(&mut self, n: usize) {
        let play = &mut self.plays[n];
        if play.stopped.is_some() {
            return;
        }
        let frame = u32::try_from(play.at / 2).unwrap_or(u32::MAX);
        for (from, layer) in play
            .from
            .iter_mut()
            .zip(&self.voices[usize::from(play.voice)].layers)
        {
            *from = layer.envelope.level(frame);
        }
        play.stopped = Some(0);
    }

    /// Takes a pool voice for a new play: a free one, else the one that has held its voice longest.
    ///
    /// `0x13b442e` looks for a free voice; when there is none, `0x13b4645` picks the voice with the
    /// lowest priority and, among those, the greatest age (`now - [voice+0x1c]`). The game never sets
    /// a voice priority (the parameter setter `0x136e77a` has no callers, and `chu.acb` has no `Op 34`),
    /// so every voice ties and the oldest is taken. The control method is `PREFER_LAST` (the player
    /// default `2` at `0x136bc98` defers to the data byte `[sound+4]`, which the zeroed sound pool at
    /// `0x139876d` leaves `0`), so a tie is stolen rather than the new play refused. `0x13b422c` stops the
    /// victim's player outright and the same voice starts the new play.
    fn take_voice(&self) -> usize {
        for (w, &bits) in self.live.iter().enumerate() {
            let free = !bits;
            let n = w * PLAYS_PER_WORD + free.trailing_zeros() as usize;
            if free != 0 && n < VOICE_POOL_SIZE {
                return n;
            }
        }
        live_plays(self.live)
            .min_by_key(|&n| self.plays[n].order)
            .unwrap_or(0)
    }

    /// Starts voice `start.sound`. Under each of its voice limits that is full, the oldest play
    /// sharing that limit is stopped first, as `chusanApp.exe` does (`0x13b8b18` -> `0x13b89b8`).
    fn start(&mut self, start: Start) {
        let i = start.sound as usize;
        let Ok(voice) = u16::try_from(i) else { return };
        if i >= self.voices.len() || self.voices[i].len < 2 {
            return;
        }
        self.order += 1;
        for k in 0..self.voices[i].limits.len() {
            let at = self.voices[i].limits[k];
            let Some(limit) = self.limits.get(usize::from(at)).map(|group| group.limit) else {
                continue;
            };
            loop {
                let mut count = 0;
                let mut oldest: Option<(u64, usize)> = None;
                for n in live_plays(self.live) {
                    let play = &self.plays[n];
                    if play.stopped.is_none()
                        && self.voices[usize::from(play.voice)].limits.contains(&at)
                    {
                        count += 1;
                        if oldest.is_none_or(|(order, _)| play.order < order) {
                            oldest = Some((play.order, n));
                        }
                    }
                }
                match oldest {
                    Some((_, n)) if count >= limit => self.stop(n),
                    _ => break,
                }
            }
        }
        let n = self.take_voice();
        self.plays[n] = Play {
            voice,
            at: 0,
            gain: start.gain,
            stopped: None,
            from: [0.0; MAX_SOUND_LAYERS],
            order: self.order,
        };
        self.live[n / PLAYS_PER_WORD] |= 1 << (n % PLAYS_PER_WORD);
    }
}

impl Iterator for VoiceBankSource {
    type Item = [f32; 2];

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.starts.take_stop() {
            self.live = [0; POOL_WORDS];
        }
        if self.starts.is_paused() {
            return Some([0.; 2]);
        }
        while let Some(start) = self.starts.next_due() {
            self.start(start);
        }
        let duck_gain = self
            .ducking
            .as_mut()
            .map_or(1.0, |envelope| envelope.next_frame(OUTPUT_RATE));
        let mut l = 0.0_f32;
        let mut r = 0.0_f32;
        for n in live_plays(self.live) {
            let play = &mut self.plays[n];
            let voice = &self.voices[usize::from(play.voice)];
            if play.at + 1 < voice.len {
                let duck = if voice.ducked {
                    duck_gain
                } else {
                    1.0
                };
                let gain = play.gain * duck;
                let frame = u32::try_from(play.at / 2).unwrap_or(u32::MAX);
                for (layer, &from) in voice.layers.iter().zip(&play.from) {
                    let Some(pair) = layer.stereo.get(play.at..play.at + 2) else {
                        continue;
                    };
                    let level = match play.stopped {
                        None => layer.envelope.level(frame),
                        Some(k) => layer.envelope.released(from, k).unwrap_or(0.0),
                    };
                    l += pair[0] * gain * level;
                    r += pair[1] * gain * level;
                }
                play.at += 2;
                if let Some(k) = &mut play.stopped {
                    *k += 1;
                }
            }
            if play.at + 1 >= voice.len || play.stopped.is_some_and(|k| k >= voice.release) {
                self.live[n / PLAYS_PER_WORD] &= !(1 << (n % PLAYS_PER_WORD));
            }
        }
        // A plain sum, like CRI's mixer: overload is only clamped at integer output.
        Some([l, r])
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use lumina_audio::{Mixer, OUTPUT_RATE, StartQueue};

    use super::{BankVoice, VOICE_POOL_SIZE, VoiceBankSource, VoiceLimitGroup};
    use crate::SoundEffect;
    use crate::acf::CATEGORY_LIMIT_HOLDSLIDE_CRITICAL;
    use crate::ducking::DuckSlot;
    use crate::envelope::{Envelope, SoundLayer};
    use crate::sound_bank::{VoiceLimit, VoiceLimitScope};

    /// Frames of a test voice that outlasts its test.
    const LONG: usize = 4000;

    /// A bank and the queue that starts its voices.
    struct Bank {
        queue: Arc<StartQueue>,
        source: VoiceBankSource,
    }

    impl Bank {
        fn new(mut voices: Vec<BankVoice>, limits: &[Vec<VoiceLimit>]) -> Self {
            let queue = Arc::new(StartQueue::default());
            let groups = VoiceLimitGroup::group(&mut voices, limits);
            let source =
                VoiceBankSource::new(voices, Arc::clone(&queue), None, None).with_limits(groups);
            Self { queue, source }
        }

        fn start(&self, voice: u32) {
            self.queue.start(voice, 1.0, 0);
        }

        /// Left samples of the next `frames` frames.
        fn left(&mut self, frames: usize) -> Vec<f32> {
            self.source.by_ref().take(frames).map(|frame| frame[0]).collect()
        }

        /// The left sample `frames` frames on.
        fn level_after(&mut self, frames: usize) -> f32 {
            *self.left(frames).last().expect("at least one frame")
        }
    }

    /// A voice of one layer without an EG that plays `stereo`.
    fn voice(stereo: Vec<f32>) -> BankVoice {
        releasing(stereo, Envelope::without_envelope(OUTPUT_RATE).release)
    }

    /// [`voice`] with a release of `release` frames.
    fn releasing(stereo: Vec<f32>, release: u32) -> BankVoice {
        let mut envelope = Envelope::without_envelope(OUTPUT_RATE);
        envelope.release = release;
        BankVoice::new(vec![SoundLayer { stereo, envelope }], true)
    }

    /// A voice at `level` for `frames` frames.
    fn flat(level: f32, frames: usize) -> BankVoice {
        voice(vec![level; frames * 2])
    }

    fn one_play(scope: VoiceLimitScope) -> Vec<VoiceLimit> {
        vec![VoiceLimit { scope, limit: 1 }]
    }

    #[test]
    fn a_pause_holds_the_cursor_and_a_stop_silences() {
        let mut bank = Bank::new(vec![voice(vec![0.1, 0.2, 0.3, 0.4, 0.5, 0.6])], &[]);
        bank.start(0);
        assert_eq!(bank.source.next(), Some([0.1, 0.2]));

        bank.queue.set_paused(true);
        let held: Vec<_> = bank.source.by_ref().take(3).collect();
        assert_eq!(held, [[0.0; 2]; 3]);

        bank.queue.set_paused(false);
        assert_eq!(bank.source.next(), Some([0.3, 0.4]));

        bank.queue.stop_all();
        assert_eq!(bank.source.next(), Some([0.0; 2]));
    }

    #[test]
    fn stop_then_retrigger_between_callbacks_preserves_only_new_events() {
        let queue = Arc::new(StartQueue::default());
        let duck = Arc::new(DuckSlot::new());
        let mut bank = VoiceBankSource::new(
            vec![flat(0.25, 256), flat(0.5, 256)],
            Arc::clone(&queue),
            Some(Arc::clone(&duck)),
            None,
        );
        queue.start(0, 1.0, 0);
        assert_eq!(bank.next(), Some([0.25; 2]));
        queue.start(0, 1.0, 0);
        duck.trigger(0.25, 0, 10, 0);
        queue.stop_all();
        duck.clear();
        queue.start(1, 1.0, 0);
        duck.trigger(0.5, 0, 10, 0);
        assert_eq!(bank.next(), Some([0.25; 2]));
        queue.stop_all();
        assert_eq!(bank.next(), Some([0.; 2]));
    }

    #[test]
    fn a_bank_plays_through_the_mixer_after_silence() {
        let (mailbox, mut mixer) = Mixer::new();
        let bank = Bank::new(vec![flat(0.35, 512)], &[]);
        let track = lumina_audio::Mailbox::track(&mailbox).expect("a free track");
        track.install(bank.source);
        let mut data = [[0.; 2]; 2048];
        mixer.render(&mut data);
        assert!(data.iter().flatten().all(|s| s.to_bits() == 0));
        bank.queue.start(0, 1.0, 0);
        mixer.render(&mut data);
        assert_eq!(data[0], [0.35; 2]);
    }

    #[test]
    fn timed_starts_land_on_their_frame_across_callbacks() {
        let (mailbox, mut mixer) = Mixer::new();
        let queue = Arc::new(StartQueue::default());
        let track = lumina_audio::Mailbox::track(&mailbox).expect("a free track");
        track.install(VoiceBankSource::new(
            vec![flat(0.5, 64), flat(0.25, 64)],
            Arc::clone(&queue),
            None,
            Some(mailbox.clock()),
        ));
        // Starts due inside later callbacks of odd sizes, one already past, all queued up front.
        queue.start(0, 1.0, 700);
        queue.start(1, 1.0, 1601);
        queue.start(0, 1.0, 3);
        let mut out = vec![[0.; 2]; 2400];
        let mut at = 0;
        for size in [333, 512, 128, 941, 486] {
            mixer.render(&mut out[at..at + size]);
            at += size;
        }
        let onsets: Vec<_> = (0..out.len())
            .filter(|&i| out[i][0] > 0.0 && (i == 0 || out[i - 1][0] <= out[i][0] - 0.2))
            .collect();
        // Each start plays on its exact frame, whichever callback holds it.
        assert_eq!(onsets, [3, 700, 1601]);
        assert_eq!(out[700], [0.5; 2]);
        assert_eq!(out[1601], [0.25; 2]);
    }

    /// Checks that a play at `level` stolen by its successor fades out linearly over `release`.
    fn check_steal(mut bank: Bank, level: f32, release: u16) {
        bank.start(0);
        assert!(bank.left(20).iter().all(|l| (l - level).abs() < 1e-6));
        bank.start(0);
        // The new play and the stolen one: frame i of the fade gets 1 - i/release.
        for k in 0..release {
            let expected = level + level * (1.0 - f32::from(k) / f32::from(release));
            let left = bank.level_after(1);
            assert!((left - expected).abs() < 1e-4, "frame {k}: {left} vs {expected}");
        }
        assert!(bank.left(20).iter().all(|l| (l - level).abs() < 1e-6));
    }

    #[test]
    fn a_stolen_play_fades_out_linearly_over_its_release() {
        let voices = vec![releasing(vec![0.4; LONG * 2], 100)];
        let limits = [one_play(VoiceLimitScope::Cue(SoundEffect::Tap))];
        check_steal(Bank::new(voices, &limits), 0.4, 100);
    }

    #[test]
    fn a_play_without_envelope_fades_out_over_one_asr_block_when_stolen() {
        // The CRI mixer ramps a stopped voice's gain from 1 to 0 over one 256-frame block at 48 kHz
        // (`0x13bd16a`).
        let limits = [one_play(VoiceLimitScope::Cue(SoundEffect::Tap))];
        check_steal(Bank::new(vec![flat(0.5, LONG)], &limits), 0.5, 256);
    }

    #[test]
    fn voice_limits_stop_the_oldest_play_of_their_own_scope_only() {
        const AIR: u32 = 0;
        const AIR_HOLD: u32 = 1;
        const HOLD: u32 = 2;
        const SLIDE: u32 = 3;
        /// Past the 256-frame fade of a stopped play.
        const SETTLED: usize = 300;

        // Air and AirHold have their own cue limits; HoldStep and SlideStep share category 22.
        let voices = [0.1, 0.2, 0.04, 0.4].map(|level| flat(level, LONG)).into();
        let hold_slide = one_play(VoiceLimitScope::Category(CATEGORY_LIMIT_HOLDSLIDE_CRITICAL));
        let limits = [
            one_play(VoiceLimitScope::Cue(SoundEffect::Air)),
            one_play(VoiceLimitScope::Cue(SoundEffect::AirHold)),
            hold_slide.clone(),
            hold_slide,
        ];
        let mut bank = Bank::new(voices, &limits);
        for (start, expected, why) in [
            (AIR, 0.1, "air plays"),
            (AIR, 0.1, "air replaces its own play"),
            (AIR_HOLD, 0.3, "air hold is another cue"),
            (HOLD, 0.34, "hold is another category"),
            (SLIDE, 0.7, "slide step stops the hold step in their shared category"),
        ] {
            bank.start(start);
            let level = bank.level_after(SETTLED);
            assert!((level - expected).abs() < 1e-5, "{why}: {level}");
        }
    }

    #[test]
    fn a_full_voice_pool_cuts_off_its_oldest_play() {
        // Each play sounds at a level that names it, so the sum shows which plays sound.
        const REST: f32 = 1.0 / 1024.0;
        let voices = vec![releasing(vec![1.0; LONG * 2], 100), flat(REST, LONG)];
        let mut bank = Bank::new(voices, &[]);

        bank.start(0);
        bank.left(1);
        for _ in 1..VOICE_POOL_SIZE {
            bank.start(1);
            bank.left(1);
        }
        #[expect(clippy::cast_precision_loss, reason = "a pool of 153")]
        let rest_level = (VOICE_POOL_SIZE - 1) as f32 * REST;
        let full = bank.level_after(1);
        assert!((full - (1.0 + rest_level)).abs() < 1e-4, "{full}");
        // One more start takes the oldest play's voice at once, without its release.
        bank.start(1);
        let stolen = bank.level_after(1);
        assert!((stolen - (rest_level + REST)).abs() < 1e-4, "{stolen}");
    }

    #[test]
    fn plays_of_an_unlimited_cue_layer() {
        let mut bank = Bank::new(vec![flat(0.1, LONG)], &[]);
        for plays in 1..=3_u8 {
            bank.start(0);
            let level = bank.level_after(10);
            assert!((level - 0.1 * f32::from(plays)).abs() < 1e-5);
        }
    }
}
