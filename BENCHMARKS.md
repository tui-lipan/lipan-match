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
| Prepare the index once from shared strings | 0.286 ms |
| Score every raw string on every key and sort | 1.411 ms |
| Query the warm index and sort | 0.845 ms |

These are medians across five release processes with lipan-match `7739657`,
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

The [comparison](comparison/README.md) runs seven matchers in nine
configurations. The first four result columns cover **39 hand-labeled
queries on 234 paths**. Highlights count exact agreement on the first
wanted file among queries that found one. The final two columns cover
**105 keystrokes on 59,553 paths** across six repositories. Each keystroke
rescans every path. The table is sorted by the time for that larger run.

| Matcher | First | Top five | Highlights | Mean per query | 105 keys | Peak RSS (KiB) |
|---|---:|---:|---:|---:|---:|---:|
| lipan-match | 31 | 31 | 30/31 | **1.45 µs** | **144.63 ms** | 22,080 |
| Frizbee | 26 | 27 | 22/27 | 3.34 µs | 195.77 ms | 10,364 |
| lipan-match, typos on | **38** | **38** | **38/38** | 4.31 µs | 211.15 ms | 22,092 |
| Frizbee, typos on | 36 | 38 | 23/38 | 5.97 µs | 340.43 ms | 10,976 |
| Nucleo | 26 | 28 | 27/29 | 9.16 µs | 742.33 ms | 15,160 |
| fzy | 26 | 26 | 23/27 | 5.80 µs | 904.78 ms | 17,508 |
| SkimMatcherV2 | 25 | 26 | 23/27 | 21.11 µs | 2,139.44 ms | **9,324** |
| fzf | 26 | 28 | 27/29 | 21.75 µs | 2,317.41 ms | 12,528 |
| sublime_fuzzy | 24 | 26 | 21/27 | 261.51 µs | 11,452.56 ms | 9,732 |

Lipan-match had the lowest total time with defaults and with typos enabled.
It beat Frizbee on 10 of the 12 sequences with defaults and 12 of 12 with
typos enabled. The [per-query results](comparison/timings.md) show how the
order changes between searches.

Lipan-match placed the wanted file first on all 11 accent and Unicode
queries in both modes. With typo tolerance, it also ranked nine of ten
misspellings first, as did Frizbee. Both missed `hyprelnik`. Frizbee's
other two results outside first place were `core flags mod` and `strasse`.

The typo settings use different rules. Across the 105 keystrokes, Frizbee
with typos returned 2,525,685 rows and lipan-match with typos returned
1,650,635. Frizbee can highlight part of the query. The [full results](comparison/results.md)
show every wanted rank, misses and highlighted examples. The
[timings](comparison/timings.md) show each query, sampling details and
process memory. The larger corpus only measures performance.

### Speed and memory trade-off

