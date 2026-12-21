// Copyright 2026 The crc-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use crc::{Algorithm, Crc, Implementation, NoTable, Table, Width};

#[macro_use]
mod algorithms;
use algorithms::*;

const POOL: usize = 8192;

/// The numbers of the file, and how many comparisons went well or not.
struct Reader {
    data: Vec<u8>,
    at: usize,
    passed: usize,
    failed: usize,
}

impl Reader {
    fn kind(&self) -> u8 {
        if self.at < self.data.len() { self.data[self.at] } else { 0 }
    }

    fn number(&mut self) -> u128 {
        let mut value: u128 = 0;
        while self.data[self.at] != b' ' && self.data[self.at] != b'\n' {
            value = value * 10 + (self.data[self.at] - b'0') as u128;
            self.at += 1;
        }
        self.at += 1;
        value
    }

    fn compare(&mut self, number: u128, given: u128, wanted: u128) {
        if given == wanted {
            self.passed += 1;
        } else {
            self.failed += 1;
            println!("wrong: algorithm {}, before byte {} of the file", number, self.at);
        }
    }
}

trait Word: Width {
    fn wide(self) -> u128;
    fn narrow(value: u128) -> Self;
}

macro_rules! words {
    ($($W:ident)*) => {$(
        impl Word for $W {
            fn wide(self) -> u128 {
                self as u128
            }

            fn narrow(value: u128) -> $W {
                value as $W
            }
        }
    )*};
}

words!(u8 u16 u32 u64 u128);

fn fields<W: Word>(reader: &mut Reader, number: u128, algorithm: &Algorithm<W>) {
    reader.at += 2;
    let given = [
        number,
        algorithm.width as u128,
        algorithm.poly.wide(),
        algorithm.init.wide(),
        algorithm.refin as u128,
        algorithm.refout as u128,
        algorithm.xorout.wide(),
        algorithm.check.wide(),
        algorithm.residue.wide(),
    ];
    for value in given {
        let wanted = reader.number();
        reader.compare(number, value, wanted);
    }
}

fn sums<W: Word, I: Implementation<W>>(reader: &mut Reader, number: u128, crc: &Crc<W, I>, from: usize) {
    reader.at = from;
    while reader.kind() == b'c' {
        reader.at += 2;
        let other = reader.number();
        assert!(other == number);
        let start = reader.number() as usize;
        let len = reader.number() as usize;
        let first = reader.number() as usize;
        let second = reader.number() as usize;
        let initial = W::narrow(reader.number());
        let sum = reader.number();
        let other = reader.number();
        let message = reader.data[start..start + len].to_vec();

        reader.compare(number, crc.checksum(&message).wide(), sum);

        let mut digest = crc.digest();
        digest.update(&message[..first]);
        digest.update(&message[first..]);
        reader.compare(number, digest.finalize().wide(), sum);

        let mut digest = crc.digest_with_initial(initial);
        digest.update(&message[..first]);
        digest.update(&message[first..first + second]);
        let mut copy = digest.clone();
        digest.update(&message[first + second..]);
        reader.compare(number, digest.finalize().wide(), other);
        copy.update(&message[first + second..]);
        reader.compare(number, copy.finalize().wide(), other);
    }
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut reader = Reader { data, at: POOL + 1, passed: 0, failed: 0 };

    // Each algorithm has a function of its own, whose goals the build proves apart.
    macro_rules! run {
        ($W:ident $algorithm:expr, $number:literal) => {{
            fn one(reader: &mut Reader) {
                assert!(reader.kind() == b'a');
                fields::<$W>(reader, $number, &$algorithm);
                let from = reader.at;
                sums(reader, $number, &Crc::<$W, NoTable>::new(&$algorithm), from);
                sums(reader, $number, &Crc::<$W, Table<1>>::new(&$algorithm), from);
                sums(reader, $number, &Crc::<$W, Table<16>>::new(&$algorithm), from);
            }
            one(&mut reader);
        }};
    }
    each_algorithm!(run);
    let whole = reader.at == reader.data.len();

    println!("vector_test: {} passed, {} failed", reader.passed, reader.failed);
    if reader.failed != 0 || !whole {
        std::process::exit(1);
    }
}
