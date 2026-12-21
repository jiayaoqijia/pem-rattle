// Copyright 2026 The pem-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use std::io::{BufWriter, Write};

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        const HEX: &[u8] = b"0123456789abcdef";
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 15) as usize] as char);
    }
    s
}

fn main() {
    let file = std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap();
    let mut out = BufWriter::new(file);
    let mut seed = 19_u32;
    for tag in ["A", "0", "A-B C", "DEMO", "EXAMPLE 42", "TEST-123", "0 Z-0", "ARCHIVE RECORD"] {
        for size in (1..=512).chain([1023, 1024, 1025, 4095, 4096, 4097, 65536]) {
            let raw: Vec<u8> = (0..size).map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 24) as u8
            }).collect();
            let wire = pem::encode(&pem::Pem::new(tag, raw.clone()));
            let parsed = pem::parse(wire.as_bytes()).unwrap();
            assert_eq!(parsed.tag(), tag);
            assert_eq!(parsed.contents(), raw);
            writeln!(out, "{tag}\t{}\t{}", hex(&raw), hex(wire.as_bytes())).unwrap();
        }
    }
    out.flush().unwrap();
}
