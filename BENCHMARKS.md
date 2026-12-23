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
| 5 names | nucleo-matcher | 5 | 0 | 5 of 5 | 7.86 µs |
| | lipan-match | 5 | 0 | 5 of 5 | 0.98 µs |
| | lipan-match, typos on | 5 | 0 | 5 of 5 | 7.14 µs |
| 5 abbreviations | nucleo-matcher | 5 | 0 | 5 of 5 | 7.48 µs |
| | lipan-match | 5 | 0 | 5 of 5 | 0.72 µs |
| | lipan-match, typos on | 5 | 0 | 5 of 5 | 5.40 µs |
| 8 with separators | nucleo-matcher | 4 | 2 | 6 of 6 | 12.72 µs |
| | lipan-match | 5 | 2 | 5 of 6 | 1.99 µs |
| | lipan-match, typos on | 7 | 0 | 7 of 8 | 6.83 µs |
| 10 with typos | nucleo-matcher | 4 | 6 | 3 of 4 | 7.77 µs |
| | lipan-match | 4 | 6 | 3 of 4 | 1.40 µs |
| | lipan-match, typos on | 9 | 1 | 8 of 9 | 7.13 µs |
| 11 with accents | nucleo-matcher | 8 | 2 | 8 of 9 | 6.93 µs |
| | lipan-match | 11 | 0 | 10 of 11 | 1.59 µs |
| | lipan-match, typos on | 11 | 0 | 10 of 11 | 8.08 µs |
| **All 39** | nucleo-matcher | 26 | 10 | 27 of 29 | 8.52 µs |
| | lipan-match | 30 | 8 | 28 of 31 | 1.43 µs |
| | lipan-match, typos on | 37 | 1 | 35 of 38 | 7.12 µs |

The highlight column counts only the queries whose wanted file was found.
Every highlight on all returned rows did spell its query. A highlight that
differs from the expected one marks valid letters in a less useful place.

With typo tolerance on, `serach.rs` now puts `crates/core/[search.rs]`
first, up from eleventh. For `gitingore`, `.[gitignore]` moved from
second to first. A swap that corrects the filename or stem can beat
scattered letters, while a literal run still wins. The other 37 queries
kept their previous first-place outcomes.

The last column averages the per-query medians in
[timings.md](comparison/timings.md). Each query includes compilation,
scoring prepared fields and sorting. See [results.md](comparison/results.md)
for the top three rows with scores and highlights.

### Typing with typo tolerance

The [typing comparison](comparison/README.md#typing-with-typo-tolerance)
uses 8,424 paths, the same 234 files under 36 repository prefixes.
Before the ranking change (`258738d`), scanning for edits accounted for
56% of CPU samples and folding text for 14%. To repeat the profile
from `comparison/` on Linux, run

```sh
cargo build --release --locked --example typos
perf record -e cpu-clock:u -F 997 -- taskset -c 2 target/release/examples/typos
perf report --stdio
```

The index can now skip candidates missing too many letters, reuse folded
text and narrow the previous results once a term already allows edits.
Reaching four folded characters still requires a fresh scan because
enabling edits can bring back previously excluded files.

Both builds below use the corrected filename ranking. For all 60
keystrokes, the index agreed with a full rescan. The two `--dump` files
were byte-for-byte identical across all 94,608 rows, including source
order for ties, scores and original Unicode highlight positions.

| Complete query typed into a warm index | Before (`9c95440`) | After (`782c7e3`) |
|---|---:|---:|
| `serach.rs` | 9.81 ms | 3.12 ms |
| `gitingore` | 8.86 ms | 1.04 ms |
| `core flags mod` | 12.56 ms | 2.79 ms |
| `main.rs` | 6.19 ms | 0.87 ms |
| `strasse` | 6.65 ms | 2.36 ms |
| `βαρβαροι` | 8.63 ms | 0.87 ms |
| `汉语.txt` | 5.30 ms | 1.15 ms |
| **Sum of medians** | **58.00 ms** | **12.19 ms** |

Each row is the median of five process medians, with 31 sequences per
process and alternating build order. Median peak resident memory for the
whole process (Linux `ru_maxrss`) was 3,980 KiB before and 4,044 KiB after.
The matcher adds one 64-bit mask per compiled term. Storage per indexed
field is unchanged.

Both benchmarks ran on CPU 2 of an Intel Core Ultra 5 338H with Rust
1.96.1 on Linux x86-64. On the 39 complete queries above, the mean time
with typos enabled fell from 28.68 µs to 7.12 µs on the same machine.
That still costs about five times as much as the default search, which
missed seven more wanted files.

### Known misses

- **One edit per term.** No setting finds `hyperlink.rs` for `hyprelnik`.
- **Separators are literal.** Without typo tolerance, `line-buffer` misses
  `line_buffer.rs` and `flags\mod.rs` misses `flags/mod.rs`. Both engines
  behave this way.
- **Some highlights are scattered.** For `printer/json`, lipan-match marks
  `[printe]r/s[r]c[/json].rs`, while nucleo-matcher marks
  `[printer/]src/[json].rs`. For `umlaut` it takes the last letter from the
  `.txt` extension.
- **Ties follow input order.** `core flags mod` puts `flags/mod.rs` third
  in both engines, behind two deeper `mod.rs` files with the same score.
- **nucleo-matcher and Unicode.** It misses `Begrænset.js` for `begraenset`
  and `βάρβαροι.js` for `βαρβαροι`, and puts `Straße.xml` sixth for `strasse`.

The sample is small and mostly one Rust project. The author knew how
lipan-match scores when choosing the queries. Use the counts to find weak
spots, not to predict accuracy on another collection.
