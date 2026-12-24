//! Lock-free bounded queues for the render thread: no locks and no allocation after creation.
//!
//! [`Ring`] is a bounded multi-producer, multi-consumer queue with per-slot sequence numbers
//! (Vyukov's design): each operation is one compare-and-swap on a cursor plus one store to the
//! slot's sequence, so the render thread never waits on another thread. [`Latest`] is a one-item
//! mailbox where a newer value replaces an unconsumed older one.

use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::ptr;
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

/// Keeps the two cursors on separate cache lines so producer and consumer do not contend.
#[repr(align(64))]
struct Padded(AtomicUsize);

struct Slot<T> {
    sequence: AtomicUsize,
    value: UnsafeCell<MaybeUninit<T>>,
}

/// A bounded lock-free queue.
pub struct Ring<T> {
    slots: Box<[Slot<T>]>,
    mask: usize,
    head: Padded,
    tail: Padded,
}

// SAFETY: A slot's value is written by the one producer that claimed it through `tail` and read
// by the one consumer that claimed it through `head`; its sequence number orders the two.
unsafe impl<T: Send> Send for Ring<T> {}
// SAFETY: As above: all shared access goes through the atomic cursors and sequence numbers.
unsafe impl<T: Send> Sync for Ring<T> {}

impl<T> Ring<T> {
    /// A queue holding at least `capacity` items (rounded up to a power of two).
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        let size = capacity.max(2).next_power_of_two();
        Self {
            slots: (0..size)
                .map(|i| Slot {
                    sequence: AtomicUsize::new(i),
                    value: UnsafeCell::new(MaybeUninit::uninit()),
                })
                .collect(),
            mask: size - 1,
            head: Padded(AtomicUsize::new(0)),
            tail: Padded(AtomicUsize::new(0)),
        }
    }

    /// Adds `value`.
    ///
    /// # Errors
    ///
    /// Hands `value` back when the queue is full.
    pub fn push(&self, value: T) -> Result<(), T> {
        let mut tail = self.tail.0.load(Ordering::Relaxed);
        loop {
            let slot = &self.slots[tail & self.mask];
            let sequence = slot.sequence.load(Ordering::Acquire);
            #[expect(
                clippy::cast_possible_wrap,
                reason = "cursor distance is below the capacity"
            )]
            let lag = sequence.wrapping_sub(tail) as isize;
            match lag.cmp(&0) {
                std::cmp::Ordering::Equal => {
                    match self.tail.0.compare_exchange_weak(
                        tail,
                        tail.wrapping_add(1),
                        Ordering::Relaxed,
                        Ordering::Relaxed,
                    ) {
                        Ok(_) => {
                            // SAFETY: Winning the CAS gives this producer the slot until it bumps `sequence`.
                            unsafe { (*slot.value.get()).write(value) };
                            slot.sequence.store(tail.wrapping_add(1), Ordering::Release);
                            return Ok(());
                        }
                        Err(now) => tail = now,
                    }
                }
                std::cmp::Ordering::Less => return Err(value),
                std::cmp::Ordering::Greater => tail = self.tail.0.load(Ordering::Relaxed),
            }
        }
    }

    /// Takes the oldest item.
    pub fn pop(&self) -> Option<T> {
        let mut head = self.head.0.load(Ordering::Relaxed);
        loop {
            let slot = &self.slots[head & self.mask];
            let sequence = slot.sequence.load(Ordering::Acquire);
            #[expect(
                clippy::cast_possible_wrap,
                reason = "cursor distance is below the capacity"
            )]
            let lag = sequence.wrapping_sub(head.wrapping_add(1)) as isize;
            match lag.cmp(&0) {
                std::cmp::Ordering::Equal => {
                    match self.head.0.compare_exchange_weak(
                        head,
                        head.wrapping_add(1),
                        Ordering::Relaxed,
                        Ordering::Relaxed,
                    ) {
                        Ok(_) => {
                            // SAFETY: Winning the CAS gives this consumer the written slot.
                            let value = unsafe { (*slot.value.get()).assume_init_read() };
                            slot.sequence
                                .store(head.wrapping_add(self.mask + 1), Ordering::Release);
                            return Some(value);
                        }
                        Err(now) => head = now,
                    }
                }
                std::cmp::Ordering::Less => return None,
                std::cmp::Ordering::Greater => head = self.head.0.load(Ordering::Relaxed),
            }
        }
    }

    /// Whether no slot is free, as seen now.
    pub fn is_full(&self) -> bool {
        let tail = self.tail.0.load(Ordering::Acquire);
        let head = self.head.0.load(Ordering::Acquire);
        tail.wrapping_sub(head) > self.mask
    }
}

