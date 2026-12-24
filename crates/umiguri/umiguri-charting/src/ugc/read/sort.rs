//! A port of the Microsoft C++ standard library's `std::sort`.
//!
//! `std::sort` is not stable, and Margrete sorts time signatures, scroll speeds and the notes of
//! old files with it. Elements that compare equal therefore end up in the order this exact
//! algorithm leaves them in, which a different sort would change. The structure follows the
//! library's `_Sort_unchecked` (introsort: quicksort with a median-of-three or ninther pivot, a
//! heap sort fallback and an insertion sort for short ranges), as inlined at `FUN_140075c70`.

// Rust guideline compliant 2026-10-09

/// Ranges this short are finished with an insertion sort (`_ISORT_MAX`).
const INSERTION_MAX: usize = 32;

/// Ranges longer than this pick the pivot with Tukey's ninther instead of a median of three.
const NINTHER_MIN: usize = 40;

/// Sorts `v` by `less` exactly like `std::sort(begin, end, less)`.
pub(crate) fn sort<T: Copy>(v: &mut [T], less: impl Fn(&T, &T) -> bool) {
    let n = v.len();
    sort_range(v, 0, n, n, &less);
}

fn sort_range<T: Copy>(v: &mut [T], mut first: usize, mut last: usize, mut ideal: usize, less: &impl Fn(&T, &T) -> bool) {
    loop {
        if last - first <= INSERTION_MAX {
            insertion_sort(&mut v[first..last], less);
            return;
        }
        if ideal == 0 {
            make_heap(&mut v[first..last], less);
            sort_heap(&mut v[first..last], less);
            return;
        }
        let (mid_first, mid_last) = partition(v, first, last, less);
        // Allow 1.5 log2(n) divisions before falling back to the heap sort.
        ideal = (ideal >> 1) + (ideal >> 2);
        if mid_first - first < last - mid_last {
            sort_range(v, first, mid_first, ideal, less);
            first = mid_last;
        } else {
            sort_range(v, mid_last, last, ideal, less);
            last = mid_first;
        }
    }
}

/// `_Insertion_sort_unchecked`; stable.
fn insertion_sort<T: Copy>(v: &mut [T], less: &impl Fn(&T, &T) -> bool) {
    for mid in 1..v.len() {
        let value = v[mid];
        let mut hole = mid;
        if less(&value, &v[0]) {
            v.copy_within(0..mid, 1);
            hole = 0;
        } else {
            while less(&value, &v[hole - 1]) {
                v[hole] = v[hole - 1];
                hole -= 1;
            }
        }
        v[hole] = value;
    }
}

/// `_Med3_unchecked`: moves the median of three elements to `mid`.
fn median_of_three<T: Copy>(v: &mut [T], first: usize, mid: usize, last: usize, less: &impl Fn(&T, &T) -> bool) {
    if less(&v[mid], &v[first]) {
        v.swap(mid, first);
    }
    if less(&v[last], &v[mid]) {
        v.swap(last, mid);
        if less(&v[mid], &v[first]) {
            v.swap(mid, first);
        }
    }
}

/// `_Guess_median_unchecked`; `last` is inclusive.
fn guess_median<T: Copy>(v: &mut [T], first: usize, mid: usize, last: usize, less: &impl Fn(&T, &T) -> bool) {
    let count = last - first;
    if count > NINTHER_MIN {
        let step = (count + 1) >> 3;
        let two_step = step << 1;
        median_of_three(v, first, first + step, first + two_step, less);
        median_of_three(v, mid - step, mid, mid + step, less);
        median_of_three(v, last - two_step, last - step, last, less);
        median_of_three(v, first + step, mid, last - step, less);
    } else {
        median_of_three(v, first, mid, last, less);
    }
}

/// `_Partition_by_median_guess_unchecked`: a three-way partition of `[first, last)`.
///
/// Returns the range of elements equal to the pivot.
fn partition<T: Copy>(v: &mut [T], first: usize, last: usize, less: &impl Fn(&T, &T) -> bool) -> (usize, usize) {
    let mid = first + ((last - first) >> 1);
    guess_median(v, first, mid, last - 1, less);
    let mut pfirst = mid;
    let mut plast = pfirst + 1;
    let equal = |v: &[T], a: usize, b: usize| !less(&v[a], &v[b]) && !less(&v[b], &v[a]);

    while first < pfirst && equal(v, pfirst - 1, pfirst) {
        pfirst -= 1;
    }
    while plast < last && equal(v, plast, pfirst) {
        plast += 1;
    }

    let mut gfirst = plast;
    let mut glast = pfirst;
    loop {
        while gfirst < last {
            if less(&v[pfirst], &v[gfirst]) {
            } else if less(&v[gfirst], &v[pfirst]) {
                break;
            } else {
                if plast != gfirst {
                    v.swap(plast, gfirst);
                }
                plast += 1;
            }
            gfirst += 1;
        }
        while first < glast {
            if less(&v[glast - 1], &v[pfirst]) {
            } else if less(&v[pfirst], &v[glast - 1]) {
                break;
            } else {
                pfirst -= 1;
                if pfirst != glast - 1 {
                    v.swap(pfirst, glast - 1);
                }
            }
            glast -= 1;
        }

        if glast == first && gfirst == last {
            return (pfirst, plast);
        }
        if glast == first {
            // No room at the bottom: rotate the pivot run upward.
            if plast != gfirst {
                v.swap(pfirst, plast);
            }
            plast += 1;
            v.swap(pfirst, gfirst);
            pfirst += 1;
            gfirst += 1;
        } else if gfirst == last {
            // No room at the top: rotate the pivot run downward.
            glast -= 1;
            pfirst -= 1;
            if glast != pfirst {
                v.swap(glast, pfirst);
            }
            plast -= 1;
            v.swap(pfirst, plast);
        } else {
            glast -= 1;
            v.swap(gfirst, glast);
            gfirst += 1;
        }
    }
}

