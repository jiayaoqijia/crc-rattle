// Copyright 2026 The crc-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times checksums. This file also compiles against the Rust crate `crc`, with which it compares: see README.md.

use crc::{
    Crc, NoTable, Table, CRC_16_IBM_SDLC, CRC_16_XMODEM, CRC_32_BZIP2, CRC_32_ISCSI, CRC_64_ECMA_182, CRC_64_XZ,
    CRC_82_DARC, CRC_8_BLUETOOTH, CRC_8_SMBUS,
};
use std::hint::black_box;
use std::time::Instant;

fn bytes(len: usize) -> Vec<u8> {
    let mut data: Vec<u8> = Vec::new();
    let mut state: u64 = 20261221;
    for _ in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        data.push((state >> 56) as u8);
    }
    data
}

// The best of 7 runs, in picoseconds for each round.
macro_rules! best {
    ($rounds:expr, $work:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..7 {
            let start = Instant::now();
            for _ in 0..rounds {
                black_box($work);
            }
            let nanos = start.elapsed().as_nanos() as u64;
            if nanos < best {
                best = nanos;
            }
        }
        best * 1000 / rounds
    }};
}

fn speed(name: &str, len: usize, picos: u64) {
    let speed = len as u64 * 100_000 / picos;
    println!("{:<28} {:>7}.{} ns {:>4}.{:02} GB/s", name, picos / 1000, picos % 1000 / 100, speed / 100, speed % 100);
}

macro_rules! algorithm {
    ($name:literal, $W:ident, $algorithm:ident, $data:expr) => {{
        let data: &Vec<u8> = $data;
        let none = Crc::<$W, NoTable>::new(&$algorithm);
        let one = Crc::<$W, Table<1>>::new(&$algorithm);
        let sixteen = Crc::<$W, Table<16>>::new(&$algorithm);
        println!("{}, 16 KiB", $name);
        speed("  NoTable", data.len(), best!(200, none.checksum(black_box(data))));
        speed("  Table<1>", data.len(), best!(1000, one.checksum(black_box(data))));
        speed("  Table<16>", data.len(), best!(5000, sixteen.checksum(black_box(data))));
    }};
}

pub fn all() {
    let data = bytes(16384);
    algorithm!("CRC-8/SMBUS", u8, CRC_8_SMBUS, &data);
    algorithm!("CRC-8/BLUETOOTH", u8, CRC_8_BLUETOOTH, &data);
    algorithm!("CRC-16/XMODEM", u16, CRC_16_XMODEM, &data);
    algorithm!("CRC-16/IBM-SDLC", u16, CRC_16_IBM_SDLC, &data);
    algorithm!("CRC-32/BZIP2", u32, CRC_32_BZIP2, &data);
    algorithm!("CRC-32/ISCSI", u32, CRC_32_ISCSI, &data);
    algorithm!("CRC-64/ECMA-182", u64, CRC_64_ECMA_182, &data);
    algorithm!("CRC-64/XZ", u64, CRC_64_XZ, &data);
    algorithm!("CRC-82/DARC", u128, CRC_82_DARC, &data);

    println!("CRC-32/ISCSI, short messages");
    let one = Crc::<u32>::new(&CRC_32_ISCSI);
    let sixteen = Crc::<u32, Table<16>>::new(&CRC_32_ISCSI);
    let (short, longer) = (bytes(8), bytes(64));
    speed("  Table<1>, 8 bytes", 8, best!(10_000_000, one.checksum(black_box(&short))));
    speed("  Table<16>, 8 bytes", 8, best!(10_000_000, sixteen.checksum(black_box(&short))));
    speed("  Table<1>, 64 bytes", 64, best!(2_000_000, one.checksum(black_box(&longer))));
    speed("  Table<16>, 64 bytes", 64, best!(5_000_000, sixteen.checksum(black_box(&longer))));

    println!("Making a Crc for CRC-32/ISCSI");
    let picos = best!(20_000, Crc::<u32>::new(black_box(&CRC_32_ISCSI)));
    println!("  {:<26} {:>7}.{} ns", "Table<1>", picos / 1000, picos % 1000 / 100);
    let picos = best!(5_000, Crc::<u32, Table<16>>::new(black_box(&CRC_32_ISCSI)));
    println!("  {:<26} {:>7}.{} ns", "Table<16>", picos / 1000, picos % 1000 / 100);
}
