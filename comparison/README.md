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

## Matchers and rules

All seven matchers search complete paths. The queries are lowercase or
caseless. Spaces separate required fuzzy terms. For single-term APIs the
adapter sums the scores and unions the highlights. A missing term rules
out the path. Each matcher applies its own Unicode and case rules.

| Matcher | Configuration |
|---|---|
| lipan-match (this checkout) | Fuzzy search on `PreparedText`, with and without typo tolerance |
| [nucleo-matcher 0.3.1](https://docs.rs/nucleo-matcher/0.3.1/nucleo_matcher/) | `match_paths`, smart case and normalization, prepared UTF-32 fields |
| [fuzzy-matcher 0.3.7](https://docs.rs/fuzzy-matcher/0.3.7/fuzzy_matcher/) | `SkimMatcherV2` with smart case |
| [frizbee 0.13.0](https://docs.rs/frizbee/0.13.0/frizbee/) | `match_list`, smart case and Unicode, with zero or one allowed typo |
| [sublime_fuzzy 0.7.0](https://docs.rs/sublime_fuzzy/0.7.0/sublime_fuzzy/) | `best_match` with its default scoring |
| [fzf 0.76.0](https://pkg.go.dev/github.com/junegunn/fzf@v0.76.0/src/algo) | Go `FuzzyMatchV2`, path scoring, case insensitive, normalization for unaccented terms, shared slab |
| [fzy 1.1](https://github.com/jhawthorn/fzy/tree/v1.1) | C `has_match` then `match` or `match_positions`, default score weights |

Typo mode allows one edit per eligible term (4–64 characters). Frizbee's
`max_typos` limits missing characters in its prefilter. Its Smith-Waterman
alignment can highlight just part of a term even with that limit set to
zero. Lipan-match uses its own one-edit rules. Compare the number of rows
returned alongside timing and rank.

[results.md](results.md) shows the first wanted path's rank and the top
three results per query. Equal scores keep input order. A miss means no
wanted path was returned. Ranking uses the score-only call where available.
The report flags differences when requesting positions changes a score.

We map highlights back to zero-based Unicode scalar positions in the
original path, merge duplicates and ignore combining marks. **Expected
highlight** counts exact agreement with the brackets on the first wanted
result, among queries where one was found. **Rows spelling the query**
checks all returned rows independently. It folds case and accents and
looks for each term in the highlighted characters, allowing one edit for
eligible terms in typo mode. This diagnostic never changes the ranking.

## Run it

From `comparison/`, use Rust 1.96+, Git, Go 1.23+ with cgo enabled and a
C compiler. The build downloads pinned scorer sources. The Go helper
calls the C scorer once per term over the full list and runs the fzf
algorithm directly. Neither terminal UI runs. All dependencies stay in
this standalone workspace.

```sh
sh native/build.sh
cargo build --release --locked
target/release/comparison > results.md
target/release/comparison --time
python3 diverse.py > target/diverse.txt
target/release/comparison --large
```

The last two commands use the [six-repository corpus](#typing-across-six-repositories).
CI checks the smaller deterministic report. [timings.md](timings.md)
records the full scans, sampling method and peak memory. On Linux, prefix
the timing commands with `taskset -c 2` to pin the runners to CPU 2, or
choose another available CPU. The indexed runs below are separate.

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

## Index memory

The [memory example](examples/memory.rs) measures how much resident memory
a new `SearchIndex` adds on Linux. It reads a UTF-8 label per line, keeps
the labels in shared strings, then samples `VmRSS` immediately before and
after preparing the index. This excludes searching, sorting and result
storage. The full search comparison above reports peak RSS for the entire
process, including those costs.

After generating `target/diverse.txt`, run each variant in a fresh process.
The last two add synthetic prefixes to exercise Unicode folding and the
offset changes caused by expanding `ß` to `ss`.

```sh
cargo build --release --locked --example memory
target/release/examples/memory < target/diverse.txt
sed 's|.*/||' target/diverse.txt | target/release/examples/memory
sed 's|^|漢字/|' target/diverse.txt | target/release/examples/memory
sed 's|^|Straße/|' target/diverse.txt | target/release/examples/memory
```

For a before-and-after comparison, build the same example against both
library revisions. Repeat each process five times and take the median
of the reported differences. Page allocation and allocator reuse make
these approximate measurements.
