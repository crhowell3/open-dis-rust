//     open-dis-rust - Rust implementation of the IEEE 1278.1-2012 Distributed Interactive
//                     Simulation (DIS) application protocol
//     Copyright (C) 2026 MicroTeapot
//
//     Licensed under the BSD 2-Clause License

//! Malformed input through the public API: valid PDUs of every type, changed in
//! every way a network or a faulty sender can change them, must decode or fail
//! with an error, never panic. Anything that decodes must re-encode without
//! panicking, and a datagram must always be read to its end.
//!
//! The default run takes a few seconds. The long run tries many more random
//! changes: `cargo test --release --test malformed_input -- --ignored`.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod support;

use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};

use open_dis_rust::prelude::*;
use support::{LENGTH, Rng, Seed, extremes, hex, seeds, set_length};

/// Random changes per seed in the default run and in the long run
const RANDOM_CHANGES: usize = 300;
const RANDOM_CHANGES_LONG: usize = 50_000;

fn panic_message(payload: &Box<dyn Any + Send>) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(ToString::to_string))
        .unwrap_or_else(|| "panic without a message".to_string())
}

/// Decodes one PDU and re-encodes it if it decodes. Returns the panic's
/// message if either panics.
fn decode(bytes: &[u8]) -> Option<String> {
    catch_unwind(AssertUnwindSafe(|| {
        if let Ok(mut pdu) = AnyPdu::deserialize(&mut &bytes[..]) {
            let _ = pdu.to_bytes();
        }
    }))
    .err()
    .map(|payload| panic_message(&payload))
}

/// Decodes every PDU of a datagram and re-encodes the ones that decode.
/// Each PDU takes at least a header, so the datagram must be read in at most
/// that many items.
fn decode_all(bytes: &[u8]) -> Option<String> {
    let most = bytes.len() / PDU_HEADER_SIZE + 1;
    catch_unwind(AssertUnwindSafe(|| {
        let mut items = 0;
        for result in AnyPdu::deserialize_all(bytes).take(most + 1) {
            items += 1;
            if let Ok(mut pdu) = result {
                let _ = pdu.to_bytes();
            }
        }
        assert!(
            items <= most,
            "a {}-octet datagram gave more than {most} items",
            bytes.len()
        );
    }))
    .err()
    .map(|payload| panic_message(&payload))
}

/// The inputs that panicked, reported together at the end of a test
#[derive(Default)]
struct Panics {
    tried: usize,
    found: Vec<String>,
}

impl Panics {
    fn check(&mut self, seed: &Seed, change: &str, bytes: &[u8], panic: Option<String>) {
        self.tried += 1;
        if let Some(message) = panic {
            self.found.push(format!(
                "{}, {change}: {message}\n    {}",
                seed.name,
                hex(bytes)
            ));
        }
    }