impl<T> std::fmt::Debug for Ring<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ring")
            .field("capacity", &(self.mask + 1))
            .finish_non_exhaustive()
    }
}

impl<T> Drop for Ring<T> {
    fn drop(&mut self) {
        while self.pop().is_some() {}
    }
}

/// A one-item mailbox: `put` replaces an item not yet taken and returns it to the caller.
pub struct Latest<T>(AtomicPtr<T>);

impl<T> std::fmt::Debug for Latest<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Latest").finish_non_exhaustive()
    }
}

impl<T> Default for Latest<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Latest<T> {
    /// An empty mailbox.
    #[must_use]
    pub const fn new() -> Self {
        Self(AtomicPtr::new(ptr::null_mut()))
    }

    /// Leaves `value`, handing back the item it replaced so the caller frees it.
    pub fn put(&self, value: Box<T>) -> Option<Box<T>> {
        let old = self.0.swap(Box::into_raw(value), Ordering::AcqRel);
        // SAFETY: Every non-null pointer here came from `Box::into_raw` and is owned by the cell.
        (!old.is_null()).then(|| unsafe { Box::from_raw(old) })
    }

    /// Takes the item, if any. Moves only the box pointer, so it never allocates or frees.
    pub fn take(&self) -> Option<Box<T>> {
        let old = self.0.swap(ptr::null_mut(), Ordering::AcqRel);
        // SAFETY: As in `put`.
        (!old.is_null()).then(|| unsafe { Box::from_raw(old) })
    }
}

impl<T> Drop for Latest<T> {
    fn drop(&mut self) {
        drop(self.take());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn keeps_order_and_reports_full_and_empty() {
        let ring = Ring::new(3);
        assert_eq!(ring.pop(), None);
        for i in 0..4 {
            ring.push(i).unwrap();
        }
        assert!(ring.is_full());
        assert_eq!(ring.push(9), Err(9));
        assert_eq!(ring.pop(), Some(0));
        ring.push(4).unwrap();
        assert_eq!(
            std::iter::from_fn(|| ring.pop()).collect::<Vec<_>>(),
            [1, 2, 3, 4]
        );
    }

    #[test]
    fn threads_pass_every_item_exactly_once() {
        let ring = Arc::new(Ring::new(64));
        let producers: Vec<_> = (0..4u64)
            .map(|p| {
                let ring = Arc::clone(&ring);
                std::thread::spawn(move || {
                    for i in 0..50_000 {
                        let mut v = p * 1_000_000 + i;
                        while let Err(back) = ring.push(v) {
                            v = back;
                            std::hint::spin_loop();
                        }
                    }
                })
            })
            .collect();
        let mut last = [None::<u64>; 4];
        let mut count = 0;
        while count < 200_000 {
            if let Some(v) = ring.pop() {
                let p = usize::try_from(v / 1_000_000).unwrap();
                assert!(last[p].is_none_or(|l| l < v), "per-producer order");
                last[p] = Some(v);
                count += 1;
            }
        }
        for p in producers {
            p.join().unwrap();
        }
        assert_eq!(ring.pop(), None);
    }

    #[test]
    fn dropping_frees_queued_items() {
        let item = Arc::new(());
        let ring = Ring::new(4);
        ring.push(Arc::clone(&item)).unwrap();
        ring.push(Arc::clone(&item)).unwrap();
        drop(ring);
        assert_eq!(Arc::strong_count(&item), 1);
        let latest = Latest::new();
        assert!(latest.put(Box::new(Arc::clone(&item))).is_none());
        assert!(latest.put(Box::new(Arc::clone(&item))).is_some());
        drop(latest);
        assert_eq!(Arc::strong_count(&item), 1);
    }
}
