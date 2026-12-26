//! Judgment tiers and how a hit's timing picks one.

use crate::judgment_windows::{LongWindow, TierWindow};

/// Judgment tier (`v0=0, fe=1, w0=2, _e=3, he=4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Judgment {
    JusticeCritical = 1,
    Justice = 2,
    Attack = 3,
    Miss = 4,
}

impl Judgment {
    /// Display string matching UMIGURI's judgment popup.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::JusticeCritical => "JUSTICE CRITICAL",
            Self::Justice => "JUSTICE",
            Self::Attack => "ATTACK",
            Self::Miss => "MISS",
        }
    }
}

/// Fast/Late timing detail (`g0 = 4096`, `m0 = 8192`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimingDetail {
    Exact,
    Fast,
    Late,
}

/// Evaluates `delta = note.time - judge_time` against UMIGURI's `TierWindow`.
#[must_use]
pub fn evaluate_tier(delta: f64, w: &TierWindow) -> (Judgment, TimingDetail) {
    if delta > w.fast_justice {
        (Judgment::Attack, TimingDetail::Fast)
    } else if delta > w.fast_justice_critical {
        (Judgment::Justice, TimingDetail::Fast)
    } else if delta > w.fast_exact_justice_critical {
        (Judgment::JusticeCritical, TimingDetail::Fast)
    } else if delta >= w.late_exact_justice_critical {
        (Judgment::JusticeCritical, TimingDetail::Exact)
    } else if delta >= w.late_justice_critical {
        (Judgment::JusticeCritical, TimingDetail::Late)
    } else if delta >= w.late_justice {
        (Judgment::Justice, TimingDetail::Late)
    } else if delta >= w.late_attack {
        (Judgment::Attack, TimingDetail::Late)
    } else {
        (Judgment::Miss, TimingDetail::Late)
    }
}

/// Grade a HOLD / SLIDE sustain would receive with `drop_timer` seconds of release (`0x466fa9`).
pub(crate) fn hold_grade(ever_held: bool, drop_timer: f64, window: &LongWindow) -> Judgment {
    if !ever_held || drop_timer > window.limit_attack {
        Judgment::Miss
    } else if drop_timer <= window.limit_justice_critical {
        Judgment::JusticeCritical
    } else if drop_timer <= window.limit_justice {
        Judgment::Justice
    } else {
        Judgment::Attack
    }
}
