// Copyright 2026 The pathdiff-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `pathdiff` 0.2.3.
//!
//! A case is a line `PATH BASE : ANSWER`. A path is `x` and then its bytes in hexadecimal, and the answer is such a
//! path, or `-` where the crate gives `None`.

use std::ffi::OsStr;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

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

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut text = String::from("x");
    for b in bytes {
        text.push_str(&format!("{:02x}", b));
    }
    text
}

// Pieces that paths are made of: names that look like the special ones, the special ones, and odd bytes
const PIECES: [&[u8]; 14] = [b"a", b"b", b"ab", b".", b"..", b"...", b".a", b"a.", b"", b"c d", b"\xff", b"\\", b"a:b", b"~"];

fn random_path(random: &mut Random) -> Vec<u8> {
    let mut path = Vec::new();
    if random.below(3) == 0 {
        path.push(b'/');
        if random.below(4) == 0 {
            path.push(b'/');
        }
    }
    let n = random.below(6);
    for i in 0..n {
        if i > 0 {
            for _ in 0..1 + random.below(2) * random.below(2) {
                path.push(b'/');
            }
        }
        path.extend_from_slice(PIECES[random.below(PIECES.len() as u64) as usize]);
    }
    if random.below(4) == 0 {
        path.push(b'/');
    }
    path
}

fn main() {
    let file = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(file).unwrap());
    let mut count = 0u64;
    let mut case = |out: &mut std::io::BufWriter<std::fs::File>, path: &[u8], base: &[u8]| {
        let answer = pathdiff::diff_paths(Path::new(OsStr::from_bytes(path)), Path::new(OsStr::from_bytes(base)));
        let shown = match answer {
            Some(it) => hex(it.as_os_str().as_bytes()),
            None => "-".to_string(),
        };
        writeln!(out, "{} {} : {}", hex(path), hex(base), shown).unwrap();
        count += 1;
    };

    // The crate's own tests, written for Unix
    let own: [(&str, &str); 37] = [
        ("/foo", "/bar"), ("/foo", "bar"), ("foo", "/bar"), ("foo", "bar"), (".", "."), ("../foo", "../foo"),
        ("./foo", "./foo"), ("/foo", "/foo"), ("foo", "foo"), ("../foo/bar/baz", "../foo/bar/baz"),
        ("foo/bar/baz", "foo/bar/baz"), ("foo", "fo"), ("fo", "foo"), ("", ""), ("foo", ""), ("", "foo"),
        ("../foo", "../bar"), ("../foo", "../foo/bar/baz"), ("../foo/bar/baz", "../foo"), ("foo/bar/baz", "foo"),
        ("foo/bar/baz", "foo/bar"), ("foo/bar/baz", "foo/bar/baz/"), ("foo/bar/baz/", "foo"),
        ("foo/bar/baz/", "foo/bar"), ("foo/bar/baz/", "foo/bar/baz"), ("foo/bar/baz/", "foo/bar/baz/"),
        ("foo/bar/baz", "foo/"), ("foo/bar/baz", "foo/bar/"), (".", "foo"), ("foo", "."), ("/foo", "/."),
        ("a/b", "a/../c"), ("a/b", "./a/./c"), ("/", "/"), ("//a", "/a"), ("a", "./"), ("./a/b", "a/./b/c"),
    ];
    for (path, base) in own {
        case(&mut out, path.as_bytes(), base.as_bytes());
    }

    // Every pair of short paths over a few pieces
    let small: [&[u8]; 16] = [b"", b"/", b".", b"..", b"a", b"b", b"./a", b"a/.", b"a/b", b"a/..", b"../a", b"/a", b"/a/b",
        b"a//b/", b"./..", b"a/./b"];
    for path in small {
        for base in small {
            case(&mut out, path, base);
        }
    }

    // Random pairs, half of them with a common start
    let mut random = Random { state: 7 };
    for _ in 0..100_000 {
        let path = random_path(&mut random);
        let base = if random.below(2) == 0 {
            let mut base = path.clone();
            let cut = random.below(base.len() as u64 + 1) as usize;
            base.truncate(cut);
            base.extend_from_slice(&random_path(&mut random));
            base
        } else {
            random_path(&mut random)
        };
        case(&mut out, &path, &base);
    }
    drop(case);
    eprintln!("{} cases", count);
}
