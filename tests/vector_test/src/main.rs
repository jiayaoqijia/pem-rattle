// Copyright 2026 The pem-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

fn nibble(b: u8) -> u8 {
    if b <= b'9' { b - b'0' } else { b - b'a' + 10 }
}

fn unhex(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len() / 2);
    for i in 0..b.len() / 2 { out.push(16 * nibble(b[i * 2]) + nibble(b[i * 2 + 1])); }
    out
}

fn main() {
    for tag in ["", " demo", "DEMO ", "-A", "A-", "A B  C", "A--B", "A- B", "A -B",
                "a", "a1", "A_B", "A\r", "A\n", "A\0", "ü", "0!", " A"] {
        assert!(pem::encode(tag.as_bytes(), b"x").is_none());
    }
    assert!(pem::encode(b"A", b"").is_none());
    for wire in [
        "",
        "-----BEGIN A-----\r\n-----END A-----\r\n",
        "-----BEGIN A-----\r\n\r\n-----END A-----\r\n",
        "-----BEGIN A-----\r\nQQ==\r\n-----END B-----\r\n",
        "-----BEGIN a-----\r\nQQ==\r\n-----END a-----\r\n",
        "-----BEGIN A-----\r\nQR==\r\n-----END A-----\r\n",
        "-----BEGIN A-----\r\nQQ\r\n-----END A-----\r\n",
        "-----BEGIN A-----\r\nQQ==\r\n-----END A-----",
        "-----BEGIN A-----\nQQ==\n-----END A-----\n",
        "-----BEGIN A-----\r\nQUJD\r\nQUJD\r\n-----END A-----\r\n",
        "-----BEGIN A-----\r\nQQ==\r\n-----END A-----\r\nmore",
        "more-----BEGIN A-----\r\nQQ==\r\n-----END A-----\r\n",
    ] {
        assert!(pem::parse(wire.as_bytes()).is_none());
    }
    let sample = pem::encode(b"DEMO 1", &[90; 145]).unwrap();
    for i in 0..sample.len() {
        let mut damaged = sample.clone();
        damaged[i] = 255;
        assert!(pem::parse(&damaged).is_none());
        assert!(pem::parse(&sample[..i]).is_none());
    }
    let mut pair = sample.clone();
    pair.extend_from_slice(&sample);
    assert!(pem::parse(&pair).is_none());

    let mut passed = 0;
    let path = std::env::args().nth(1).unwrap();
    for row in std::fs::read_to_string(&path).unwrap().lines() {
        let v: Vec<&str> = row.split('\t').collect();
        assert!(v.len() == 3);
        let tag = v[0].as_bytes();
        let raw = unhex(v[1]);
        let wire = unhex(v[2]);
        let p = pem::parse(&wire).unwrap();
        assert!(p.tag() == tag);
        assert!(p.contents() == raw.as_slice());
        assert!(pem::encode(tag, &raw).unwrap() == wire);
        assert!(p.into_contents() == raw);
        passed += 1;
    }
    assert!(passed == 4152);
    println!("vector_test: {} passed, 0 failed", passed);
}
