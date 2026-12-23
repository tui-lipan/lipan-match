# Measuring fuzzy search

A command palette has to rank the full list. A search result renderer might
only need the highlights for one field. Use the measurement that matches
the work your application does.

## Type a query one key at a time

Run the [typing example](examples/typing.rs) from this repository. For a
different collection, pipe in one UTF-8 label per line.

```sh
cargo run --release --example typing
git ls-files | cargo run --release --example typing -- --stdin
```

The default example builds 8,192 paths with six different filenames. It
ranks all results for `s`, `se`, `sea`, `sear`, `searc` and `search`.
Before timing, it checks that both implementations return the same source
indices and scores in the same order at each step. Each reported time is
the median of 31 complete sequences.

| Work on the default paths | Median |
|---|---:|
| Prepare the index once from shared strings | 0.266 ms |
| Score every raw string on every key and sort | 1.494 ms |
| Query the warm index and sort | 0.891 ms |

These are medians across five release processes with lipan-match 0.1.0,
Rust 1.96.1, Linux x86-64 and an Intel Core Ultra 5 338H pinned to CPU 10.
To repeat the pinned run, build with `cargo build --release --example typing`
and run `taskset -c 10 target/release/examples/typing` five times on a
machine where CPU 10 is available. The first broad query scans all fields.
The index retains prepared labels, folded Unicode data and one complete
result set. A narrower first query can save more work across later keys.

## Compare with nucleo-matcher

