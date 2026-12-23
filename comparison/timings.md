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
| `main.rs` | 1.11 µs | 4.98 µs | 7.62 µs | 15.52 µs | 2.41 µs | 6.45 µs | 221.27 µs | 15.92 µs | 3.60 µs |
| `hiargs` | 1.07 µs | 3.80 µs | 9.12 µs | 17.95 µs | 2.52 µs | 5.62 µs | 214.27 µs | 25.47 µs | 4.53 µs |
| `changelog` | 0.82 µs | 2.65 µs | 7.90 µs | 15.91 µs | 2.46 µs | 3.93 µs | 264.22 µs | 25.55 µs | 4.25 µs |
| `sherlock.gz` | 0.58 µs | 1.74 µs | 8.83 µs | 17.32 µs | 2.73 µs | 4.63 µs | 332.97 µs | 21.15 µs | 5.10 µs |
| `mmap` | 1.50 µs | 7.42 µs | 7.48 µs | 17.46 µs | 2.08 µs | 3.79 µs | 136.66 µs | 15.04 µs | 3.90 µs |
| `linebuf` | 0.77 µs | 2.31 µs | 7.82 µs | 15.42 µs | 2.23 µs | 3.30 µs | 211.67 µs | 16.45 µs | 4.21 µs |
| `hypal` | 0.70 µs | 2.59 µs | 7.19 µs | 14.85 µs | 1.80 µs | 3.27 µs | 152.88 µs | 16.83 µs | 2.83 µs |
| `deftypes` | 0.70 µs | 1.85 µs | 6.32 µs | 14.98 µs | 2.04 µs | 2.82 µs | 203.98 µs | 13.57 µs | 2.84 µs |
| `nonmatch` | 0.98 µs | 3.06 µs | 7.83 µs | 17.76 µs | 2.49 µs | 3.34 µs | 215.65 µs | 19.51 µs | 3.86 µs |
| `relcheck` | 0.79 µs | 3.03 µs | 9.08 µs | 16.18 µs | 2.46 µs | 3.93 µs | 289.45 µs | 22.39 µs | 5.33 µs |
| `printer/json` | 0.77 µs | 2.42 µs | 7.07 µs | 17.02 µs | 2.79 µs | 4.31 µs | 278.78 µs | 14.81 µs | 3.96 µs |
| `globset lib` | 2.19 µs | 3.79 µs | 7.97 µs | 19.72 µs | 3.54 µs | 4.72 µs | 227.81 µs | 16.41 µs | 6.06 µs |
| `searcher mod.rs` | 2.32 µs | 9.36 µs | 17.37 µs | 41.71 µs | 7.33 µs | 12.69 µs | 453.83 µs | 46.85 µs | 16.41 µs |
| `core flags mod` | 1.44 µs | 4.13 µs | 17.95 µs | 46.05 µs | 7.22 µs | 15.08 µs | 311.67 µs | 39.64 µs | 14.71 µs |
| `test util` | 6.58 µs | 20.72 µs | 32.44 µs | 89.06 µs | 9.94 µs | 17.33 µs | 501.66 µs | 72.99 µs | 26.17 µs |
| `special characters safe.json` | 1.59 µs | 5.28 µs | 9.01 µs | 20.75 µs | 5.57 µs | 10.16 µs | 293.56 µs | 21.65 µs | 9.12 µs |
| `line-buffer` | 0.72 µs | 2.17 µs | 7.42 µs | 16.14 µs | 2.49 µs | 3.39 µs | 247.03 µs | 16.65 µs | 4.10 µs |
| `flags\mod.rs` | 0.59 µs | 1.62 µs | 6.46 µs | 15.98 µs | 2.33 µs | 3.56 µs | 246.31 µs | 13.33 µs | 2.75 µs |
| `serach.rs` | 3.00 µs | 6.88 µs | 9.71 µs | 21.34 µs | 3.83 µs | 10.38 µs | 365.07 µs | 33.28 µs | 8.86 µs |
| `gitingore` | 1.11 µs | 3.40 µs | 7.56 µs | 16.20 µs | 2.47 µs | 3.56 µs | 224.58 µs | 16.28 µs | 3.43 µs |
| `hyperlnik` | 0.65 µs | 1.60 µs | 7.88 µs | 15.26 µs | 2.15 µs | 2.81 µs | 214.85 µs | 17.31 µs | 2.80 µs |
| `cargo.tmol` | 1.41 µs | 3.92 µs | 7.79 µs | 17.32 µs | 2.70 µs | 5.53 µs | 326.18 µs | 26.22 µs | 6.20 µs |
| `escepe` | 3.24 µs | 12.86 µs | 11.21 µs | 25.46 µs | 3.94 µs | 12.08 µs | 308.98 µs | 31.49 µs | 9.64 µs |
| `decommpress` | 0.80 µs | 2.55 µs | 6.34 µs | 15.48 µs | 2.27 µs | 3.36 µs | 229.65 µs | 13.73 µs | 2.80 µs |
| `overides` | 0.72 µs | 2.28 µs | 6.56 µs | 15.17 µs | 2.10 µs | 3.09 µs | 210.09 µs | 13.80 µs | 2.95 µs |
| `sumary.rs` | 0.82 µs | 2.61 µs | 6.56 µs | 16.66 µs | 2.44 µs | 3.33 µs | 266.42 µs | 22.00 µs | 4.04 µs |
| `regresion` | 1.71 µs | 3.96 µs | 9.93 µs | 21.04 µs | 3.33 µs | 5.28 µs | 330.21 µs | 26.79 µs | 7.16 µs |
| `hyprelnik` | 0.64 µs | 1.43 µs | 7.83 µs | 15.47 µs | 2.16 µs | 2.61 µs | 214.98 µs | 17.19 µs | 2.76 µs |
| `miserables` | 1.05 µs | 2.90 µs | 6.67 µs | 16.33 µs | 2.59 µs | 3.70 µs | 240.94 µs | 14.97 µs | 3.84 µs |
| `misérables` | 4.04 µs | 8.92 µs | 5.16 µs | 16.46 µs | 3.42 µs | 5.66 µs | 246.18 µs | 5.09 µs | 3.34 µs |
| `voila` | 0.95 µs | 2.80 µs | 6.87 µs | 16.08 µs | 1.87 µs | 2.90 µs | 147.62 µs | 13.54 µs | 2.82 µs |
| `strasse` | 4.76 µs | 8.35 µs | 10.48 µs | 26.51 µs | 3.93 µs | 7.80 µs | 319.61 µs | 34.25 µs | 9.25 µs |
| `begraenset` | 0.84 µs | 3.16 µs | 7.18 µs | 15.27 µs | 2.20 µs | 3.90 µs | 248.27 µs | 20.18 µs | 2.86 µs |
| `begrænset` | 0.95 µs | 3.20 µs | 5.76 µs | 15.73 µs | 3.27 µs | 5.67 µs | 233.42 µs | 5.28 µs | 3.32 µs |
| `βαρβαροι` | 0.93 µs | 1.54 µs | 5.81 µs | 15.84 µs | 4.68 µs | 5.55 µs | 129.98 µs | 5.40 µs | 2.06 µs |
| `heilstatten.png` | 1.14 µs | 2.44 µs | 7.62 µs | 16.87 µs | 3.56 µs | 6.50 µs | 291.35 µs | 25.12 µs | 3.89 µs |
| `ancien regime` | 1.80 µs | 7.99 µs | 8.52 µs | 17.95 µs | 3.44 µs | 11.61 µs | 225.00 µs | 19.43 µs | 6.36 µs |
| `umlaut` | 1.23 µs | 3.78 µs | 7.70 µs | 15.67 µs | 2.09 µs | 3.24 µs | 177.60 µs | 17.65 µs | 3.31 µs |
| `汉语.txt` | 0.82 µs | 2.12 µs | 5.98 µs | 15.08 µs | 2.99 µs | 3.57 µs | 140.09 µs | 4.69 µs | 2.44 µs |

