//! Sound starts on their way from the control thread to a source on the render thread.

// Rust guideline compliant 2026-12-24

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use crate::output::Clock;
use crate::ring::Ring;

/// Starts that can be in flight. More means the render thread is not running.
const QUEUED_STARTS: usize = 1024;
/// Starts a reader can hold back for their frame. A dense chart asks for a few per render
/// quantum; past this many the oldest due start is made at once rather than dropped.
const PENDING_STARTS: usize = 64;

/// A request to start a sound.
#[derive(Clone, Copy, Debug, Default)]
pub struct Start {
    /// The sound's place in its engine.
    pub sound: u32,
    /// The gain it plays at.
    pub gain: f32,
    /// The mixer frame to start on; earlier frames (and 0) start on the next frame mixed.
    due: u64,
    /// Place in the start order, compared against stops.
    order: u64,
}

/// The control side: starts, pauses and stops the sounds of one source.
#[derive(Debug)]
pub struct StartQueue {
    /// Hands each start its place in the order.
    order: AtomicU64,
    starts: Ring<Start>,
    paused: AtomicBool,
    /// Starts up to this place in the order are stopped.
    stopped: AtomicU64,
}

impl Default for StartQueue {
    fn default() -> Self {
        Self {
            order: AtomicU64::new(0),
            starts: Ring::new(QUEUED_STARTS),
            paused: AtomicBool::new(false),
            stopped: AtomicU64::new(0),
        }
    }
}

impl StartQueue {
    /// Starts `sound` at `gain` on mixer frame `due` (0: the next frame mixed).
    pub fn start(&self, sound: u32, gain: f32, due: u64) {
        let order = self.order.fetch_add(1, Ordering::Relaxed) + 1;
        // A full queue means the render thread is not running; the sound is dropped.
        let _ = self.starts.push(Start {
            sound,
            gain,
            due,
            order,
        });
    }

    /// Holds every sound where it is, or runs them on.
    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Release);
    }

    /// Whether the sounds are held.
    #[must_use]
    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::Acquire)
    }

    /// Cuts off every sound started so far and lifts a pause.
    pub fn stop_all(&self) {
        let last = self.order.fetch_add(1, Ordering::Relaxed) + 1;
        self.stopped.store(last, Ordering::Release);
        self.paused.store(false, Ordering::Release);
    }
}

/// The render side: hands each start out on its frame, in start order.
#[derive(Debug)]
pub struct StartReader {
    queue: Arc<StartQueue>,
    /// The output's frame clock; without it every start is made at once.
    clock: Option<Arc<Clock>>,
    /// Starts waiting for their frame, in start order.
    pending: [Start; PENDING_STARTS],
    waiting: usize,
    stopped: u64,
}

impl StartReader {
    /// Reads the starts of `queue` by `clock`.
    #[must_use]
    pub fn new(queue: Arc<StartQueue>, clock: Option<Arc<Clock>>) -> Self {
        let stopped = queue.stopped.load(Ordering::Acquire);
        Self {
            queue,
            clock,
            pending: [Start::default(); PENDING_STARTS],
            waiting: 0,
            stopped,
        }
    }

    /// Whether [`StartQueue::stop_all`] was called since the last time this was asked.
    #[inline]
    pub fn take_stop(&mut self) -> bool {
        let stopped = self.queue.stopped.load(Ordering::Acquire);
        if stopped == self.stopped {
            return false;
        }
        self.stopped = stopped;
        self.waiting = 0;
        true
    }

    /// Whether the sounds are held.
    #[inline]
    #[must_use]
    pub fn is_paused(&self) -> bool {
        self.queue.is_paused()
    }

    /// The next start to make on the frame now being mixed.
    #[inline]
    pub fn next_due(&mut self) -> Option<Start> {
        while let Some(start) = self.queue.starts.pop() {
            if start.order <= self.stopped {
                continue;
            }
            if self.waiting == PENDING_STARTS {
                let oldest = self.remove(0);
                self.push(start);
                return Some(oldest);
            }
            self.push(start);
        }
        if self.waiting == 0 {
            return None;
        }
        let now = self.clock.as_ref().map_or(u64::MAX, |clock| clock.now());
        let due = self.pending[..self.waiting]
            .iter()
            .position(|start| start.due <= now)?;
        Some(self.remove(due))
    }

    fn push(&mut self, start: Start) {
        self.pending[self.waiting] = start;
        self.waiting += 1;
    }

    fn remove(&mut self, index: usize) -> Start {
        let start = self.pending[index];
        self.pending.copy_within(index + 1..self.waiting, index);
        self.waiting -= 1;
        start
    }
}
