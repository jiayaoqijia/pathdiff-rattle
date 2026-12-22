# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `pathdiff`

By Manish Goregaokar and the crate's other authors. Its source says "Copyright 2012-2015 The Rust Project Developers"
and that it is adapted from rustc's `path_relative_from`. It is under the [MIT](licenses/pathdiff/LICENSE-MIT) or the
[Apache 2.0](licenses/pathdiff/LICENSE-APACHE) license.

| Files | Follow |
|:--|:--|
| `pathdiff/src/lib.rt` | `src/lib.rs` of version 0.2.3: the name and type of `diff_paths`, and the order in which it walks the components |
| `pathdiff/specs/Diff.antt` | The same walk, as a definition |
| `tests/oracle/src/main.rs` | The cases of the crate's tests in `src/lib.rs` |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them. The definition of the components of a
path, and the contracts of `Path`, `Components` and `PathBuf`, are its own.