| Engine | Mean per query | Total rows | Peak RSS (KiB) |
|---|---:|---:|---:|
| lipan-match | 1.48 µs | 117 | 3464 |
| lipan-match, typos on | 4.40 µs | 158 | 3456 |
| nucleo-matcher | 8.82 µs | 114 | 3456 |
| SkimMatcherV2 | 20.43 µs | 109 | 3376 |
| frizbee | 3.23 µs | 109 | 4144 |
| frizbee, typos on | 5.75 µs | 494 | 4080 |
| sublime_fuzzy | 253.71 µs | 109 | 3408 |
| fzf | 20.97 µs | 114 | 5804 |
| fzy | 5.59 µs | 109 | 4980 |

## 105 keystrokes over 59,553 paths

Each of the 12 rows adds up every prefix of the displayed query, including
the keystroke for a space (trailing whitespace is trimmed). Each prefix gets
one warm-up and one measured full scan per process. The table shows the
median of three process totals per sequence. No previous results are reused.
This corpus has no hand-labeled targets.

| Query | lipan-match | lipan-match, typos on | nucleo-matcher | SkimMatcherV2 | frizbee | frizbee, typos on | sublime_fuzzy | fzf | fzy |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `serach.rs` | 16.28 ms | 22.58 ms | 74.31 ms | 208.75 ms | 18.82 ms | 32.22 ms | 1369.33 ms | 266.51 ms | 98.90 ms |
| `gitingore` | 12.80 ms | 17.75 ms | 37.92 ms | 124.66 ms | 12.30 ms | 23.99 ms | 691.14 ms | 138.73 ms | 59.10 ms |
| `core flags mod` | 21.60 ms | 37.09 ms | 207.12 ms | 526.30 ms | 44.41 ms | 69.05 ms | 2453.58 ms | 563.72 ms | 202.33 ms |
| `main.rs` | 9.15 ms | 12.66 ms | 28.66 ms | 101.26 ms | 9.67 ms | 17.09 ms | 475.46 ms | 99.96 ms | 49.60 ms |
| `strasse` | 17.20 ms | 20.66 ms | 81.68 ms | 214.32 ms | 20.63 ms | 28.91 ms | 1052.23 ms | 240.75 ms | 103.13 ms |
| `βαρβαροι` | 1.08 ms | 1.89 ms | 1.97 ms | 43.56 ms | 4.81 ms | 6.48 ms | 312.33 ms | 1.84 ms | 8.81 ms |
| `汉语.txt` | 2.67 ms | 2.71 ms | 1.50 ms | 32.03 ms | 3.53 ms | 4.58 ms | 255.23 ms | 1.40 ms | 6.59 ms |
| `mian.go` | 8.66 ms | 12.24 ms | 27.78 ms | 97.38 ms | 9.48 ms | 17.05 ms | 453.73 ms | 97.46 ms | 46.95 ms |
| `package.json` | 8.20 ms | 15.12 ms | 40.08 ms | 140.34 ms | 14.27 ms | 23.18 ms | 960.83 ms | 175.06 ms | 64.66 ms |
| `vite config` | 16.89 ms | 28.76 ms | 128.53 ms | 334.39 ms | 27.26 ms | 50.07 ms | 1406.40 ms | 358.56 ms | 127.34 ms |
| `extensoin.ts` | 13.53 ms | 24.29 ms | 67.25 ms | 203.40 ms | 18.96 ms | 45.15 ms | 1491.33 ms | 272.70 ms | 86.15 ms |
| `テスト` | 0.85 ms | 0.82 ms | 0.72 ms | 16.24 ms | 1.72 ms | 1.73 ms | 104.66 ms | 0.64 ms | 3.34 ms |

| Engine | Sum of medians | Total rows | Peak RSS (KiB) |
|---|---:|---:|---:|
| lipan-match | 128.90 ms | 1610216 | 25452 |
| lipan-match, typos on | 196.56 ms | 1650635 | 25652 |
| nucleo-matcher | 697.51 ms | 1610211 | 14940 |
| SkimMatcherV2 | 2042.62 ms | 1610209 | 9136 |
| frizbee | 185.87 ms | 1610209 | 10264 |
| frizbee, typos on | 319.49 ms | 2525685 | 11140 |
| sublime_fuzzy | 11026.24 ms | 1610209 | 9536 |
| fzf | 2217.32 ms | 1610211 | 12536 |
| fzy | 856.91 ms | 1610209 | 17572 |
