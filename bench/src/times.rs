// Copyright 2026 The pem-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only
use std::hint::black_box;
use std::time::Instant;

fn measure(size: usize, rounds: u64) {
    let mut raw = Vec::new();
    for i in 0..size { raw.push((i % 256) as u8); }
    let tag = "DEMO 1";
    let wire = pem::encode(tag.as_bytes(), &raw).unwrap();
    let mut write = u64::MAX;
    let mut read = u64::MAX;
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(pem::encode(black_box(tag.as_bytes()), black_box(&raw)).unwrap());
        }
        write = write.min(start.elapsed().as_nanos() as u64);
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(pem::parse(black_box(wire.as_slice())).unwrap());
        }
        read = read.min(start.elapsed().as_nanos() as u64);
    }
    println!("{} bytes, {} ns/encode, {} ns/parse", size, write / rounds, read / rounds);
}

pub fn all() {
    measure(48, 20000);
    measure(1024, 2000);
    measure(65536, 40);
}
