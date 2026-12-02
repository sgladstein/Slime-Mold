//! **The game's live heap** (2026-12-02, the performance thread): every
//! allocation counted, so a bot game's result line (`league`'s `heap=`,
//! `peak_heap=`) says how much of its memory is the game's own. On the PC
//! the process's private bytes hold the GPU driver's memory too: Engine's
//! traces of 12-01 had a full-clock planet 11 game grow from 0.85 to 3.1 GB
//! private over 45 game minutes, with a cloud trace of its first 100 s
//! showing only the walking-map cache (at most 128 MB, `paths::MAP_CELLS_MAX`)
//! and two lists, since bounded, growing. Two relaxed atomic adds an
//! allocation: about 30,000 a second in a planet 11 bot game, far under a
//! millisecond a second.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// The system allocator, counted.
pub struct Counted;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn grew(n: usize) {
    let now = LIVE.fetch_add(n, Relaxed) + n;
    PEAK.fetch_max(now, Relaxed);
}

unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = System.alloc(l);
        if !p.is_null() {
            grew(l.size());
        }
        p
    }

    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        let p = System.alloc_zeroed(l);
        if !p.is_null() {
            grew(l.size());
        }
        p
    }

    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l);
        LIVE.fetch_sub(l.size(), Relaxed);
    }

    unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 {
        let q = System.realloc(p, l, new);
        if !q.is_null() {
            if new >= l.size() {
                grew(new - l.size());
            } else {
                LIVE.fetch_sub(l.size() - new, Relaxed);
            }
        }
        q
    }
}

/// Live heap bytes now.
pub fn live() -> usize {
    LIVE.load(Relaxed)
}

/// The most live heap bytes so far.
pub fn peak() -> usize {
    PEAK.load(Relaxed)
}
