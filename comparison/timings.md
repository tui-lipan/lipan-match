# File search timings

One run of `taskset -c 6 target/release/comparison --time` on
2026-12-22 with lipan-match 0.1.1, nucleo-matcher 0.3.1, Rust 1.96.1,
Linux x86-64 and an AMD Ryzen 7 9700X. Other builds and benchmarks were
paused. The queries are in the same order as in [results.md](results.md),
which shows what each one found.

| Query | nucleo-matcher | lipan-match | lipan-match, typos on |
|---|---:|---:|---:|
| `main.rs` | 7.46 µs | 0.88 µs | 23.88 µs |
| `hiargs` | 8.80 µs | 1.00 µs | 24.44 µs |
| `changelog` | 8.54 µs | 0.69 µs | 23.34 µs |
| `sherlock.gz` | 9.36 µs | 0.52 µs | 21.43 µs |
| `mmap` | 7.94 µs | 1.32 µs | 25.90 µs |
| `linebuf` | 8.34 µs | 0.63 µs | 23.87 µs |
| `hypal` | 7.61 µs | 0.57 µs | 25.48 µs |
| `deftypes` | 6.70 µs | 0.56 µs | 23.01 µs |
| `nonmatch` | 8.25 µs | 0.84 µs | 22.66 µs |
| `relcheck` | 9.67 µs | 0.67 µs | 24.15 µs |
| `printer/json` | 7.66 µs | 0.64 µs | 20.36 µs |
| `globset lib` | 8.35 µs | 3.88 µs | 11.29 µs |
| `searcher mod.rs` | 15.93 µs | 4.09 µs | 26.40 µs |
| `core flags mod` | 16.90 µs | 5.33 µs | 9.71 µs |
| `test util` | 29.08 µs | 9.39 µs | 34.83 µs |
| `special characters safe.json` | 9.12 µs | 4.77 µs | 25.27 µs |
| `line-buffer` | 7.76 µs | 0.60 µs | 20.84 µs |
| `flags\mod.rs` | 7.02 µs | 0.49 µs | 20.20 µs |
| `serach.rs` | 9.48 µs | 2.33 µs | 23.62 µs |
| `gitingore` | 7.58 µs | 0.97 µs | 22.23 µs |
| `hyperlnik` | 8.25 µs | 0.54 µs | 22.30 µs |
| `cargo.tmol` | 8.24 µs | 1.10 µs | 23.19 µs |
| `escepe` | 10.89 µs | 2.74 µs | 25.08 µs |
| `decommpress` | 6.70 µs | 0.66 µs | 20.74 µs |
| `overides` | 6.91 µs | 0.63 µs | 22.88 µs |
| `sumary.rs` | 6.80 µs | 0.65 µs | 22.64 µs |
| `regresion` | 9.77 µs | 1.54 µs | 23.25 µs |
| `hyprelnik` | 8.25 µs | 0.54 µs | 22.24 µs |
| `miserables` | 7.15 µs | 0.86 µs | 21.45 µs |
| `misérables` | 5.32 µs | 3.38 µs | 29.33 µs |
| `voila` | 7.28 µs | 0.88 µs | 25.28 µs |
| `strasse` | 9.96 µs | 3.97 µs | 24.02 µs |
| `begraenset` | 7.38 µs | 0.75 µs | 21.64 µs |
| `begrænset` | 5.77 µs | 0.84 µs | 21.78 µs |
| `βαρβαροι` | 5.95 µs | 0.79 µs | 30.80 µs |
| `heilstatten.png` | 8.30 µs | 0.96 µs | 18.27 µs |
| `ancien regime` | 9.13 µs | 4.39 µs | 25.61 µs |
| `umlaut` | 8.10 µs | 1.13 µs | 24.52 µs |
| `汉语.txt` | 6.21 µs | 0.71 µs | 32.08 µs |

All queries, one pass each. Median and range of 5 processes.

- nucleo-matcher 347.9 µs (347.2 to 348.2)
- lipan-match 67.1 µs (67.0 to 67.5)
- lipan-match, typos on 912.3 µs (906.3 to 912.8)
