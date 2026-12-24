//! Grades, and where a press falls inside a note's window.

use chunithm_game_data::judge_timing::TierLimits;

use crate::judgment::{Judgment, TimingDetail};

/// How well something was hit, worst first. The game tells the innermost window ("JUSTICE HEAVEN")
/// apart from JUSTICE CRITICAL only to leave out FAST and LATE.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Grade {
    Miss,
    Attack,
    Justice,
    JusticeCritical,
    JusticeHeaven,
}

impl Grade {
    pub(super) const fn judgment(self) -> Judgment {
        match self {
            Self::Miss => Judgment::Miss,
            Self::Attack => Judgment::Attack,
            Self::Justice => Judgment::Justice,
            Self::JusticeCritical | Self::JusticeHeaven => Judgment::JusticeCritical,
        }
    }
}

/// Where a press falls inside a note's window (table `0x1c6d518`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Evaluation {
    /// Before the window.
    #[default]
    Outside,
    /// Inside the window, but not a hit yet.
    Waiting,
    FastMiss,
    FastAttack,
    FastJustice,
    FastJusticeCritical,
    JusticeHeaven,
    LateJusticeCritical,
    LateJustice,
    LateAttack,
    LateMiss,
    /// Past the window.
    Expired,
}

impl Evaluation {
    /// Which of two evaluations counts: the higher one.
    pub(super) const fn priority(self) -> u8 {
        match self {
            Self::Outside => 0,
            Self::Waiting => 1,
            Self::Expired => 2,
            Self::LateMiss => 3,
            Self::FastMiss => 4,
            Self::LateAttack => 5,
            Self::FastAttack => 6,
            Self::LateJustice => 7,
            Self::FastJustice => 8,
            Self::LateJusticeCritical => 9,
            Self::FastJusticeCritical => 10,
            Self::JusticeHeaven => 11,
        }
    }

    pub(super) const fn is_hit(self) -> bool {
        !matches!(self, Self::Outside | Self::Waiting)
    }

    pub(super) const fn grade(self) -> Grade {
        match self {
            Self::Outside | Self::Waiting | Self::FastMiss | Self::LateMiss | Self::Expired => Grade::Miss,
            Self::FastAttack | Self::LateAttack => Grade::Attack,
            Self::FastJustice | Self::LateJustice => Grade::Justice,
            Self::FastJusticeCritical | Self::LateJusticeCritical => Grade::JusticeCritical,
            Self::JusticeHeaven => Grade::JusticeHeaven,
        }
    }

    /// FAST or LATE as it is shown and counted. A MISS shows neither.
    pub(super) const fn detail(self) -> TimingDetail {
        match self {
            Self::FastAttack | Self::FastJustice | Self::FastJusticeCritical => TimingDetail::Fast,
            Self::LateAttack | Self::LateJustice | Self::LateJusticeCritical => TimingDetail::Late,
            _ => TimingDetail::Exact,
        }
    }
}

/// The window of one lane, or of one AIR input, in frames from the time of the note.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Window {
    pub(super) fast: TierLimits,
    pub(super) late: TierLimits,
    pub(super) centre: f32,
}

impl Window {
    /// The window `fast` to `late` moved by `centre` frames.
    pub(super) const fn around(fast: TierLimits, late: TierLimits, centre: f32) -> Self {
        Self { fast: moved(fast, centre), late: moved(late, centre), centre }
    }

    /// Whether `time` lies inside the outermost limits.
    pub(super) fn is_open(&self, time: f32) -> bool {
        self.fast.miss <= time && time < self.late.miss
    }

    /// What a press at `time` is (`0xc54e70`), innermost limits first.
    pub(super) fn evaluate(&self, time: f32) -> Evaluation {
        let inside = |fast: f32, late: f32| fast <= time && time < late;
        let is_late = time >= self.centre;
        let side = |fast, late| if is_late { late } else { fast };
        if inside(self.fast.justice_heaven, self.late.justice_heaven) {
            Evaluation::JusticeHeaven
        } else if inside(self.fast.justice_critical, self.late.justice_critical) {
            side(Evaluation::FastJusticeCritical, Evaluation::LateJusticeCritical)
        } else if inside(self.fast.justice, self.late.justice) {
            side(Evaluation::FastJustice, Evaluation::LateJustice)
        } else if inside(self.fast.attack, self.late.attack) {
            side(Evaluation::FastAttack, Evaluation::LateAttack)
        } else if inside(self.fast.miss, self.late.miss) {
            side(Evaluation::FastMiss, Evaluation::LateMiss)
        } else {
            side(Evaluation::Outside, Evaluation::Expired)
        }
    }
}

const fn moved(limits: TierLimits, by: f32) -> TierLimits {
    TierLimits {
        miss: limits.miss + by,
        attack: limits.attack + by,
        justice: limits.justice + by,
        justice_critical: limits.justice_critical + by,
        justice_heaven: limits.justice_heaven + by,
    }
}