The [framework measurements](https://github.com/tui-lipan/tui-lipan/blob/3ff92cb051cddbfd80f03aea7ec8d122cf20fb40/docs/perf.md#fuzzy-palette-ranking)
compare the two implementations of `rank_search_palette_indices`.
The [benchmark source](https://github.com/tui-lipan/tui-lipan/blob/3ff92cb051cddbfd80f03aea7ec8d122cf20fb40/benches/search_palette.rs)
defines the paths, command metadata and city names. The timing includes
query compilation, ranking and sorting. It excludes rendering and dispatch.

| Input | Query | Matches / rows | nucleo-matcher 0.3.1 | lipan-match |
|---|---|---:|---:|---:|
| Commands | `git` | 24 / 64 | 11.78 µs | 2.41 µs |
| Paths | `xyz` | 0 / 8,192 | 300.87 µs | 88.41 µs |
| Paths | `094spl` | 11 / 8,192 | 324.39 µs | 94.60 µs |
| Paths | `spl` | 2,048 / 8,192 | 675.43 µs | 183.76 µs |
| Paths | `rs` | 8,192 / 8,192 | 2,549.90 µs | 194.81 µs |
| Paths | `src render` | 2,048 / 8,192 | 1,535.09 µs | 462.22 µs |
| Commands | `git` | 3,072 / 8,192 | 1,597.73 µs | 289.02 µs |
| Cities | `cafe` | 1,024 / 8,192 | 2,232.86 µs | 553.80 µs |

The original run compared framework commits `43638959` and `72f42cf9`
with the same one-shot benchmark. Criterion used 24 samples after a
500 ms warmup, with two seconds of measurement per case. Both builds
used default features and Rust 1.96.1 on one pinned Intel Core Ultra
5 338H core under Linux x86-64. Run `cargo bench --bench search_palette`
in tui-lipan for the current integration. A checkout of the standalone
matcher alone cannot reproduce a historical framework build.

The geometric mean speedup across the eight rows was 4.61×. The dense
case also benefited from borrowing labels, avoiding per-match highlight
storage and grouping equal scores during sorting. Matching policies differ,
so the ordering can change even when both libraries find the same rows.

## Isolate matching and highlights

A separate probe compiled each query once, reused a highlight buffer
and interleaved 21 rounds of 12 passes. With both libraries given
precomputed fields, the ratios of Nucleo time to lipan-match time were

| Query | `xyz` | `094spl` | `spl` | `rs` | `src render` | `cafe` |
|---|---:|---:|---:|---:|---:|---:|
| Prepared fields | 4.71× | 5.00× | 2.06× | 7.47× | 4.81× | 13.17× |

The times exclude preparing the fields. With preconverted Nucleo fields
and raw lipan-match strings the ratios ranged from 0.72× to 7.27×.
Nucleo finished first on `xyz`, `094spl` and `cafe` in that setup.
Use the same preparation policy on both sides when evaluating a new corpus.

## Check the results on file searches

A faster search is only useful if it finds the right file. The
[comparison](comparison/README.md) runs 39 queries over 234 file paths
from ripgrep and nine other projects, including typos, separators and
accented names. The paths, queries and expected answers were committed
before either engine ran.

| Queries | Engine | Wanted file first | Missed | Expected highlight | Mean time per query |
|---|---|---:|---:|---:|---:|
| 5 names | nucleo-matcher | 5 | 0 | 5 of 5 | 7.95 µs |
| | lipan-match | 5 | 0 | 5 of 5 | 1.02 µs |
| | lipan-match, typos on | 5 | 0 | 5 of 5 | 4.86 µs |
| 5 abbreviations | nucleo-matcher | 5 | 0 | 5 of 5 | 7.54 µs |
| | lipan-match | 5 | 0 | 5 of 5 | 0.76 µs |
| | lipan-match, typos on | 5 | 0 | 5 of 5 | 3.29 µs |
| 8 with separators | nucleo-matcher | 4 | 2 | 6 of 6 | 13.02 µs |
| | lipan-match | 6 | 2 | 6 of 6 | 2.12 µs |
| | lipan-match, typos on | 8 | 0 | 8 of 8 | 6.19 µs |
| 10 with typos | nucleo-matcher | 4 | 6 | 3 of 4 | 7.93 µs |
| | lipan-match | 4 | 6 | 3 of 4 | 1.45 µs |
| | lipan-match, typos on | 9 | 1 | 9 of 9 | 4.61 µs |
| 11 with accents | nucleo-matcher | 8 | 2 | 8 of 9 | 7.01 µs |
| | lipan-match | 11 | 0 | 11 of 11 | 1.64 µs |
| | lipan-match, typos on | 11 | 0 | 11 of 11 | 4.91 µs |
| **All 39** | nucleo-matcher | 26 | 10 | 27 of 29 | 8.67 µs |
| | lipan-match | 31 | 8 | 30 of 31 | 1.50 µs |
| | lipan-match, typos on | 38 | 1 | 38 of 38 | 4.88 µs |

The highlight column counts only queries whose wanted file was found.
With typo tolerance enabled, all 38 of those files ranked first and had
the expected highlights. Equal scores still keep input order.

- `core flags mod` moved from third to first in both lipan-match modes.
  Consecutive path components get one extra point when only separators
  and combining accents fall between matches.
- `printer/json` now highlights `[printer]/src[/json].rs`. For `umlaut`,
  the last letter stays in `[üm] [laut]` instead of moving to `.txt`.
- With typos enabled, `escepe` highlights `crates/cli/src/[escape].rs`.
  The default search still needs letters from the parent directories
  to spell that query. The transpositions `serach.rs` and `gitingore`
  still put `search.rs` and `.gitignore` first.

The last column averages the per-query medians in
[timings.md](comparison/timings.md). Each query includes compilation,
scoring prepared fields and sorting. See [results.md](comparison/results.md)
for the top three rows with scores and highlights.

### Typing with typo tolerance

The [six-repository workload](comparison/README.md#typing-across-six-repositories)
contains 59,553 distinct paths and 39,758 distinct filenames. It includes
tests, documentation, assets and source files from Deno, Go, Hugo, ripgrep,
Vite and VS Code. Only 15 paths contain non-ASCII characters. Keep the
[smaller comparison](comparison/README.md#paths) for its higher proportion
of accented names and hand-checked highlights.

Both builds use the same ranking and highlighting rules. Before optimization,
scanning for one-edit matches took about 19% of CPU samples during typing
on the larger corpus. A single edit must leave at least one of two separated
query fragments intact. Checking those fragments lets the matcher skip
many scans. A prepared field missing a required letter can also skip the
ordinary subsequence search.

| Complete query on 59,553 paths | Typos before (`fa198c3`) | Typos after (`d426853`) | Defaults (`d426853`) |
|---|---:|---:|---:|
| `serach.rs` | 49.62 ms | 44.98 ms | 32.81 ms |
| `gitingore` | 28.44 ms | 25.69 ms | 17.30 ms |
| `core flags mod` | 58.13 ms | 56.26 ms | 41.19 ms |
| `main.rs` | 25.61 ms | 23.24 ms | 14.92 ms |
| `strasse` | 51.23 ms | 48.36 ms | 37.98 ms |
| `βαρβαροι` | 1.98 ms | 0.50 ms | 0.22 ms |
| `汉语.txt` | 12.36 ms | 1.42 ms | 1.13 ms |
| `mian.go` | 25.32 ms | 22.48 ms | 14.42 ms |
| `package.json` | 21.12 ms | 18.91 ms | 12.24 ms |
| `vite config` | 63.71 ms | 62.90 ms | 41.18 ms |
| `extensoin.ts` | 32.06 ms | 29.91 ms | 19.09 ms |
| `テスト` | 0.57 ms | 0.58 ms | 0.58 ms |
| **Sum of medians** | **370.15 ms** | **335.25 ms** | **233.07 ms** |
| Peak RSS | 12,048 KiB | 12,052 KiB | 12,104 KiB |

Each query time is the median of three process medians, with 31 sequences
per process. Times include compiling each prefix, searching the warm index
and sorting. Peak resident memory is the median for the whole process
(Linux `ru_maxrss`). The optimization adds no storage per indexed field.
On the original 8,424 paths built from 36 copies of the smaller sample,
the sum for the seven typing sequences went from 12.42 to 10.06 ms.

For all 105 keystrokes, the index agreed with a full rescan. The two
builds produced byte-identical `--dump` output for 1,650,635 rows with
typos enabled and 1,610,216 with defaults, including scores, order and
original Unicode highlight positions.

Both benchmarks ran on CPU 2 of an Intel Core Ultra 5 338H with Rust
1.96.1 on Linux x86-64. On the 39 complete queries above, the mean time
with typos enabled fell from 7.32 µs to 4.88 µs. That still costs about
3.3 times as much as the default search. The multi-term query `test util`
remains the slowest at 23.31 µs.

### Known misses

- **One edit per term.** No setting finds `hyperlink.rs` for `hyprelnik`.
- **Separators are literal.** Without typo tolerance, `line-buffer` misses
  `line_buffer.rs` and `flags\mod.rs` misses `flags/mod.rs`. Both engines
  behave this way.
- **nucleo-matcher and Unicode.** It misses `Begrænset.js` for `begraenset`
  and `βάρβαροι.js` for `βαρβαροι`, and puts `Straße.xml` sixth for `strasse`.

The 39 hand-checked queries mostly target a single Rust project. The
author knew how lipan-match scores when choosing them. The larger corpus
measures timing and consistency, with no hand-labeled accuracy targets.
