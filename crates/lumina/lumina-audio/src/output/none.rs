//! Platforms without a native output backend play nothing: [`open`] finds no device.
use super::Mixer;

pub(super) struct Stream;

pub(super) fn delay(_: &Stream) -> (Option<f64>, Option<f64>) {
    (None, None)
}

pub(super) fn open(_: Mixer) -> Option<(Stream, &'static str)> {
    None
}
