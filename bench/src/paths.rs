// Copyright 2026 The pathdiff-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `pathdiff`, with which it compares: see README.md.

use pathdiff::diff_paths;
use std::hint::black_box;
use std::path::Path;
use std::time::Instant;

const RUNS: usize = 25;
const COUNT: usize = 10000;

fn report(name: &str, best: u64) {
    let hundredths = best * 100 / COUNT as u64;
    println!("{:<24} {:>9}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

const NAMES: [&str; 8] = ["src", "lib", "target", "release", "deps", "main.rs", "mod.rs", "build"];

// Pairs of paths that share a start of `common` components, then go on with `more` each
fn pairs(absolute: bool, common: usize, more: usize) -> Vec<(String, String)> {
    let mut state: u64 = 20261222;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 33) as usize
    };
    let mut all = Vec::new();
    for _ in 0..COUNT {
        let mut path = String::new();
        if absolute {
            path.push('/');
        }
        for i in 0..common {
            if i > 0 {
                path.push('/');
            }
            path.push_str(NAMES[next() % 8]);
        }
        let mut base = path.clone();
        for _ in 0..more {
            for text in [&mut path, &mut base] {
                if !text.is_empty() && !text.ends_with('/') {
                    text.push('/');
                }
                text.push_str(NAMES[next() % 8]);
            }
        }
        all.push((path, base));
    }
    all
}

fn time(name: &str, data: &[(String, String)]) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for (path, base) in data {
            black_box(diff_paths(Path::new(black_box(path.as_str())), Path::new(black_box(base.as_str()))));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, best);
}

pub fn all() {
    time("short, relative", &pairs(false, 1, 1));
    time("deep, absolute", &pairs(true, 6, 3));
    time("same path", &pairs(true, 8, 0));
    time("nothing shared", &pairs(false, 0, 5));
}
