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
| `main.rs` | 1.07 µs | 5.95 µs | 7.30 µs | 14.98 µs | 2.36 µs | 6.23 µs | 215.87 µs | 15.06 µs | 3.51 µs |
| `hiargs` | 1.15 µs | 4.72 µs | 8.69 µs | 17.28 µs | 2.47 µs | 5.41 µs | 209.06 µs | 24.65 µs | 4.30 µs |
| `changelog` | 0.79 µs | 3.45 µs | 7.55 µs | 15.25 µs | 2.38 µs | 3.74 µs | 254.20 µs | 24.79 µs | 4.07 µs |
| `sherlock.gz` | 0.56 µs | 1.52 µs | 8.44 µs | 16.73 µs | 2.66 µs | 4.48 µs | 323.43 µs | 20.39 µs | 4.98 µs |
| `mmap` | 1.37 µs | 9.24 µs | 7.21 µs | 16.47 µs | 2.00 µs | 3.71 µs | 129.39 µs | 14.38 µs | 3.81 µs |
| `linebuf` | 0.68 µs | 4.02 µs | 7.53 µs | 14.72 µs | 2.18 µs | 3.12 µs | 198.84 µs | 15.72 µs | 4.08 µs |
| `hypal` | 0.67 µs | 3.39 µs | 6.93 µs | 14.32 µs | 1.74 µs | 3.16 µs | 149.28 µs | 16.41 µs | 2.76 µs |
| `deftypes` | 0.64 µs | 1.73 µs | 6.06 µs | 14.30 µs | 1.98 µs | 2.71 µs | 203.79 µs | 13.49 µs | 2.79 µs |
| `nonmatch` | 0.94 µs | 3.78 µs | 7.51 µs | 16.77 µs | 2.39 µs | 3.24 µs | 214.23 µs | 18.62 µs | 3.77 µs |
| `relcheck` | 0.78 µs | 3.91 µs | 8.73 µs | 15.51 µs | 2.30 µs | 3.78 µs | 286.07 µs | 21.44 µs | 5.13 µs |
| `printer/json` | 0.73 µs | 2.16 µs | 6.78 µs | 16.53 µs | 2.65 µs | 4.08 µs | 272.39 µs | 14.39 µs | 3.75 µs |
| `globset lib` | 2.11 µs | 3.75 µs | 7.65 µs | 19.03 µs | 3.40 µs | 4.54 µs | 222.30 µs | 15.94 µs | 5.73 µs |
| `searcher mod.rs` | 2.32 µs | 8.53 µs | 16.69 µs | 40.17 µs | 7.05 µs | 12.20 µs | 442.39 µs | 45.16 µs | 15.67 µs |
| `core flags mod` | 1.53 µs | 4.04 µs | 17.31 µs | 43.88 µs | 6.90 µs | 14.63 µs | 300.96 µs | 38.65 µs | 14.51 µs |
| `test util` | 7.80 µs | 23.51 µs | 31.11 µs | 85.69 µs | 9.65 µs | 16.98 µs | 486.04 µs | 70.76 µs | 25.87 µs |
| `special characters safe.json` | 1.55 µs | 4.61 µs | 8.72 µs | 20.16 µs | 5.45 µs | 9.91 µs | 285.22 µs | 21.14 µs | 8.91 µs |
| `line-buffer` | 0.67 µs | 1.92 µs | 7.14 µs | 15.60 µs | 2.39 µs | 3.35 µs | 243.26 µs | 16.38 µs | 3.96 µs |
| `flags\mod.rs` | 0.56 µs | 1.47 µs | 6.27 µs | 15.43 µs | 2.19 µs | 3.39 µs | 241.69 µs | 12.96 µs | 2.62 µs |
| `serach.rs` | 3.21 µs | 8.84 µs | 9.37 µs | 20.52 µs | 3.74 µs | 10.12 µs | 351.73 µs | 31.97 µs | 8.21 µs |
| `gitingore` | 1.11 µs | 3.51 µs | 7.23 µs | 15.50 µs | 2.45 µs | 3.54 µs | 220.20 µs | 15.89 µs | 3.31 µs |
| `hyperlnik` | 0.61 µs | 1.39 µs | 7.55 µs | 14.72 µs | 2.10 µs | 2.67 µs | 210.71 µs | 16.64 µs | 2.69 µs |
| `cargo.tmol` | 1.46 µs | 4.60 µs | 7.48 µs | 16.92 µs | 2.62 µs | 5.30 µs | 317.45 µs | 25.24 µs | 6.03 µs |
| `escepe` | 3.57 µs | 14.56 µs | 10.82 µs | 24.72 µs | 3.81 µs | 11.82 µs | 298.83 µs | 30.33 µs | 9.19 µs |
| `decommpress` | 0.75 µs | 2.69 µs | 6.12 µs | 14.92 µs | 2.14 µs | 3.18 µs | 229.14 µs | 13.10 µs | 2.71 µs |
| `overides` | 0.69 µs | 2.22 µs | 6.28 µs | 14.72 µs | 2.04 µs | 2.95 µs | 209.30 µs | 13.44 µs | 2.91 µs |
| `sumary.rs` | 0.78 µs | 2.51 µs | 6.33 µs | 16.08 µs | 2.36 µs | 3.19 µs | 261.25 µs | 21.78 µs | 4.04 µs |
| `regresion` | 1.83 µs | 5.17 µs | 9.43 µs | 20.18 µs | 3.18 µs | 5.10 µs | 321.31 µs | 25.95 µs | 6.87 µs |
| `hyprelnik` | 0.59 µs | 1.28 µs | 7.53 µs | 14.73 µs | 2.08 µs | 2.51 µs | 214.10 µs | 16.54 µs | 2.63 µs |
| `miserables` | 0.95 µs | 2.97 µs | 6.47 µs | 15.78 µs | 2.46 µs | 3.46 µs | 237.71 µs | 14.74 µs | 3.52 µs |
| `misérables` | 3.73 µs | 8.33 µs | 5.04 µs | 16.00 µs | 3.27 µs | 5.54 µs | 240.97 µs | 4.97 µs | 3.19 µs |
| `voila` | 0.98 µs | 3.32 µs | 6.75 µs | 15.38 µs | 1.79 µs | 2.86 µs | 142.04 µs | 13.15 µs | 2.71 µs |
| `strasse` | 5.03 µs | 12.05 µs | 10.01 µs | 25.67 µs | 3.89 µs | 7.53 µs | 310.51 µs | 33.50 µs | 9.10 µs |
| `begraenset` | 0.85 µs | 3.57 µs | 6.87 µs | 14.48 µs | 2.12 µs | 3.74 µs | 242.34 µs | 19.53 µs | 2.75 µs |
| `begrænset` | 0.94 µs | 3.66 µs | 5.54 µs | 15.21 µs | 3.16 µs | 5.49 µs | 226.17 µs | 5.21 µs | 3.15 µs |
| `βαρβαροι` | 0.89 µs | 1.41 µs | 5.58 µs | 15.42 µs | 4.57 µs | 5.37 µs | 126.90 µs | 5.23 µs | 1.98 µs |
| `heilstatten.png` | 1.08 µs | 2.33 µs | 7.38 µs | 16.13 µs | 3.40 µs | 6.11 µs | 289.23 µs | 24.21 µs | 3.62 µs |
| `ancien regime` | 1.77 µs | 9.05 µs | 8.17 µs | 17.55 µs | 3.34 µs | 11.22 µs | 219.61 µs | 18.66 µs | 6.45 µs |
| `umlaut` | 1.34 µs | 5.76 µs | 7.41 µs | 15.06 µs | 1.99 µs | 3.13 µs | 172.80 µs | 17.02 µs | 3.33 µs |
| `汉语.txt` | 0.82 µs | 1.91 µs | 5.85 µs | 14.60 µs | 2.89 µs | 3.47 µs | 136.86 µs | 4.56 µs | 2.35 µs |

