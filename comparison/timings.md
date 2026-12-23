# File search timings

Measured on Linux x86-64, CPU 2 of an Intel Core Ultra 5 338H, using Rust
1.96.1 in release mode, Go 1.27.5 and GCC 16.2.1. See the [run commands
and matcher settings](README.md#run-it) and [accuracy report](results.md).

Each engine runs in a fresh process pinned to one CPU. The starting engine
rotates between repetitions. A pass compiles the query, scans every path
and sorts all matches. Timers exclude startup, loading paths, preparing
fields and fetching highlights separately. Sublime's scoring API always
computes positions. Frizbee returns a sorted list that the adapter copies
into the common result format. Go runs with one logical processor and
calls fzy once per term over the packed paths.

Total rows counts matches across all queries or prefixes in one pass.
Peak RSS is the median Linux process high-water mark (`VmHWM`). It
includes the runtime, input, prepared fields, working memory and results.
The Go and Rust runtimes have different overheads. These figures measure
the complete adapters on this machine.

## 39 complete queries over 234 paths

Each query gets one warm-up, then 31 rounds of ten passes per process.
The table reports the median of five process medians, in time per pass.
The summary averages those 39 times.

| Query | lipan-match | lipan-match, typos on | nucleo-matcher | SkimMatcherV2 | frizbee | frizbee, typos on | sublime_fuzzy | fzf | fzy |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `main.rs` | 1.17 µs | 4.95 µs | 8.02 µs | 16.09 µs | 2.49 µs | 6.67 µs | 226.26 µs | 16.92 µs | 3.71 µs |
| `hiargs` | 1.09 µs | 3.58 µs | 9.47 µs | 18.67 µs | 2.63 µs | 5.73 µs | 219.58 µs | 27.05 µs | 4.69 µs |
| `changelog` | 0.84 µs | 2.64 µs | 8.24 µs | 16.42 µs | 2.57 µs | 4.04 µs | 274.42 µs | 27.42 µs | 4.33 µs |
| `sherlock.gz` | 0.61 µs | 1.77 µs | 9.30 µs | 17.74 µs | 2.85 µs | 4.84 µs | 339.12 µs | 22.40 µs | 5.29 µs |
| `mmap` | 1.44 µs | 7.43 µs | 7.89 µs | 17.61 µs | 2.14 µs | 3.91 µs | 142.81 µs | 15.61 µs | 4.03 µs |
| `linebuf` | 0.71 µs | 2.16 µs | 8.20 µs | 16.20 µs | 2.31 µs | 3.35 µs | 217.51 µs | 16.96 µs | 4.25 µs |
| `hypal` | 0.71 µs | 2.54 µs | 7.46 µs | 15.41 µs | 1.87 µs | 3.35 µs | 161.52 µs | 17.70 µs | 2.93 µs |
| `deftypes` | 0.71 µs | 1.81 µs | 6.62 µs | 15.63 µs | 2.11 µs | 2.91 µs | 212.06 µs | 14.14 µs | 2.95 µs |
| `nonmatch` | 0.97 µs | 2.99 µs | 8.07 µs | 18.35 µs | 2.55 µs | 3.45 µs | 221.70 µs | 20.25 µs | 4.03 µs |
| `relcheck` | 0.80 µs | 2.86 µs | 9.46 µs | 16.56 µs | 2.50 µs | 4.07 µs | 300.29 µs | 23.03 µs | 5.61 µs |
| `printer/json` | 0.79 µs | 2.43 µs | 7.38 µs | 17.54 µs | 2.87 µs | 4.44 µs | 286.97 µs | 15.63 µs | 4.13 µs |
| `globset lib` | 2.13 µs | 3.74 µs | 8.31 µs | 20.44 µs | 3.63 µs | 4.92 µs | 241.75 µs | 16.91 µs | 6.21 µs |
| `searcher mod.rs` | 2.11 µs | 8.94 µs | 18.05 µs | 43.13 µs | 7.54 µs | 12.98 µs | 464.73 µs | 48.52 µs | 16.75 µs |
| `core flags mod` | 1.37 µs | 4.02 µs | 18.66 µs | 47.38 µs | 7.50 µs | 15.75 µs | 315.80 µs | 40.66 µs | 15.09 µs |
| `test util` | 6.45 µs | 20.65 µs | 33.65 µs | 91.86 µs | 10.42 µs | 18.11 µs | 517.54 µs | 75.57 µs | 27.79 µs |
| `special characters safe.json` | 1.62 µs | 5.01 µs | 9.30 µs | 21.83 µs | 5.83 µs | 10.74 µs | 302.37 µs | 22.35 µs | 9.55 µs |
| `line-buffer` | 0.70 µs | 2.05 µs | 7.70 µs | 16.75 µs | 2.56 µs | 3.57 µs | 257.57 µs | 17.48 µs | 4.22 µs |
| `flags\mod.rs` | 0.59 µs | 1.55 µs | 6.73 µs | 16.52 µs | 2.36 µs | 3.69 µs | 251.42 µs | 13.88 µs | 2.81 µs |
| `serach.rs` | 2.72 µs | 6.46 µs | 10.03 µs | 21.98 µs | 3.97 µs | 10.72 µs | 375.62 µs | 34.77 µs | 9.07 µs |
| `gitingore` | 1.12 µs | 3.50 µs | 7.80 µs | 16.81 µs | 2.56 µs | 3.80 µs | 230.01 µs | 16.91 µs | 3.55 µs |
| `hyperlnik` | 0.64 µs | 1.58 µs | 8.11 µs | 15.72 µs | 2.21 µs | 2.90 µs | 221.04 µs | 17.90 µs | 2.94 µs |
| `cargo.tmol` | 1.34 µs | 3.88 µs | 8.10 µs | 18.03 µs | 2.76 µs | 5.66 µs | 333.25 µs | 26.90 µs | 6.46 µs |
| `escepe` | 3.03 µs | 12.66 µs | 11.67 µs | 26.30 µs | 4.08 µs | 12.50 µs | 321.00 µs | 32.06 µs | 10.08 µs |
| `decommpress` | 0.79 µs | 2.52 µs | 6.59 µs | 15.89 µs | 2.29 µs | 3.43 µs | 239.63 µs | 14.11 µs | 2.95 µs |
| `overides` | 0.76 µs | 2.27 µs | 6.75 µs | 15.72 µs | 2.12 µs | 3.24 µs | 217.51 µs | 14.02 µs | 3.01 µs |
| `sumary.rs` | 0.81 µs | 2.49 µs | 6.74 µs | 17.53 µs | 2.54 µs | 3.40 µs | 272.95 µs | 23.11 µs | 4.34 µs |
| `regresion` | 1.75 µs | 3.97 µs | 10.23 µs | 21.61 µs | 3.42 µs | 5.47 µs | 338.84 µs | 27.41 µs | 7.12 µs |
| `hyprelnik` | 0.63 µs | 1.44 µs | 8.08 µs | 16.26 µs | 2.21 µs | 2.62 µs | 225.68 µs | 17.64 µs | 2.86 µs |
| `miserables` | 1.05 µs | 2.80 µs | 6.93 µs | 16.97 µs | 2.64 µs | 3.79 µs | 249.39 µs | 15.41 µs | 3.82 µs |
| `misérables` | 3.85 µs | 9.02 µs | 5.31 µs | 16.76 µs | 3.52 µs | 5.97 µs | 254.40 µs | 5.28 µs | 3.45 µs |
| `voila` | 0.97 µs | 2.84 µs | 7.13 µs | 16.62 µs | 1.93 µs | 3.02 µs | 151.83 µs | 13.92 µs | 2.90 µs |
| `strasse` | 4.49 µs | 8.18 µs | 10.91 µs | 27.51 µs | 4.11 µs | 8.11 µs | 326.68 µs | 34.97 µs | 9.93 µs |
| `begraenset` | 0.91 µs | 2.97 µs | 7.39 µs | 15.52 µs | 2.26 µs | 4.03 µs | 248.94 µs | 20.52 µs | 2.96 µs |
| `begrænset` | 1.01 µs | 3.06 µs | 5.92 µs | 16.16 µs | 3.37 µs | 6.02 µs | 240.95 µs | 5.45 µs | 3.37 µs |
| `βαρβαροι` | 0.95 µs | 1.54 µs | 6.01 µs | 16.16 µs | 4.83 µs | 5.74 µs | 135.86 µs | 5.62 µs | 2.10 µs |
| `heilstatten.png` | 1.16 µs | 2.42 µs | 7.95 µs | 17.34 µs | 3.64 µs | 6.65 µs | 301.08 µs | 26.39 µs | 3.98 µs |
| `ancien regime` | 1.82 µs | 7.80 µs | 8.84 µs | 18.45 µs | 3.63 µs | 12.19 µs | 231.37 µs | 20.16 µs | 6.77 µs |
| `umlaut` | 1.19 µs | 3.55 µs | 7.96 µs | 16.14 µs | 2.13 µs | 3.40 µs | 184.77 µs | 18.26 µs | 3.50 µs |
| `汉语.txt` | 0.85 µs | 2.11 µs | 6.24 µs | 15.52 µs | 3.10 µs | 3.66 µs | 144.81 µs | 4.80 µs | 2.54 µs |

| Engine | Mean per query | Total rows | Peak RSS (KiB) |
|---|---:|---:|---:|
| lipan-match | 1.45 µs | 117 | 3680 |
| lipan-match, typos on | 4.31 µs | 158 | 3616 |
| nucleo-matcher | 9.16 µs | 114 | 3636 |
| SkimMatcherV2 | 21.11 µs | 109 | 3576 |
| frizbee | 3.34 µs | 109 | 3960 |
| frizbee, typos on | 5.97 µs | 494 | 4208 |
| sublime_fuzzy | 261.51 µs | 109 | 3520 |
| fzf | 21.75 µs | 114 | 5804 |
| fzy | 5.80 µs | 109 | 4984 |

## 105 keystrokes over 59,553 paths

Each of the 12 rows adds up every prefix of the displayed query, including
the keystroke for a space (trailing whitespace is trimmed). Each prefix gets
one warm-up and one measured full scan per process. The table shows the
median of three process totals per sequence. No previous results are reused.
This corpus has no hand-labeled targets.

| Query | lipan-match | lipan-match, typos on | nucleo-matcher | SkimMatcherV2 | frizbee | frizbee, typos on | sublime_fuzzy | fzf | fzy |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `serach.rs` | 18.09 ms | 24.04 ms | 78.92 ms | 218.75 ms | 19.97 ms | 34.14 ms | 1411.18 ms | 279.10 ms | 104.79 ms |
| `gitingore` | 13.90 ms | 18.51 ms | 40.14 ms | 131.53 ms | 13.08 ms | 25.29 ms | 709.90 ms | 144.96 ms | 62.17 ms |
| `core flags mod` | 24.91 ms | 41.22 ms | 220.29 ms | 548.20 ms | 47.11 ms | 74.02 ms | 2534.57 ms | 589.39 ms | 213.02 ms |
| `main.rs` | 10.35 ms | 13.54 ms | 30.59 ms | 106.89 ms | 10.19 ms | 18.27 ms | 496.48 ms | 105.17 ms | 52.34 ms |
| `strasse` | 19.33 ms | 22.46 ms | 86.82 ms | 223.50 ms | 21.28 ms | 30.52 ms | 1062.70 ms | 250.21 ms | 108.66 ms |
| `βαρβαροι` | 1.15 ms | 1.93 ms | 2.06 ms | 46.12 ms | 5.03 ms | 6.92 ms | 328.43 ms | 1.91 ms | 9.32 ms |
| `汉语.txt` | 2.89 ms | 2.85 ms | 1.57 ms | 33.51 ms | 3.69 ms | 4.91 ms | 267.58 ms | 1.45 ms | 6.97 ms |
| `mian.go` | 9.86 ms | 13.31 ms | 29.65 ms | 102.64 ms | 9.96 ms | 18.31 ms | 474.74 ms | 101.65 ms | 49.73 ms |
| `package.json` | 9.03 ms | 15.73 ms | 42.76 ms | 146.68 ms | 15.07 ms | 24.58 ms | 1001.06 ms | 183.40 ms | 68.78 ms |
| `vite config` | 19.66 ms | 31.81 ms | 136.82 ms | 350.88 ms | 28.66 ms | 53.99 ms | 1491.33 ms | 374.71 ms | 134.50 ms |
| `extensoin.ts` | 14.48 ms | 24.83 ms | 71.96 ms | 213.99 ms | 19.91 ms | 47.66 ms | 1564.05 ms | 284.79 ms | 90.93 ms |
| `テスト` | 0.97 ms | 0.91 ms | 0.75 ms | 16.74 ms | 1.83 ms | 1.82 ms | 110.55 ms | 0.67 ms | 3.56 ms |

| Engine | Sum of medians | Total rows | Peak RSS (KiB) |
|---|---:|---:|---:|
| lipan-match | 144.63 ms | 1610216 | 22080 |
| lipan-match, typos on | 211.15 ms | 1650635 | 22092 |
| nucleo-matcher | 742.33 ms | 1610211 | 15160 |
| SkimMatcherV2 | 2139.44 ms | 1610209 | 9324 |
| frizbee | 195.77 ms | 1610209 | 10364 |
| frizbee, typos on | 340.43 ms | 2525685 | 10976 |
| sublime_fuzzy | 11452.56 ms | 1610209 | 9732 |
| fzf | 2317.41 ms | 1610211 | 12528 |
| fzy | 904.78 ms | 1610209 | 17508 |
