//! Measure-relative grid positions and BPM references in native scores.

// Rust guideline compliant 2026-10-09

use std::collections::BTreeMap;

use super::{CELL_LENGTH, MEASURE_DIGITS, Score};
use crate::timing::Tempo;

/// A snapshot of the score's timing. Rebuild after editing BPM rows.
#[derive(Clone, Debug)]
pub struct Clock {
    starts: Vec<f64>,
    /// Beat and second mapping relative to beat zero.
    pub tempo: Tempo,
    /// Original WAVEOFFSET in seconds, when present.
    pub wave_offset: Option<f64>,
}

fn positive(text: &str) -> Result<f64, String> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|x| x.is_finite() && *x > 0.0)
        .ok_or_else(|| format!("Expected a positive timing value, got {text:?}"))
}

impl Clock {
    /// Resolves measure lengths and BPM identifiers regardless of declaration order.
    ///
    /// # Errors
    /// Rejects missing timing information, invalid numbers and unsupported measure offsets.
    pub fn read(score: &Score) -> Result<Self, String> {
        let mut lengths = BTreeMap::new();
        let mut bpms = BTreeMap::new();
        let mut wave_offset = None;
        for line in score.source().trim_start_matches('\u{feff}').lines() {
            if line.starts_with("#MEASUREBS") || line.starts_with("#BASEBPM") {
                return Err(format!("Unsupported timing directive {line}"));
            }
            if let Some(value) = line.strip_prefix("#WAVEOFFSET ") {
                wave_offset = Some(
                    value
                        .trim()
                        .parse::<f64>()
                        .ok()
                        .filter(|v| v.is_finite())
                        .ok_or_else(|| format!("Invalid {line}"))?,
                );
            }
            let Some((key, body)) = line.strip_prefix('#').and_then(|s| s.split_once(':')) else {
                continue;
            };
            if let Some(id) = key.strip_prefix("BPM") {
                bpms.insert(id, positive(body)?);
            } else if let Some(number) = key.strip_suffix("02").filter(|s| s.len() == MEASURE_DIGITS)
                && let Ok(measure) = number.parse::<u16>()
            {
                lengths.insert(measure, positive(body)?);
            }
        }
        let last = score
            .rows
            .iter()
            .map(|r| r.measure)
            .max()
            .ok_or("No grid")?;
        let mut length = *lengths.get(&0).ok_or("Missing measure zero length")?;
        let mut starts = vec![0.0];
        for measure in 0..=last {
            if let Some(&new) = lengths.get(&measure) {
                length = new;
            }
            starts.push(starts[usize::from(measure)] + length);
        }
        let mut changes = Vec::new();
        for (row, cells) in score.rows().filter(|(r, _)| r.channel == "08") {
            let m = usize::from(row.measure);
            let count = u32::try_from(cells.len() / CELL_LENGTH).map_err(|e| format!("Grid too long {e}"))?;
            for slot in 0..count {
                let i = slot as usize * CELL_LENGTH;
                let id = &cells[i..i + CELL_LENGTH];
                if id == "00" {
                    continue;
                }
                let bpm = *bpms.get(id).ok_or_else(|| format!("Undefined BPM {id}"))?;
                let beat =
                    starts[m] + (starts[m + 1] - starts[m]) * f64::from(slot) / f64::from(count);
                changes.push((beat, bpm));
            }
        }
        if !changes.iter().any(|&(beat, _)| beat == 0.0) {
            return Err("Missing initial tempo".into());
        }
        Ok(Self {
            starts,
            tempo: Tempo::new(changes),
            wave_offset,
        })
    }

    /// Returns the first beat of a measure through the end of the indexed grid.
    #[must_use]
    pub fn start(&self, measure: u16) -> Option<f64> {
        self.starts.get(usize::from(measure)).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractional_measure_and_mid_bar_bpm() {
        let score = Score::parse(
            "#00002: 3.5\n#00008: 0102\n#00112:12\n#BPM02:60\n#BPM01:120\n#WAVEOFFSET 7.31".into(),
        )
        .unwrap();
        let clock = Clock::read(&score).unwrap();
        assert_eq!(clock.start(2), Some(7.0));
        assert_eq!(clock.tempo.time(3.5), 2.625);
        assert_eq!(clock.wave_offset, Some(7.31));
    }
}
