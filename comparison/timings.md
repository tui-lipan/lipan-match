# File search timings

One run of `taskset -c 2 target/release/comparison --time` on
2026-12-23 with lipan-match at `782c7e3`, nucleo-matcher 0.3.1,
Rust 1.96.1, Linux x86-64 and an Intel Core Ultra 5 338H.
The queries follow the order in [results.md](results.md), which shows
what each one found. See [BENCHMARKS.md](../BENCHMARKS.md#typing-with-typo-tolerance)
for the comparison with the same ranking policy before optimization.

| Query | nucleo-matcher | lipan-match | lipan-match, typos on |
|---|---:|---:|---:|
| `main.rs` | 7.05 µs | 1.08 µs | 9.08 µs |
| `hiargs` | 8.74 µs | 1.14 µs | 9.59 µs |
| `changelog` | 7.60 µs | 0.76 µs | 4.91 µs |
| `sherlock.gz` | 8.49 µs | 0.54 µs | 1.51 µs |
| `mmap` | 7.43 µs | 1.38 µs | 10.61 µs |
| `linebuf` | 7.68 µs | 0.69 µs | 4.59 µs |
| `hypal` | 7.04 µs | 0.64 µs | 4.82 µs |
| `deftypes` | 6.07 µs | 0.62 µs | 2.77 µs |
| `nonmatch` | 7.63 µs | 0.92 µs | 6.22 µs |
| `relcheck` | 8.97 µs | 0.74 µs | 8.61 µs |
| `printer/json` | 6.93 µs | 0.72 µs | 3.25 µs |
| `globset lib` | 7.81 µs | 1.95 µs | 4.53 µs |
| `searcher mod.rs` | 16.81 µs | 2.19 µs | 10.90 µs |
| `core flags mod` | 17.08 µs | 1.35 µs | 3.75 µs |
| `test util` | 31.45 µs | 7.08 µs | 22.40 µs |
| `special characters safe.json` | 8.49 µs | 1.48 µs | 4.63 µs |
| `line-buffer` | 7.05 µs | 0.65 µs | 3.84 µs |
| `flags\mod.rs` | 6.14 µs | 0.51 µs | 1.37 µs |
| `serach.rs` | 9.27 µs | 3.11 µs | 16.86 µs |
| `gitingore` | 7.16 µs | 1.08 µs | 5.90 µs |
| `hyperlnik` | 7.38 µs | 0.54 µs | 1.30 µs |
| `cargo.tmol` | 7.53 µs | 1.34 µs | 7.18 µs |
| `escepe` | 11.03 µs | 3.41 µs | 18.04 µs |
| `decommpress` | 6.00 µs | 0.73 µs | 4.57 µs |
| `overides` | 6.24 µs | 0.67 µs | 3.11 µs |
| `sumary.rs` | 6.21 µs | 0.74 µs | 5.40 µs |
| `regresion` | 9.42 µs | 1.79 µs | 7.65 µs |
| `hyprelnik` | 7.47 µs | 0.55 µs | 1.30 µs |
| `miserables` | 6.50 µs | 0.90 µs | 6.28 µs |
| `misérables` | 5.18 µs | 3.61 µs | 9.07 µs |
| `voila` | 6.76 µs | 0.90 µs | 4.93 µs |
| `strasse` | 10.22 µs | 4.80 µs | 16.88 µs |
| `begraenset` | 6.88 µs | 0.82 µs | 8.51 µs |
| `begrænset` | 5.62 µs | 0.91 µs | 8.52 µs |
| `βαρβαροι` | 5.66 µs | 0.80 µs | 2.53 µs |
| `heilstatten.png` | 7.45 µs | 1.00 µs | 3.53 µs |
| `ancien regime` | 8.34 µs | 1.73 µs | 11.62 µs |
| `umlaut` | 7.67 µs | 1.26 µs | 8.68 µs |
| `汉语.txt` | 5.96 µs | 0.74 µs | 8.29 µs |

All queries, one pass each. Median and range of 5 processes.

- nucleo-matcher 332.8 µs (331.7 to 333.2)
- lipan-match 55.8 µs (55.8 to 56.1)
- lipan-match, typos on 277.7 µs (277.4 to 279.2)