/// `_Push_heap_by_index`: moves `value` up from `hole` towards `top`.
fn push_heap_by_index<T: Copy>(v: &mut [T], mut hole: usize, top: usize, value: T, less: &impl Fn(&T, &T) -> bool) {
    while top < hole {
        let parent = (hole - 1) >> 1;
        if !less(&v[parent], &value) {
            break;
        }
        v[hole] = v[parent];
        hole = parent;
    }
    v[hole] = value;
}

/// `_Pop_heap_hole_by_index`: moves the hole down to a leaf of the heap `v[..bottom]`, then
/// pushes `value` into it.
fn pop_heap_hole_by_index<T: Copy>(v: &mut [T], mut hole: usize, bottom: usize, value: T, less: &impl Fn(&T, &T) -> bool) {
    let top = hole;
    let mut index = hole;
    let max_non_leaf = (bottom - 1) >> 1;
    while index < max_non_leaf {
        index = 2 * index + 2;
        if less(&v[index], &v[index - 1]) {
            index -= 1;
        }
        v[hole] = v[index];
        hole = index;
    }
    if index == max_non_leaf && bottom.is_multiple_of(2) {
        v[hole] = v[bottom - 1];
        hole = bottom - 1;
    }
    push_heap_by_index(v, hole, top, value, less);
}

/// `_Make_heap_unchecked`.
fn make_heap<T: Copy>(v: &mut [T], less: &impl Fn(&T, &T) -> bool) {
    let bottom = v.len();
    let mut hole = bottom >> 1;
    while hole > 0 {
        hole -= 1;
        let value = v[hole];
        pop_heap_hole_by_index(v, hole, bottom, value, less);
    }
}

/// `_Sort_heap_unchecked`.
fn sort_heap<T: Copy>(v: &mut [T], less: &impl Fn(&T, &T) -> bool) {
    for last in (2..=v.len()).rev() {
        // `_Pop_heap_unchecked`: move the top to `last - 1` and reheap the rest.
        let bottom = last - 1;
        let value = v[bottom];
        v[bottom] = v[0];
        pop_heap_hole_by_index(v, 0, bottom, value, less);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small deterministic generator, so the tests need no extra dependency.
    fn values(n: usize, modulus: u32) -> Vec<(u32, usize)> {
        let mut x = 0x2545_F491_u32;
        (0..n)
            .map(|i| {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                (x % modulus, i)
            })
            .collect()
    }

    #[test]
    fn sorts_every_size_and_path() {
        for n in [0, 1, 2, 31, 32, 33, 40, 41, 42, 100, 1000, 5000] {
            for modulus in [1, 3, 50, u32::MAX] {
                let mut v = values(n, modulus);
                sort(&mut v, |a, b| a.0 < b.0);
                assert!(v.windows(2).all(|w| w[0].0 <= w[1].0), "n={n} modulus={modulus}");
                let mut ids: Vec<usize> = v.iter().map(|e| e.1).collect();
                ids.sort_unstable();
                assert!(ids.iter().copied().eq(0..n));
            }
        }
    }

    #[test]
    fn short_ranges_are_stable() {
        let mut v = values(32, 3);
        let mut want = v.clone();
        want.sort_by_key(|e| e.0);
        sort(&mut v, |a, b| a.0 < b.0);
        assert_eq!(v, want);
    }

    #[test]
    fn heap_sort_fallback_sorts() {
        let mut v = values(500, 7);
        let n = v.len();
        make_heap(&mut v, &|a: &(u32, usize), b: &(u32, usize)| a.0 < b.0);
        sort_heap(&mut v[..n], &|a: &(u32, usize), b: &(u32, usize)| a.0 < b.0);
        assert!(v.windows(2).all(|w| w[0].0 <= w[1].0));
    }
}
