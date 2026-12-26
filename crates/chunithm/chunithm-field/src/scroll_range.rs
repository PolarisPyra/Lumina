//! How far past the judgment line notes stay visible, in scroll progress.

use crate::field::CHUNITHM_FIELD_Z_SPAN;

/// Playfield Z of the deck's near edge.
const DECK_NEAR_EDGE_Z: f64 = 240.0;

/// Playfield Z where the air ribbons are clipped (`+115.0` cabinet units past the judgment line).
const AIR_NEAR_CLIP_Z: f64 = 1840.0;
/// CHUNITHM deck near edge (`FIELD_Z_NEAR = +240.0` in Lumina 16x playfield units, matching
/// `deck_z_clip = (-6961.0, 241.0)` in `chunithm-acroarts`). Clamping ground notes to `CHUNITHM_PROGRESS_MIN`
/// guarantees missed or negative-`SFL` ground notes never render past the bottom edge of the deck.
pub(crate) const CHUNITHM_PROGRESS_MIN: f64 = -DECK_NEAR_EDGE_Z / CHUNITHM_FIELD_Z_SPAN;

/// For 3D Air ribbons (`JointAirSlide` `0x00c4076e` & `AirLadder` `0x00c42da2`), `chusanApp.exe`
/// clips at `Z_cab = +50.0` (`+115.0` cab = `+1840.0` Lumina past `Z_judge = -65.0`), so elevated
/// AirHold/AirSlide ribbons continue seamlessly past the green Air Judgment Line down to the
/// ground judge line and camera near plane.
pub(crate) const CHUNITHM_PROGRESS_AIR_MIN: f64 = -AIR_NEAR_CLIP_Z / CHUNITHM_FIELD_Z_SPAN;
