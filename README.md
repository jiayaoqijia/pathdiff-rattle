<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">pathdiff-rattle</h1>

<p align="center">
  <strong>The relative path from one path to another, proved against a definition over components</strong>
  <br />
  The Rust crate <a href="https://github.com/Manishearth/pathdiff/tree/5180ff5b23d9d7eef0a14de13a3d814eb5d8d65c"><code>pathdiff</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20pathdiff%200.2.3-100%2C293%20cases-blue" alt="tested against pathdiff 0.2.3: 100,293 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/Manishearth/pathdiff"><img src="https://img.shields.io/badge/port%20of-pathdiff-dea584?logo=rust&amp;logoColor=white" alt="port of: pathdiff" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved:** all of `diff_paths`, for every pair of paths. **Tested, but not proved:** that the definition it is
> proved against gives the crate's answers. **Missing:** `diff_utf8_paths` of the feature `camino`, and Windows paths.
> The [whole list](#what-is-missing) is below.

`pathdiff` finds the path that leads from one folder to a file or folder, without asking the file system: from
`/srv/app` to `/srv/lib/x`, it is `../lib/x`. Tools use it to print short paths, to write relative links, and to store
paths that still work when a tree is moved. Here it is proved, for every pair of paths, that the answer is the one of a
definition that walks the two lists of components as the crate does, so a `.` in the base, a `..` where the two part, an
absolute path from a relative base and the end of either list are all covered.

```rust
use pathdiff::diff_paths;
use std::path::Path;

let up = diff_paths(Path::new("/srv/lib/x"), Path::new("/srv/app")).unwrap();
println!("{}", up.display());                                                  // ../lib/x
println!("{:?}", diff_paths(Path::new("a/b"), Path::new("../c")));               // None
println!("{}", diff_paths(Path::new("/etc"), Path::new("build")).unwrap().display()); // /etc
```

| Claim | Basis |
|:--|:--|
| `diff_paths` gives exactly the answer of the definition in [`pathdiff/specs`](pathdiff/specs), or `None` exactly when it has none | **Proved**, for every two paths |
| It ends and doesn't panic, whatever the bytes of the paths | **Proved** |
| It gives the same answers as the Rust crate, in 100,293 cases | **Tested** |
| It takes less time than the Rust crate in three of the four cases timed, and 1.4 times as long in the fourth | **Measured**, on one machine |

**Related work.** A search on GitHub found no other port of `pathdiff` to Rattle. The components of a path, and what
pushing one onto a `PathBuf` does, are those that Rattle's standard library proves for its `std::path`.

## Features

- **The crate's answers**, `None` included: for an absolute path from a relative base, and for a `..` in the base where
  the two paths part.
- **Any bytes**: a path is a list of bytes, as on Linux, and need not be UTF-8.
- **No file system**: the answer comes from the two paths alone, so links and missing folders change nothing.
- **The Rust crate's name and result type**, so a program for `pathdiff` needs few changes.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/pathdiff-rattle.git
cd pathdiff-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/pathdiff.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/pathdiff.txt
```

The first build also checks the proofs of Rattle's standard library, which took about 25 minutes on 8 cores. This
library's own proofs take about a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "pathdiff_rattle")
local_path_override(module_name = "pathdiff_rattle", path = "../pathdiff-rattle")
```

Then add `"@pathdiff_rattle//pathdiff"` to the `deps` of your target, beside `"@rattle//library/std"`.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contract of `diff_paths`
says that its answer is that of a definition in [`pathdiff/specs/Diff.antt`](pathdiff/specs/Diff.antt):

```
-- The components of the answer, or none. `started` says whether any is known yet: until then, equal components are
-- passed over. A `.` in the base stands for nothing, and a `..` in it can't be undone.
walk _ [] [] = some []
walk _ [] (_ ∷ bs) = some (ups (suc (length bs)))
walk _ (a ∷ xs) [] = some (a ∷ xs)
walk started (a ∷ xs) (b ∷ bs) =
    cond (not started && list_eq eqb a b) (walk false xs bs)
      (cond (list_eq eqb b [ 46 ]) (put a (walk true xs bs))
        (cond (list_eq eqb b [ 46, 46 ]) none (some (ups (suc (length bs)) ++ a ∷ xs))))

-- The answer. If only the path is absolute, it is the answer as it is; if only the base is, there is none.
answer path base =
    cond (has_root path)
      (cond (has_root base) (rendered (walk false (components path) (components base))) (some path))
      (cond (has_root base) none (rendered (walk false (components path) (components base))))
```

`components` is the definition of Rattle's standard library for Linux: `/` for the root, `.` at the very start, `..`,
and the names between separators, with empty ones and other `.` left out. `rendered` pushes the components onto an
empty path in turn, as `PathBuf::push` does. The code walks two iterators and pushes as it goes, and the proof shows
that what it has pushed, and what the definition still has to do, always make the answer.

```mermaid
flowchart LR
    src["<b>pathdiff/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>pathdiff/specs</b><br/>the walk over components"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>pathdiff/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `diff_paths(path, base)` | `Some(it)` where `it` has exactly the bytes of `answer path base`, and `None` exactly when that is none. It ends, and doesn't panic or overflow |

These theorems are about the definition. They are in [`pathdiff/specs/Laws.antt`](pathdiff/specs/Laws.antt), and a
program that uses the library can cite them:

| Lemma | Says |
|:--|:--|
| `render_append` | Pushing two lists of components is pushing one, then the other |
| `walk_none_left` | Once the path has ended, each component left in the base is a `..` |
| `walk_parted` | Where the two part, the rest of the base turns into `..`, and the rest of the path follows |
| `step_up`, `step_same`, `step_dot` | One step of the walk, as the loop takes it |

[`example`](example) has a function that shows a path from a folder, or whole where there is no way there, and proves
which of the two it gave.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contract.** A proof shows that the code does what they say, not that they say what you
  want. The definition follows the crate's own walk, so the tests are what show that it is the crate's answer.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, its definition of the components of a path among them, and the model of the processor and of Linux.
  Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack or heap left. The
answer is about the text of the paths, as the crate's is: it says nothing of links, and `base.join(answer)` names the
same file as `path` only where no `..` follows a link.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 72 | 44 | 160 |

Rattle's default tactic closes most goals by itself. What it couldn't do alone are the steps of the loop where the
paths part and where the base has a `.`, which are proved by hand from lemmas of one line each.

## Design

**The code walks, and the definition walks the same way.** Both go over the two lists of components together: equal
ones are passed over until the paths part, a `.` in the base adds the component of the path, a `..` in the base ends
with `None`, and once one list ends the other decides the rest.

```mermaid
flowchart LR
    both["next of each"] -- "same, and nothing pushed yet" --> both
    both -- "base has '.'" --> push["push the path's"] --> both
    both -- "base has '..'" --> none["None"]
    both -- "they part" --> part["'..' for the base's rest,<br/>then the path's rest"]
    both -- "path ended" --> ups["'..' for the base's rest"]
    both -- "base ended" --> rest["the path's rest"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class both step
```

**The answer is built where it is found.** The crate collects components in a vector and joins them at the end. Here
they are pushed onto the `PathBuf` at once, which takes no second list and gives the same bytes. The loop's invariant
says that the answer is what the definition does to the path pushed so far.

## API

| Part | Available |
|:--|:--|
| `pathdiff` | `diff_paths(path: &Path, base: &Path) -> Option<PathBuf>` |

### What is missing

- `diff_utf8_paths` and the feature `camino`, since Rattle has no `camino`.
- Windows paths, with their prefixes and `\`: Rattle's `std::path` is that of Linux.

### How it differs

`pathdiff` 0.2.3 takes `P: AsRef<Path>` and `B: AsRef<Path>`. This port takes `&Path` for both, so a call reads
`diff_paths(Path::new(a), Path::new(b))`. Its answers are the crate's in every case tested.

## Use it with an AI model

[`skills/pathdiff-rattle`](skills/pathdiff-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what `diff_paths`
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/pathdiff-rattle
/plugin install pathdiff-rattle@pathdiff-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/pathdiff-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Print each file of this report relative to the folder the user is in, and prove that an absolute path from a
> relative folder is printed whole.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`pathdiff/src`](pathdiff/src) | The code, with its contracts |
| [`pathdiff/specs`](pathdiff/specs) | The definition, and laws for callers |
| [`pathdiff/proofs`](pathdiff/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 100,293 cases, and compares each answer with what the Rust crate 0.2.3 gave, byte by byte.
Among them are

- the 31 cases of the crate's own tests, as they read on Unix, and 6 more about `.`, `..` and the root;
- every pair of 16 short paths, with the root, `.`, `..`, doubled and trailing separators;
- 100,000 random pairs of up to five components each, half of them with a start in common, over names such as `...`,
  `.a`, `a.`, `\`, a byte that is not UTF-8, and the empty name.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>10 planted bugs, and the build refused each of them</b></summary>

| Planted bug | What refused it |
|:--|:--|
| The test for an absolute path asks about the base instead | the contract of `diff_paths`, where the base is absolute |
| An absolute path from a relative base gives `None` | the contract of `diff_paths`, where only the path is absolute |
| When both paths end together, `None` | the contract, at the end of the walk |
| When the path ends first, `.` is pushed in place of `..` | the proof of the walk fails at the bytes `..` |
| When the base ends first, the path's component is dropped | the contract, where the base ends first |
| A `..` in the base where the two part still gives an answer | the contract, which has no answer there |
| One `..` too few where the two part | the contract of `parted` |
| The path's component left out where the two part | the contract of `parted` |
| Each remaining component pushed twice | the invariant of the loop in `rest` |
| `.` pushed in place of each `..` | the invariant of the loop in `ups` |

Two more were refused too, but by a proof that no longer fit the code's shape, so they are not counted here.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `pathdiff` 0.2.3, compiled by rustc 1.97 with LTO. Rattle always
assumes a processor with AVX2, and the last column lets rustc assume it too. Names are drawn from eight such as `src`
and `target`.

| Case | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| Short relative paths, one name in common and one more each | **207 ns** | 358 ns | 308 ns |
| Absolute paths, six names in common and three more each | **742 ns** | 1,305 ns | 801 ns |
| The same absolute path of eight names twice | 536 ns | 621 ns | **380 ns** |
| Relative paths of five names, nothing in common | **357 ns** | 784 ns | 1,312 ns |

These are the best of 75 runs on a shared cloud machine (AMD EPYC 7B12) that others were using at the time, so small
differences mean little. The load average was 60 to 80 on 32 cores, and the Rust columns moved by up to a factor of
two between runs. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Does it look at the file system?

No, as the crate doesn't. The answer depends on the two paths alone, so a link in the base can make it name another
file.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `pathdiff` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contract in `src` and the definition in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //pathdiff:pathdiff.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/pathdiff-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

pathdiff-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The function and its answers follow [`pathdiff`](https://github.com/Manishearth/pathdiff) by Manish Goregaokar and its
contributors, which is adapted from rustc's `path_relative_from` by the Rust Project Developers, and is under the
[MIT](licenses/pathdiff/LICENSE-MIT) or the [Apache 2.0](licenses/pathdiff/LICENSE-APACHE) license. It has no part in
this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
