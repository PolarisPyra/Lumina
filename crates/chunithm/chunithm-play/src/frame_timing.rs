//! How early each part of a note is judged and heard, in the game's 60 fps frames.

/// The rate the game counts chart time at.
pub(crate) const FRAMES_PER_SECOND: f64 = 60.0;
/// One gameplay frame. `chusanApp.exe` counts chart time in 60 fps frames (`ms * 0.06`).
pub(crate) const FRAME: f64 = 1.0 / FRAMES_PER_SECOND;
/// `KEEP.AIRHOLD.OFFSET` / `AUTOPLAY.OFFSET` (`-0.5` frame): autoplay judges heads, AIR, AIR-ACTION,
/// AIR-CRUSH and air long ticks this early. Ground long ticks are judged at their exact time.
pub(crate) const AUTOPLAY_LEAD: f64 = 0.5 * FRAME;
/// `KEEP.SEOFFSET` (`-2` frames): how early a HOLD / SLIDE relay or tail plays its SE (`0xc66904`).
pub(crate) const STEP_SOUND_EFFECT_LEAD: f64 = 2.0 * FRAME;
/// `ANSWER` (`-1` frame): how early the answer click (Guide SE) plays (`0xc4d552`, `0xc67b97`).
pub(crate) const ANSWER_LEAD: f64 = FRAME;
/// The track-start metronome is queued one frame early (`0xb525b0`).
pub(crate) const METRONOME_LEAD: f64 = FRAME;
