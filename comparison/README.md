# Compare file search results

`paths.txt` holds 234 paths and `queries.tsv` holds 39 queries with the file
each one is looking for. Both were committed before the first engine run.
The author knew how lipan-match scores, so treat the queries as a fixed
sample, not as a blind study.

## Paths

The list contains every file in ripgrep 14.1.1, in repository order,
followed by accented and other non-ASCII names from eight more projects
and one published crate.

| Source | Revision | License |
|---|---|---|
| [BurntSushi/ripgrep](https://github.com/BurntSushi/ripgrep) | `4649aa9700619f94cf9c66876e9549d83420e16c` | MIT or Unlicense |
| [icy_sixel](https://crates.io/crates/icy_sixel/0.5.1) | 0.5.1 | MIT or Apache-2.0 |
| [gohugoio/hugo](https://github.com/gohugoio/hugo) | `19ff9e7099a63b27e8a8c1c8c5a40311f0d44220` | Apache-2.0 |
| [vitejs/vite](https://github.com/vitejs/vite) | `e911e790d353f6849e5861cdea657f1ced694362` | MIT |
| [electron/electron](https://github.com/electron/electron) | `54b8578b4db6f629df14f2ee884235863ef710c8` | MIT |
| [golang/go](https://github.com/golang/go) | `01ca1818d219ff6f997ece77841609dd862382e8` | BSD-3-Clause |
| [microsoft/vscode](https://github.com/microsoft/vscode) | `1c91914aed890a383db08033967cda600038c34a` | MIT |
| [denoland/deno](https://github.com/denoland/deno) | `f7ed32e436c92e322f973cd8152ea5f64ef8a39a` | MIT |
| [symfony/symfony](https://github.com/symfony/symfony) | `b0e729f0ed41b633d07346ae786bce76aa05f87c` | MIT |
| [dotnet/runtime](https://github.com/dotnet/runtime) | `0b981f3d0cc7e3a4a1a000487836a091120b8755` | MIT |

Only path names are included, never file contents. The last line is not an
upstream path. It repeats Hugo's `les-misérables.webp` with a separate
combining accent, the form some macOS tools produce.

## Queries

Each line of `queries.tsv` has a kind, a query and one or more wanted
results, separated by tabs. Brackets mark the characters a reader would
expect to see highlighted. A second entry is either another file that
answers the query or another reasonable highlight of the same file.

## Rules

- Both engines get prepared fields, smart case, accent folding and fuzzy
  terms split on spaces. nucleo-matcher uses its `match_paths` settings.
  lipan-match runs once with its defaults and once with typo tolerance.
- Rows sort by score. Equal scores keep the order of `paths.txt`.
- A query is a miss when no wanted path is returned.
- Every highlight on every returned row must spell the query after folding
  case and accents, allowing one edit when typo tolerance is on. The first
  wanted path is also compared with the brackets. A combining accent may
  be highlighted or not.

## Run it

```sh
cargo run --release --locked > results.md
cargo run --release --locked -- --time
```

[results.md](results.md) has the position of each wanted file and the top
three rows with highlights. It is the same on every machine. The second
command prints how long each query takes with the same fields. It times
compiling the query, scoring all 234 paths and sorting, but not
highlighting. The engines take turns for 31 rounds of ten passes in each of
five processes, and the table shows the median of the five process medians.
[timings.md](timings.md) records one run.

## Typing with typo tolerance

The [typos example](examples/typos.rs) places the 234 paths under 36
different repository prefixes. It types seven queries one character at a
time into a warm `SearchIndex`. Each time is the median of 31 complete
sequences for that query, including query compilation, scoring and sorting.

```sh
cargo run --release --locked --example typos
cargo run --release --locked --example typos -- --dump > /tmp/typos.tsv
```

The second command checks every prefix against a raw rescan and writes
the query, source index, score and original highlight offsets in rank order.
For an optimization, save this output before and after the change and use
`cmp` to check that both builds return identical results.

## Typing across six repositories

[diverse.py](diverse.py) reads the Git trees of Deno, Go, Hugo, ripgrep,
Vite and VS Code at the [revisions above](#paths). It prefixes every file
with its repository name, sorts the paths and checks the SHA-256 digest
before writing them. The 59,553 paths contain 39,758 distinct filenames.
The script needs Python 3 and access to the public GitHub API. It fetches
only tree metadata. Save the list once and reuse it across builds.

```sh
cargo build --release --locked --example typos
python3 diverse.py > target/diverse.txt
target/release/examples/typos --stdin < target/diverse.txt
target/release/examples/typos --stdin --defaults < target/diverse.txt
target/release/examples/typos --stdin --dump < target/diverse.txt > target/ranked.tsv
```

With `--stdin`, the example accepts one UTF-8 path per line and adds five
typing sequences to the original seven. These cover a Go filename, a
package manifest, a multi-term Vite search, a TypeScript filename and
Japanese text. Use `--defaults` to disable typo tolerance. Both modes
support `--dump`. Timings exclude loading paths, index construction and
verification. The original comparison and CI require no corpus download.

To reproduce the CPU profile on Linux, choose an available core and run

```sh
perf record -o target/typing.data -e cpu-clock:u -F 997 -- \
    taskset -c 2 target/release/examples/typos --stdin < target/diverse.txt
perf report -i target/typing.data --stdio
```
