//! The looping music of the result screen (`CHU_BGM_RESULT` of `chu.acb`).

// Rust guideline compliant 2026-12-24

use std::sync::Arc;

use lumina_audio::OUTPUT_RATE;

use crate::sound_bank::DecodedMusic;

/// The result music as stereo frames at [`OUTPUT_RATE`] with its loop (the HCA `loop` chunk).
pub(crate) struct ResultMusic {
    frames: Arc<[[f32; 2]]>,
    loop_start: usize,
    /// The first frame past the loop; never 0 and never past the end.
    loop_end: usize,
}

impl ResultMusic {
    /// `None` when there is nothing to loop.
    pub(crate) fn new(music: &DecodedMusic) -> Option<Self> {
        let (samples, loop_start, loop_end) = music.stereo_loop_at(OUTPUT_RATE)?;
        (loop_end > 0).then(|| Self {
            frames: samples.as_chunks().0.into(),
            loop_start,
            loop_end,
        })
    }

    /// The frames from the start on, looping without end on the exact frame.
    pub(crate) fn frames(&self) -> impl Iterator<Item = [f32; 2]> + Send + use<> {
        let frames = Arc::clone(&self.frames);
        let (loop_start, loop_end) = (self.loop_start, self.loop_end);
        let mut at = 0;
        std::iter::from_fn(move || {
            if at >= loop_end {
                at = loop_start;
            }
            let frame = *frames.get(at)?;
            at += 1;
            Some(frame)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{DecodedMusic, OUTPUT_RATE, ResultMusic};

    #[test]
    fn the_loop_wraps_at_its_exclusive_end_without_replaying_the_intro() {
        let music = ResultMusic::new(&DecodedMusic {
            samples: vec![0.25, 0.5, 0.75, 1.],
            channels: 1,
            sample_rate: OUTPUT_RATE,
            loop_start_frame: 1,
            loop_end_frame: 3,
        })
        .expect("a loop");
        let played: Vec<_> = music.frames().take(5).collect();
        assert_eq!(
            played,
            [[0.25; 2], [0.5; 2], [0.75; 2], [0.5; 2], [0.75; 2]]
        );
    }
}
