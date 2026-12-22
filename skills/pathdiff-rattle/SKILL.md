---
name: pathdiff-rattle
description: "Use pathdiff-rattle, the Rust crate `pathdiff` proved in Rattle. Use when Rattle code (.rt files) needs the relative path from one path or folder to another, prints paths relative to a folder, writes relative links, when porting Rust code that calls `pathdiff::diff_paths`, or when a proof has to say what such a path is."
license: GPL-3.0-only
---

# pathdiff-rattle

`diff_paths(path, base)`: the path that leads from `base` to `path`, worked out from the two texts alone, with the
answers of the Rust crate `pathdiff` 0.2.3. The contract is proved, so your own proofs can build on it.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `pathdiff-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/pathdiff-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "pathdiff_rattle")
   local_path_override(module_name = "pathdiff_rattle", path = "../pathdiff-rattle")
   ```

3. Add `"@pathdiff_rattle//pathdiff"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use pathdiff::diff_paths;
use std::path::Path;

let up = diff_paths(Path::new("/srv/lib/x"), Path::new("/srv/app"));   // Some("../lib/x")
let same = diff_paths(Path::new("a/b"), Path::new("a/b/"));             // Some("")
let whole = diff_paths(Path::new("/etc"), Path::new("build"));          // Some("/etc")
let none = diff_paths(Path::new("a/b"), Path::new("../c"));             // None
```

- **It takes `&Path` for both**, where the crate takes anything that is `AsRef<Path>`. Write `Path::new(text)`.
- **`None`** comes in two cases only: `base` is absolute and `path` is not, or `base` has a `..` where the two part.
- **No file system.** Links are not followed, so a `..` after a link in `base` can lead elsewhere on disk.
- There is no `diff_utf8_paths` and no Windows path. The README has the list.

## Prove with it

`Rattle.pathdiff.specs` has the definitions. A proof sees a path as its bytes, a `Text`, and

| Word | Meaning |
|:--|:--|
| `answer path base` | `some` of the bytes of the answer, or `none` |
| `walk started xs bs` | The components of the answer, from the lists of components of the two |
| `render built cs` | The path that `PathBuf::push` makes when it pushes each of `cs` onto `built` |
| `ups n` | `n` times `..` |

| After | The fact is |
|:--|:--|
| `diff_paths(path, base)` | `Some it ↦ answer path.bytes.now base.bytes.now ≡ some it.bytes`, `None ↦ answer … ≡ none` |

To use it, split on `diff_paths`'s result and on `has_root` of the two paths, as `answer` does. `components` and
`has_root` come from `Rattle.std.specs.System.Path.Parts`. [`example/src/main.rt`](../../example/src/main.rt) proves a
function that falls back to the whole path, and its default tactic needs no lemma.

`Rattle.pathdiff.specs.Laws` has lemmas to cite: `render_append` (pushing two lists is pushing one, then the other),
`walk_none_left` (once the path ends, the base's rest is `..`), and `walk_parted`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
