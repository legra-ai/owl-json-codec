//! Time and peak heap of one operation.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    fmt,
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, Instant},
};

use crate::{codec::Codec, corpus::Corpus, subjects::Subject};

/// System allocator that tracks live and peak heap bytes.
pub struct PeakAllocator {
    live: AtomicUsize,
    peak: AtomicUsize,
}

impl PeakAllocator {
    pub const fn new() -> Self {
        Self {
            live: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
        }
    }

    fn reset_peak(&self) -> usize {
        let live = self.live.load(Ordering::SeqCst);
        self.peak.store(live, Ordering::SeqCst);
        live
    }

    fn peak(&self) -> usize {
        self.peak.load(Ordering::SeqCst)
    }

    fn grow(&self, bytes: usize) {
        let live = self.live.fetch_add(bytes, Ordering::Relaxed) + bytes;
        self.peak.fetch_max(live, Ordering::Relaxed);
    }

    fn shrink(&self, bytes: usize) {
        self.live.fetch_sub(bytes, Ordering::Relaxed);
    }
}

// SAFETY: every call delegates to `System` with the caller's layout.
unsafe impl GlobalAlloc for PeakAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: forwarded unchanged.
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            self.grow(layout.size());
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: forwarded unchanged.
        unsafe { System.dealloc(pointer, layout) };
        self.shrink(layout.size());
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: forwarded unchanged.
        let moved = unsafe { System.realloc(pointer, layout, size) };
        if !moved.is_null() {
            if size > layout.size() {
                self.grow(size - layout.size());
            } else {
                self.shrink(layout.size() - size);
            }
        }
        moved
    }
}

/// Best-of-N time and the peak heap growth of one run.
pub struct Measurement {
    subject: Subject,
    best: Duration,
    peak_bytes: usize,
    bytes: usize,
    axioms: usize,
}

impl Measurement {
    const RUNS: usize = 5;
    pub const HEADER: &str = "operation  subject                        best ms  axioms/ms     \
                              MiB/s  document MiB  peak heap KiB";

    pub fn take(
        allocator: &PeakAllocator,
        subject: Subject,
        codec: &Codec,
        corpus: &Corpus,
    ) -> Self {
        let input = subject.prepare(codec, corpus);
        let base = allocator.reset_peak();
        subject.execute(codec, &input, corpus);
        let peak_bytes = allocator.peak().saturating_sub(base);
        let best = (0..Self::RUNS)
            .map(|_| {
                let start = Instant::now();
                subject.execute(codec, &input, corpus);
                start.elapsed()
            })
            .min()
            .unwrap_or_default();
        Self {
            subject,
            best,
            peak_bytes,
            bytes: subject.document(corpus).len(),
            axioms: subject.axioms(corpus),
        }
    }
}

impl fmt::Display for Measurement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let seconds = self.best.as_secs_f64();
        let mebibytes = self.bytes as f64 / f64::from(1 << 20);
        write!(
            f,
            "{:<10} {:<28} {:>9.1} {:>10.0} {:>9.1} {:>13.1} {:>14.0}",
            self.subject.operation(),
            self.subject.label(),
            seconds * 1e3,
            self.axioms as f64 / seconds / 1e3,
            mebibytes / seconds,
            mebibytes,
            self.peak_bytes as f64 / 1024.0,
        )
    }
}
