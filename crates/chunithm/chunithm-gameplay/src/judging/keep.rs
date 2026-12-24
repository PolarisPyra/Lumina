//! How long a held note was let go (`0xc562a0`, `0xc54fc0`, `0xc56050`).

use chunithm_game_data::judge_timing::ReleaseLimits;

use super::evaluation::Grade;

/// Follows one HOLD, SLIDE or AIR long. Times are frames from the start of the note.
#[derive(Debug, Clone, Copy)]
pub(super) struct KeepTracker {
    limits: ReleaseLimits,
    /// Nothing before this counts.
    begin: f32,
    offset: f32,
    end: f32,
    ever_held: bool,
    last_held: f32,
    current_gap: f32,
    longest_gap: f32,
}

impl KeepTracker {
    /// `earliest` is where the window of the note's head opens, `length` the length of the note.
    pub(super) fn new(limits: ReleaseLimits, offset: f32, earliest: f32, length: f32) -> Self {
        Self {
            limits,
            begin: earliest + offset,
            offset,
            end: length + offset,
            ever_held: false,
            last_held: 0.0,
            current_gap: 0.0,
            longest_gap: 0.0,
        }
    }

    /// Goes on from `time` as if the note had been held up to there.
    pub(super) fn resume(&mut self, time: f32) {
        self.ever_held = true;
        self.last_held = time.min(self.end);
        self.current_gap = 0.0;
        self.longest_gap = 0.0;
    }

    /// Takes in one frame. Returns whether the note still counts as held without a break.
    pub(super) fn update(&mut self, time: f32, held: bool) -> bool {
        if time < self.begin {
            return false;
        }
        let now = time.min(self.end);
        self.ever_held |= held;
        if held {
            self.last_held = now;
        }
        self.current_gap = now - self.last_held.max(self.offset);
        self.longest_gap = self.longest_gap.max(self.current_gap);
        self.ever_held && self.current_gap <= self.limits.justice_heaven
    }

    /// The grade of the longest release since the last tick.
    pub(super) fn grade(&self) -> Grade {
        if !self.ever_held {
            return Grade::Miss;
        }
        let ReleaseLimits { justice_heaven, justice_critical, justice, attack } = self.limits;
        [
            (justice_heaven, Grade::JusticeHeaven),
            (justice_critical, Grade::JusticeCritical),
            (justice, Grade::Justice),
            (attack, Grade::Attack),
        ]
        .into_iter()
        .find(|&(limit, _)| self.longest_gap <= limit)
        .map_or(Grade::Miss, |(_, grade)| grade)
    }

    /// Starts the stretch of the next tick. A release that is still going on carries over.
    pub(super) fn close_stretch(&mut self) {
        self.longest_gap = self.current_gap;
    }
}
