// Copyright 2026 The pathdiff-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, works out each case with the proved library, and
// compares the answers. The first lines of tests/oracle say how to read a case.

use std::ffi::OsStr;
use std::path::Path;

fn hex(bytes: &[u8]) -> String {
    let mut text = String::from("x");
    for b in bytes {
        text.push_str(&format!("{:02x}", b));
    }
    text
}

fn unhex(token: &[u8]) -> Vec<u8> {
    let value = |c: u8| if c <= b'9' { c - b'0' } else { c - b'a' + 10 };
    let mut bytes = Vec::new();
    let mut i = 1;
    while i + 1 < token.len() {
        bytes.push(value(token[i]) * 16 + value(token[i + 1]));
        i += 2;
    }
    bytes
}

fn main() {
    let file = match std::env::args().nth(1) {
        Some(file) => file,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&file) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", file);
            std::process::exit(2);
        }
    };
    let mut passed = 0;
    let mut failed = 0;
    for line in data.split(|&b| b == b'\n') {
        if line.is_empty() {
            continue;
        }
        let tokens: Vec<&[u8]> = line.split(|&b| b == b' ').collect();
        let path = unhex(tokens[0]);
        let base = unhex(tokens[1]);
        let got = match pathdiff::diff_paths(Path::new(OsStr::from_bytes(&path)), Path::new(OsStr::from_bytes(&base))) {
            Some(it) => hex(it.as_os_str().as_bytes()),
            None => "-".to_string(),
        };
        if got.as_bytes() == tokens[3] {
            passed += 1;
        } else {
            failed += 1;
            if failed <= 20 {
                println!("wrong: {} gives {}", String::from_utf8_lossy(line), got);
            }
        }
    }
    println!("{} cases agree with the crate, {} differ", passed, failed);
    if failed > 0 {
        std::process::exit(1);
    }
}