    fn assert_none(self) {
        eprintln!("{} inputs, {} panicked", self.tried, self.found.len());
        assert!(
            self.found.is_empty(),
            "{} of {} inputs panicked; the first 10:\n{}",
            self.found.len(),
            self.tried,
            self.found
                .iter()
                .take(10)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
        assert!(self.tried > 0, "nothing was tried");
    }
}

#[test]
fn every_pdu_type_has_a_seed() {
    let seeds = seeds();
    for pdu_type in support::defined_pdu_types() {
        assert!(
            seeds.iter().any(|seed| seed.bytes[2] == pdu_type),
            "no seed for PDU type {pdu_type}"
        );
    }
}

#[test]
fn every_seed_decodes_and_encodes_to_the_same_octets() {
    for seed in seeds() {
        let mut buf = seed.bytes.as_slice();
        let mut pdu =
            AnyPdu::deserialize(&mut buf).unwrap_or_else(|e| panic!("{}: {e}", seed.name));
        assert!(buf.is_empty(), "{}: octets left over", seed.name);
        assert_eq!(pdu.to_bytes().unwrap(), seed.bytes, "{}", seed.name);
    }
}

/// Every field width at every offset, header included, set to zero, to its
/// largest value, to its top bit alone and to the counts around the crate's
/// 8192-element limit. Every count and length field of every seed goes through
/// these values.
#[test]
fn fields_at_their_extremes_never_panic() {
    let mut panics = Panics::default();
    for seed in seeds() {
        for width in [1, 2, 4] {
            for offset in 0..=seed.bytes.len().saturating_sub(width) {
                for value in extremes(width) {
                    let mut bytes = seed.bytes.clone();
                    bytes[offset..offset + width].copy_from_slice(&value);
                    let change = format!("{} at octet {offset}", hex(&value));
                    panics.check(&seed, &change, &bytes, decode(&bytes));
                }
            }
        }
    }
    panics.assert_none();
}

/// Every prefix of every seed, with the length field left as it was (the
/// datagram is shorter than the PDU says) and set to the prefix's length (the
/// fields end early).
#[test]
fn truncated_pdus_never_panic() {
    let mut panics = Panics::default();
    for seed in seeds() {
        for cut in 0..seed.bytes.len() {
            let mut bytes = seed.bytes[..cut].to_vec();
            let change = format!("cut to {cut} octets");
            panics.check(&seed, &change, &bytes, decode(&bytes));
            if cut >= LENGTH.end {
                set_length(&mut bytes, cut);
                let change = format!("cut to {cut} octets, length field {cut}");
                panics.check(&seed, &change, &bytes, decode(&bytes));
            }
        }
    }
    panics.assert_none();
}

/// One random change: octets overwritten, octets inserted or removed (with the
/// length field updated or not), or a random length field.
fn change(rng: &mut Rng, seed: &[u8]) -> Vec<u8> {
    let mut bytes = seed.to_vec();
    let follow_length = rng.below(2) == 0;
    match rng.below(4) {
        0 => {
            for _ in 0..=rng.below(4) {
                let at = rng.below(bytes.len());
                bytes[at] = rng.octet();
            }
        }
        1 => {
            let at = rng.below(bytes.len() + 1);
            let extra: Vec<u8> = (0..=rng.below(32)).map(|_| rng.octet()).collect();
            bytes.splice(at..at, extra);
        }
        2 => {
            let at = rng.below(bytes.len());
            let end = (at + 1 + rng.below(32)).min(bytes.len());
            bytes.drain(at..end);
        }
        _ => {
            let length = rng.below(usize::from(u16::MAX) + 1);
            set_length(&mut bytes, length);
            return bytes;
        }
    }
    if follow_length {
        let length = bytes.len();
        set_length(&mut bytes, length);
    }
    bytes
}

fn random_changes_never_panic(per_seed: usize) {
    let mut panics = Panics::default();
    let mut rng = Rng::new(0x9E37_79B9_7F4A_7C15);
    for seed in seeds() {
        for _ in 0..per_seed {
            let bytes = change(&mut rng, &seed.bytes);
            panics.check(&seed, "random change", &bytes, decode(&bytes));
        }
    }
    panics.assert_none();
}

#[test]
fn random_changes_never_panic_quick() {
    random_changes_never_panic(RANDOM_CHANGES);
}

#[test]
#[ignore = "long run: cargo test --release --test malformed_input -- --ignored"]
fn random_changes_never_panic_long() {
    random_changes_never_panic(RANDOM_CHANGES_LONG);
}

fn bundles_never_panic(rounds: usize) {
    let seeds = seeds();
    let mut panics = Panics::default();
    let mut rng = Rng::new(0x2545_F491_4F6C_DD1D);
    for _ in 0..rounds {
        let mut datagram = Vec::new();
        for _ in 0..=rng.below(6) {
            let seed = &seeds[rng.below(seeds.len())];
            match rng.below(3) {
                0 => datagram.extend(&seed.bytes),
                1 => datagram.extend(change(&mut rng, &seed.bytes)),
                _ => datagram.extend((0..rng.below(64)).map(|_| rng.octet())),
            }
        }
        let first = &seeds[0];
        panics.check(first, "bundle", &datagram, decode_all(&datagram));
    }
    panics.assert_none();
}

/// Datagrams of PDUs, changed PDUs and garbage, as a sender that bundles PDUs,
/// or a damaged datagram, would deliver them.
#[test]
fn bundles_with_garbage_never_panic_and_always_end() {
    // All the seeds in one datagram decode, in order.
    let seeds = seeds();
    let datagram: Vec<u8> = seeds.iter().flat_map(|seed| seed.bytes.clone()).collect();
    let decoded: Vec<_> = AnyPdu::deserialize_all(&datagram).collect();
    assert_eq!(decoded.len(), seeds.len());
    for (result, seed) in decoded.iter().zip(&seeds) {
        assert!(result.is_ok(), "{}: {result:?}", seed.name);
    }

    bundles_never_panic(RANDOM_CHANGES * 10);
}

#[test]
#[ignore = "long run: cargo test --release --test malformed_input -- --ignored"]
fn bundles_with_garbage_never_panic_long() {
    bundles_never_panic(RANDOM_CHANGES_LONG * 10);
}