| Engine | Mean per query | Total rows | Peak RSS (KiB) |
|---|---:|---:|---:|
| lipan-match | 1.51 µs | 117 | 3744 |
| lipan-match, typos on | 4.94 µs | 158 | 3716 |
| nucleo-matcher | 8.48 µs | 114 | 3716 |
| SkimMatcherV2 | 19.67 µs | 109 | 3664 |
| frizbee | 3.12 µs | 109 | 3976 |
| frizbee, typos on | 5.56 µs | 494 | 4236 |
| sublime_fuzzy | 247.63 µs | 109 | 3800 |
| fzf | 20.31 µs | 114 | 5796 |
| fzy | 5.41 µs | 109 | 4992 |

## 105 keystrokes over 59,553 paths

Each of the 12 rows adds up every prefix of the displayed query, including
the keystroke for a space (trailing whitespace is trimmed). Each prefix gets
one warm-up and one measured full scan per process. The table shows the
median of three process totals per sequence. No previous results are reused.
This corpus has no hand-labeled targets.

| Query | lipan-match | lipan-match, typos on | nucleo-matcher | SkimMatcherV2 | frizbee | frizbee, typos on | sublime_fuzzy | fzf | fzy |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `serach.rs` | 33.83 ms | 62.77 ms | 76.28 ms | 210.92 ms | 19.05 ms | 32.67 ms | 1379.85 ms | 269.78 ms | 100.46 ms |
| `gitingore` | 22.70 ms | 46.58 ms | 38.74 ms | 125.98 ms | 12.47 ms | 24.12 ms | 687.76 ms | 139.60 ms | 59.97 ms |
| `core flags mod` | 50.48 ms | 92.21 ms | 210.52 ms | 530.86 ms | 45.66 ms | 69.71 ms | 2443.55 ms | 567.28 ms | 205.63 ms |
| `main.rs` | 17.41 ms | 32.77 ms | 29.07 ms | 102.35 ms | 9.79 ms | 17.37 ms | 474.88 ms | 101.01 ms | 50.45 ms |
| `strasse` | 36.86 ms | 55.01 ms | 82.93 ms | 216.12 ms | 20.47 ms | 28.91 ms | 1036.98 ms | 241.50 ms | 105.30 ms |
| `βαρβαροι` | 1.08 ms | 1.79 ms | 1.98 ms | 44.15 ms | 4.87 ms | 6.56 ms | 314.40 ms | 1.83 ms | 8.95 ms |
| `汉语.txt` | 2.68 ms | 2.59 ms | 1.51 ms | 32.70 ms | 3.58 ms | 4.65 ms | 257.92 ms | 1.39 ms | 6.74 ms |
| `mian.go` | 16.85 ms | 32.20 ms | 28.25 ms | 98.57 ms | 9.57 ms | 17.33 ms | 455.46 ms | 97.84 ms | 47.85 ms |
| `package.json` | 14.05 ms | 34.29 ms | 40.70 ms | 141.30 ms | 14.41 ms | 23.41 ms | 964.66 ms | 174.90 ms | 65.89 ms |
| `vite config` | 42.09 ms | 90.64 ms | 130.45 ms | 336.56 ms | 27.65 ms | 51.00 ms | 1420.27 ms | 361.00 ms | 129.04 ms |
| `extensoin.ts` | 23.21 ms | 69.06 ms | 68.46 ms | 205.48 ms | 19.06 ms | 45.61 ms | 1520.15 ms | 273.89 ms | 87.63 ms |
| `テスト` | 0.82 ms | 0.79 ms | 0.73 ms | 16.14 ms | 1.73 ms | 1.74 ms | 105.15 ms | 0.65 ms | 3.38 ms |

| Engine | Sum of medians | Total rows | Peak RSS (KiB) |
|---|---:|---:|---:|
| lipan-match | 262.08 ms | 1610216 | 17296 |
| lipan-match, typos on | 520.70 ms | 1650635 | 17468 |
| nucleo-matcher | 709.62 ms | 1610211 | 15100 |
| SkimMatcherV2 | 2061.13 ms | 1610209 | 9364 |
| frizbee | 188.30 ms | 1610209 | 10296 |
| frizbee, typos on | 323.08 ms | 2525685 | 11252 |
| sublime_fuzzy | 11061.04 ms | 1610209 | 9832 |
| fzf | 2230.68 ms | 1610211 | 12536 |
| fzy | 871.28 ms | 1610209 | 17572 |
