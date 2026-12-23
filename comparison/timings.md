# File search timings

One run of `taskset -c 2 target/release/comparison --time` on
2026-12-23 with lipan-match at `d426853`, nucleo-matcher 0.3.1,
Rust 1.96.1, Linux x86-64 and an Intel Core Ultra 5 338H.
The queries follow the order in [results.md](results.md), which shows
what each one found. See [BENCHMARKS.md](../BENCHMARKS.md#typing-with-typo-tolerance)
for the comparison with the same ranking policy before optimization.

| Query | nucleo-matcher | lipan-match | lipan-match, typos on |
|---|---:|---:|---:|
| `main.rs` | 7.10 µs | 1.12 µs | 5.90 µs |
| `hiargs` | 8.76 µs | 1.16 µs | 4.50 µs |
| `changelog` | 7.75 µs | 0.80 µs | 3.44 µs |
| `sherlock.gz` | 8.56 µs | 0.60 µs | 1.51 µs |
| `mmap` | 7.60 µs | 1.43 µs | 8.96 µs |
| `linebuf` | 7.86 µs | 0.73 µs | 3.93 µs |
| `hypal` | 7.16 µs | 0.68 µs | 3.30 µs |
| `deftypes` | 6.13 µs | 0.67 µs | 1.73 µs |
| `nonmatch` | 7.67 µs | 0.94 µs | 3.63 µs |
| `relcheck` | 8.90 µs | 0.76 µs | 3.87 µs |
| `printer/json` | 6.96 µs | 0.75 µs | 2.18 µs |
| `globset lib` | 7.92 µs | 2.06 µs | 3.78 µs |
| `searcher mod.rs` | 16.99 µs | 2.28 µs | 8.35 µs |
| `core flags mod` | 17.44 µs | 1.52 µs | 3.95 µs |
| `test util` | 32.58 µs | 7.64 µs | 23.31 µs |
| `special characters safe.json` | 8.77 µs | 1.56 µs | 4.57 µs |
| `line-buffer` | 7.21 µs | 0.65 µs | 1.92 µs |
| `flags\mod.rs` | 6.32 µs | 0.54 µs | 1.43 µs |
| `serach.rs` | 9.39 µs | 3.16 µs | 8.58 µs |
| `gitingore` | 7.30 µs | 1.12 µs | 3.50 µs |
| `hyperlnik` | 7.61 µs | 0.58 µs | 1.32 µs |
| `cargo.tmol` | 7.65 µs | 1.38 µs | 4.48 µs |
| `escepe` | 11.29 µs | 3.59 µs | 14.34 µs |
| `decommpress` | 6.20 µs | 0.76 µs | 2.70 µs |
| `overides` | 6.43 µs | 0.71 µs | 2.28 µs |
| `sumary.rs` | 6.32 µs | 0.77 µs | 2.57 µs |
| `regresion` | 9.52 µs | 1.87 µs | 5.10 µs |
| `hyprelnik` | 7.62 µs | 0.58 µs | 1.25 µs |
| `miserables` | 6.58 µs | 0.92 µs | 2.99 µs |
| `misérables` | 5.25 µs | 3.68 µs | 8.41 µs |
| `voila` | 6.91 µs | 0.96 µs | 3.16 µs |
| `strasse` | 10.23 µs | 4.97 µs | 11.91 µs |
| `begraenset` | 6.93 µs | 0.83 µs | 3.59 µs |
| `begrænset` | 5.66 µs | 0.92 µs | 3.61 µs |
| `βαρβαροι` | 5.70 µs | 0.85 µs | 1.35 µs |
| `heilstatten.png` | 7.49 µs | 1.05 µs | 2.27 µs |
| `ancien regime` | 8.54 µs | 1.82 µs | 9.07 µs |
| `umlaut` | 7.79 µs | 1.29 µs | 5.69 µs |
| `汉语.txt` | 6.08 µs | 0.78 µs | 2.01 µs |

All queries, one pass each. Median and range of 5 processes.

- nucleo-matcher 337.9 µs (335.5 to 343.1)
- lipan-match 58.7 µs (58.0 to 59.0)
- lipan-match, typos on 190.3 µs (188.6 to 192.6)
