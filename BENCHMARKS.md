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
| lipan-match | 31 | 31 | 30/31 | **1.48 µs** | **128.90 ms** | 25,452 |
| Frizbee | 26 | 27 | 22/27 | 3.23 µs | 185.87 ms | 10,264 |
| lipan-match, typos on | **38** | **38** | **38/38** | 4.40 µs | 196.56 ms | 25,652 |
| Frizbee, typos on | 36 | 38 | 23/38 | 5.75 µs | 319.49 ms | 11,140 |
| Nucleo | 26 | 28 | 27/29 | 8.82 µs | 697.51 ms | 14,940 |
| fzy | 26 | 26 | 23/27 | 5.59 µs | 856.91 ms | 17,572 |
| SkimMatcherV2 | 25 | 26 | 23/27 | 20.43 µs | 2,042.62 ms | **9,136** |
| fzf | 26 | 28 | 27/29 | 20.97 µs | 2,217.32 ms | 12,536 |
| sublime_fuzzy | 24 | 26 | 21/27 | 253.71 µs | 11,026.24 ms | 9,536 |

Lipan-match had the lowest total time in both modes. With defaults it beat
Frizbee on 11 of the 12 sequences. Frizbee was quicker on `gitingore`
(12.30 vs 12.80 ms). With typos enabled, lipan-match beat Frizbee on all
12 sequences. Other engines also led on individual searches. For example,
fzf was fastest on `汉语.txt` and `テスト`.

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

On this machine, the sum of the 12 sequence medians fell from
[262.08 ms](https://github.com/tui-lipan/lipan-match/blob/525c3909aa22efbbaff1fce5e4f2d83fe98bd1f9/comparison/timings.md)
to 128.90 ms with defaults and from 520.70 ms to 196.56 ms
with typo tolerance. Both runs use the same paths, prefixes and sorting
rules. Each query scans the entire list.

For ASCII fields of 32–128 bytes, `PreparedText` caches seven bit masks for
the lowercase bytes and one for word starts. Each mask uses one bit per
source position. Case-insensitive fuzzy terms of up to 16 bytes can
track subsequences, literal runs and possible edits in parallel.
Shorter labels use the regular scanner because scanning is faster
for them. Raw ASCII searches compare eight candidate offsets at once
when looking for substrings and scanning backwards.

This trades memory and preparation time for repeated search speed. Peak
RSS with defaults went from 17,296 to 25,452 KiB in the comparison.
Preparing an index from shared strings went from 3.04 to 9.59 ms
on the same paths (median of three processes, CPU 2). Typing `search`
on the warm index fell from 28.89 to 13.70 ms. To measure preparation,
run the [typing example](examples/typing.rs) with `--stdin` and redirect
`comparison/target/diverse.txt` into it.

### Indexed typing with typo tolerance

The [six-repository workload](comparison/README.md#typing-across-six-repositories)
contains 59,553 distinct paths and 39,758 distinct filenames. It includes
tests, documentation, assets and source files from Deno, Go, Hugo, ripgrep,
Vite and VS Code. Only 15 paths contain non-ASCII characters. Keep the
[smaller comparison](comparison/README.md#paths) for its higher proportion
of accented names and hand-checked highlights.

The indexed search reuses earlier results when a prefix can safely narrow
the candidates. The [previous measurements](https://github.com/tui-lipan/lipan-match/blob/525c3909aa22efbbaff1fce5e4f2d83fe98bd1f9/BENCHMARKS.md#indexed-typing-with-typo-tolerance)
used the same workload.

| Complete query on 59,553 paths | Defaults (`7739657`) | Typos on (`7739657`) |
|---|---:|---:|
| `serach.rs` | 16.06 ms | 18.12 ms |
| `gitingore` | 9.18 ms | 10.95 ms |
| `core flags mod` | 18.03 ms | 22.93 ms |
| `main.rs` | 7.87 ms | 10.00 ms |
| `strasse` | 18.24 ms | 19.96 ms |
| `βαρβαροι` | 0.22 ms | 0.52 ms |
| `汉语.txt` | 1.13 ms | 1.43 ms |
| `mian.go` | 7.27 ms | 9.44 ms |
| `package.json` | 7.10 ms | 8.94 ms |
| `vite config` | 16.18 ms | 22.26 ms |
| `extensoin.ts` | 10.51 ms | 13.72 ms |
| `テスト` | 0.58 ms | 0.58 ms |
| **Sum of medians** | **112.39 ms** | **138.85 ms** |
| Peak RSS | 20,536 KiB | 20,524 KiB |

Each query time is the median of three process medians, with 31 sequences
per process. Times include compiling each prefix, searching the warm index
and sorting. Peak resident memory is the median for the whole process
(Linux `ru_maxrss`).

For all 105 keystrokes, the index agreed with a full rescan. Revisions
`525c390` and `7739657` produced byte-identical `--dump` output for 1,650,635 rows with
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
