//     open-dis-rust - Rust implementation of the IEEE 1278.1-2012 Distributed Interactive
//                     Simulation (DIS) application protocol
//     Copyright (C) 2026 MicroTeapot
//
//     Licensed under the BSD 2-Clause License

//! The memory a decode asks for must not grow with the count fields of malformed
//! input. Lists are read into vectors sized from their count fields, so a count
//! of 2^32 - 1 in a PDU of a few octets would ask for gigabytes, and an
//! allocation the system refuses aborts the receiver. The counts are checked
//! against the most a PDU can hold before any list is read, which keeps every
//! decode within a fixed amount of memory.
//!
//! This file must contain only this test: its allocator counts every allocation
//! in the process.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod support;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use open_dis_rust::prelude::*;
use support::{extremes, hex, seeds, set_length};

/// The most memory one decode may hold at once. A list holds at most
/// `MAX_PDU_SIZE_OCTETS` elements; in 1.0.0 the most a decode holds is 320 KiB,
/// a list of 8192 elements of 40 octets in an Aggregate State PDU.
const BOUND: usize = 1024 * 1024;

/// Bytes allocated now, the most allocated at once since the last reset, and
/// the largest single request since the last reset
static CURRENT: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static LARGEST: AtomicUsize = AtomicUsize::new(0);

fn allocated(size: usize) {
    LARGEST.fetch_max(size, Ordering::Relaxed);
    let now = CURRENT
        .fetch_add(size, Ordering::Relaxed)
        .saturating_add(size);
    PEAK.fetch_max(now, Ordering::Relaxed);
}

fn freed(size: usize) {
    CURRENT.fetch_sub(size, Ordering::Relaxed);
}

/// The system allocator, counting what it hands out
struct Counting;

// SAFETY: every call is passed on unchanged to the system allocator, which
// upholds the `GlobalAlloc` contract; the counters do not allocate.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        allocated(layout.size());
        // SAFETY: same layout as the caller's, which meets `alloc`'s contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        allocated(layout.size());
        // SAFETY: as for `alloc`.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        freed(layout.size());
        // SAFETY: `ptr` was allocated by `System` with this layout.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        freed(layout.size());
        allocated(new_size);
        // SAFETY: `ptr` was allocated by `System` with this layout, and the
        // caller meets `realloc`'s contract for `new_size`.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// Decodes one PDU and returns the most memory the decode held at once, above
/// what was allocated before it, and its largest single request
fn decode_memory(bytes: &[u8]) -> (usize, usize) {
    let before = CURRENT.load(Ordering::Relaxed);
    PEAK.store(before, Ordering::Relaxed);
    LARGEST.store(0, Ordering::Relaxed);
    let result = AnyPdu::deserialize(&mut &bytes[..]);
    let peak = PEAK.load(Ordering::Relaxed).saturating_sub(before);
    let largest = LARGEST.load(Ordering::Relaxed);
    drop(result);
    (peak, largest)
}

/// The worst input seen so far
#[derive(Default)]
struct Worst {
    bytes: usize,
    input: String,
}

impl Worst {
    fn update(&mut self, bytes: usize, describe: impl FnOnce() -> String) {
        if bytes > self.bytes {
            self.bytes = bytes;
            self.input = describe();
        }
    }
}

/// Every count and length field of every seed set to its largest value, to
/// the top bit alone and to the counts around the crate's limit, in the PDU as
/// it is and in the PDU followed by zeros up to the largest PDU, so that the
/// lists are actually read.
#[test]
fn decoding_memory_is_bounded_regardless_of_the_counts() {
    let mut peak = Worst::default();
    let mut largest = Worst::default();
    let mut tried = 0_usize;
    for seed in seeds() {
        for padded in [false, true] {
            let mut base = seed.bytes.clone();
            if padded {
                base.resize(MAX_PDU_SIZE_OCTETS, 0);
                set_length(&mut base, MAX_PDU_SIZE_OCTETS);
            }
            for width in [1, 2, 4] {
                for offset in PDU_HEADER_SIZE..=seed.bytes.len().saturating_sub(width) {
                    for value in extremes(width) {
                        let mut bytes = base.clone();
                        bytes[offset..offset + width].copy_from_slice(&value);
                        let (held, request) = decode_memory(&bytes);
                        tried += 1;
                        let describe = || {
                            format!(
                                "{}{}, {} at octet {offset}",
                                seed.name,
                                if padded { ", padded" } else { "" },
                                hex(&value)
                            )
                        };
                        peak.update(held, describe);
                        largest.update(request, describe);
                    }
                }
            }
        }
    }
    eprintln!(
        "{tried} inputs; most held at once: {} octets ({}); largest request: {} octets ({})",
        peak.bytes, peak.input, largest.bytes, largest.input
    );
    assert!(tried > 0);
    assert!(
        peak.bytes <= BOUND,
        "a decode held {} octets at once: {}",
        peak.bytes,
        peak.input
    );
}
