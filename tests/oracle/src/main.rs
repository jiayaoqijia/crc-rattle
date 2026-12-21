// Copyright 2026 The crc-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `crc` 3.4.0.
//!
//! The file begins with `POOL` random bytes and a line break. Then comes a line for each case, with all numbers in base
//! 10. For each algorithm there is first a line `a NUMBER WIDTH POLY INIT REFIN REFOUT XOROUT CHECK RESIDUE`, with its
//! place in `algorithms.rs` and its fields. Lines `c NUMBER FROM LENGTH FIRST SECOND INITIAL CRC OTHER` follow:
//!
//! - the message is LENGTH bytes of the pool, from FROM on
//! - CRC is its `checksum`
//! - OTHER is what a digest gives that starts with INITIAL and takes the first FIRST bytes, then SECOND, then the rest

use crc::{Crc, NoTable, Table};
use std::io::Write;

#[macro_use]
#[path = "../../vector_test/src/algorithms.rs"]
mod algorithms;
use algorithms::*;

const POOL: usize = 8192;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = Random { state: 20261221 };
    let pool: Vec<u8> = (0..POOL).map(|_| random.next() as u8).collect();
    out.write_all(&pool).unwrap();
    out.write_all(b"\n").unwrap();

    let mut lengths: Vec<usize> = (0..=70).collect();
    lengths.extend([96, 127, 128, 129, 255, 256, 257, 1000, 4096]);
    let mut cases = 0;

    macro_rules! run {
        ($W:ident $algorithm:expr, $number:literal) => {{
            let it = &$algorithm;
            writeln!(
                out,
                "a {} {} {} {} {} {} {} {} {}",
                $number, it.width, it.poly, it.init, it.refin as u8, it.refout as u8, it.xorout, it.check, it.residue
            )
            .unwrap();
            let none = Crc::<$W, NoTable>::new(it);
            let one = Crc::<$W, Table<1>>::new(it);
            let sixteen = Crc::<$W, Table<16>>::new(it);
            for case in 0..lengths.len() + 40 {
                let len = if case < lengths.len() { lengths[case] } else { random.below(400) };
                let from = random.below(POOL - len + 1);
                let first = random.below(len + 1);
                let second = random.below(len - first + 1);
                // Sometimes a start with bits above the width
                let initial = ((random.next() as u128) << 64 | random.next() as u128) as $W;
                let message = &pool[from..from + len];
                let sum = none.checksum(message);
                assert!(sum == one.checksum(message) && sum == sixteen.checksum(message));
                macro_rules! pieces {
                    ($crc:expr) => {{
                        let mut digest = $crc.digest_with_initial(initial);
                        digest.update(&message[..first]);
                        digest.update(&message[first..first + second]);
                        digest.update(&message[first + second..]);
                        digest.finalize()
                    }};
                }
                let other = pieces!(none);
                assert!(other == pieces!(one) && other == pieces!(sixteen));
                writeln!(out, "c {} {from} {len} {first} {second} {initial} {sum} {other}", $number).unwrap();
                cases += 1;
            }
        }};
    }
    each_algorithm!(run);
    println!("oracle: {cases} messages");
}
