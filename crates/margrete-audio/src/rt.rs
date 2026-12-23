//! Real-time scheduling for the audio output thread.
//!
//! The output callback runs on a thread the audio backend makes, at normal priority. On a busy
//! machine (a build running, memory pressure) the scheduler then leaves it waiting past its
//! deadline and the device underruns. The mixer calls [`promote_current_thread`] once from
//! inside the callback to move that thread ahead of ordinary work.

// Rust guideline compliant 2026-10-09

/// The round-robin real-time priority asked for: above every normal thread, well below the
/// sound server's own threads (PipeWire runs its data loop at 88).
#[cfg(target_os = "linux")]
const RT_PRIORITY: libc::c_int = 20;
/// The nice level asked for when real-time scheduling is not permitted.
#[cfg(target_os = "linux")]
const FALLBACK_NICE: libc::c_int = -11;

/// Raises the calling thread to real-time priority, or to a high normal priority when the
/// user's limits do not allow real-time. Failure is harmless and silent: the thread keeps
/// running as it was.
#[cfg(target_os = "linux")]
pub(crate) fn promote_current_thread() {
    let param = libc::sched_param { sched_priority: RT_PRIORITY };
    // SAFETY: `sched_setscheduler` with pid 0 acts on the calling thread only and reads
    // `param`, which is initialized and outlives the call.
    let realtime =
        unsafe { libc::sched_setscheduler(0, libc::SCHED_RR | libc::SCHED_RESET_ON_FORK, &raw const param) } == 0;
    if !realtime {
        // SAFETY: `setpriority` with `PRIO_PROCESS` and id 0 changes only the calling
        // thread's nice value on Linux and takes no pointers.
        let _ = unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, FALLBACK_NICE) };
    }
}

/// Other platforms' audio backends already run their callbacks at a raised priority.
#[cfg(not(target_os = "linux"))]
pub(crate) fn promote_current_thread() {}