The full-scan comparison above uses `b9e7a69`. Relative to the
[previous run](https://github.com/tui-lipan/lipan-match/blob/87973e76e513ee80d34152572c9e9900c4d57d5b/comparison/timings.md),
the default process peak fell from 25,452 to 22,080 KiB. Full scans took
144.63 ms against 128.90 ms previously. With typos enabled, peak RSS
went from 25,652 to 22,092 KiB and time went from 196.56 to 211.15 ms.

To separate the cost of the new layout from drift between runs, the
following check alternated the two binaries on CPU 2. Each pair used the
same 105 keystrokes, reversing the order of the binaries on every other
pair. The last column gives the median percentage change within pairs.

| Time for 105 keys | Before (`87973e7`) | After (`b9e7a69`) | Paired change |
|---|---:|---:|---:|
| Full scan, defaults | 139.05 ms | 142.63 ms | +2.5% |
| Full scan, typos on | 213.65 ms | 211.51 ms | -0.9% |
| Warm index, defaults | 130.91 ms | 131.49 ms | +0.5% |
| Warm index, typos on | 161.95 ms | 160.72 ms | -1.0% |

The full-scan check used ten pairs of processes. Each process summed the
median of three scans per key after a warm-up (`--sample` with three rounds
and one pass). The warm-index check used four pairs, each running the
[typing comparison](comparison/examples/typos.rs) with 31 repetitions per
sequence. Each time column shows the median of those process totals.
The nine-configuration comparison above uses its own sampling protocol.

The [index memory example](comparison/README.md#index-memory) measures
the increase in resident memory when building a `SearchIndex` from shared
strings. The table shows medians across five fresh processes on CPU 2
with Rust 1.96.1 on Linux x86-64. The same probe was built against each
revision. No queries ran during this measurement.

| 59,553 input labels | Added RSS (`87973e7`) | Added RSS (`b9e7a69`) | Reduction |
|---|---:|---:|---:|
| Original paths | 10,940 KiB | 7,176 KiB | 34% |
| Filenames only | 3,684 KiB | 2,852 KiB | 23% |
| Paths with synthetic `漢字/` prefix | 31,128 KiB | 22,920 KiB | 26% |
| Paths with synthetic `Straße/` prefix | 57,252 KiB | 27,252 KiB | 52% |

Preparing the original paths took 6.82 ms, down from 10.17 ms.
On this target, each `PreparedText` now occupies 40 bytes before shared
allocations, down from 48. ASCII fields of 32–64, 65–96 and 97–128 bytes
respectively use 56, 84 and 112 bytes of character masks. Previously each
used 128 bytes. Shorter and longer fields use the scanner. The scorer
checks word starts directly in the original label. It uses the masks for
case-insensitive ASCII fuzzy terms of up to 16 bytes, tracking subsequences,
literal runs and possible edits in parallel.

Unicode fields keep only the used part of the folded buffers. The offset
map records where positions shift as letters expand or marks combine.
The synthetic cases exercise those paths because the real list has only
15 non-ASCII names. Savings depend on how often offsets change.

### Indexed typing with typo tolerance

The [six-repository workload](comparison/README.md#typing-across-six-repositories)
contains 59,553 distinct paths and 39,758 distinct filenames. It includes
tests, documentation, assets and source files from Deno, Go, Hugo, ripgrep,
Vite and VS Code. Only 15 paths contain non-ASCII characters. Keep the
[smaller comparison](comparison/README.md#paths) for its higher proportion
of accented names and hand-checked highlights.

The indexed search reuses earlier results when a prefix can safely narrow
the candidates. The [previous measurements](https://github.com/tui-lipan/lipan-match/blob/87973e76e513ee80d34152572c9e9900c4d57d5b/BENCHMARKS.md#indexed-typing-with-typo-tolerance)
used the same workload.

| Complete query on 59,553 paths | Defaults (`b9e7a69`) | Typos on (`b9e7a69`) |
|---|---:|---:|
| `serach.rs` | 18.81 ms | 20.93 ms |
| `gitingore` | 10.54 ms | 12.53 ms |
| `core flags mod` | 21.83 ms | 27.47 ms |
| `main.rs` | 9.11 ms | 11.40 ms |
| `strasse` | 21.39 ms | 23.43 ms |
| `βαρβαροι` | 0.23 ms | 0.52 ms |
| `汉语.txt` | 1.17 ms | 1.48 ms |
| `mian.go` | 8.56 ms | 10.94 ms |
| `package.json` | 8.05 ms | 10.00 ms |
| `vite config` | 19.18 ms | 25.79 ms |
| `extensoin.ts` | 11.81 ms | 15.31 ms |
| `テスト` | 0.62 ms | 0.61 ms |
| **Sum of medians** | **131.28 ms** | **160.41 ms** |
| Peak RSS | 16,908 KiB | 16,844 KiB |

Each query time is the median of three process medians, with 31 sequences
per process. Times include compiling each prefix, searching the warm index
and sorting. Peak resident memory is the median for the whole process
(Linux `ru_maxrss`).

For all 105 keystrokes, the index agreed with a full rescan. Revisions
`87973e7` and `b9e7a69` produced byte-identical `--dump` output for 1,650,635 rows with
typos enabled and 1,610,216 with defaults, including scores, order and
original Unicode highlight positions.

These indexed benchmarks ran on CPU 2 of an Intel Core Ultra 5 338H
with Rust 1.96.1 on Linux x86-64.

### Known misses

- **One edit per term.** No setting finds `hyperlink.rs` for `hyprelnik`.
- **Separators are literal.** Without typo tolerance, `line-buffer` misses
  `line_buffer.rs` and `flags\mod.rs` misses `flags/mod.rs`. All seven
  matchers behave this way.
- **nucleo-matcher and Unicode.** It misses `Begrænset.js` for `begraenset`
  and `βάρβαροι.js` for `βαρβαροι`, and puts `Straße.xml` sixth for `strasse`.

The 39 hand-checked queries mostly target a single Rust project. The
author knew how lipan-match scores when choosing them. The larger corpus
measures timing and consistency, with no hand-labeled accuracy targets.
