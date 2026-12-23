<h1 align="center">lipan-match</h1>

<p align="center">
  Find a command, a file or a symbol as you type, and highlight the letters that matched.
</p>

<p align="center">
  <a href="https://crates.io/crates/lipan-match">crates.io</a>
  ·
  <a href="https://docs.rs/lipan-match/latest/lipan_match/">API reference</a>
  ·
  <a href="https://github.com/tui-lipan/lipan-match/blob/main/README.md#performance">Performance</a>
  ·
  <a href="https://github.com/tui-lipan/lipan-match/actions/workflows/ci.yml">CI</a>
  ·
  <a href="https://github.com/tui-lipan/lipan-match/blob/main/README.md#license">MIT or Apache-2.0</a>
</p>

Type `opf` to find **Open file** or `cafe` to find **Café**. lipan-match ranks
short labels and tells you which characters to highlight.
It runs on native targets and WebAssembly, uses safe Rust and has no dependencies.

![The query opf ranks Open file above Open folder. Both match at character positions 0, 1 and 5.](https://raw.githubusercontent.com/tui-lipan/lipan-match/ed19aa47be76bd4d660f71910d2d5e46b98ca38e/docs/figures/example.svg)

## Search a command palette

Run `cargo add lipan-match` with Rust 1.96 or later. Build the index when the list
changes, then reuse it on every keystroke.

```rust
use lipan_match::{Matcher, SearchIndex};

let mut commands = SearchIndex::new(["Close", "Open file", "Open folder"]);
let results = commands.search(Matcher::fuzzy("opf"));
let first = results[0].index;
assert_eq!(commands.get(first).unwrap().as_str(), "Open file");
```

For `opf`, the matching characters in `Open file` are `O`, `p` and `f` at
positions 0, 1 and 5. The index returns every match, highest score first.
Equal scores keep their original order. For a narrower query the index
can search just the previous matches.
Backspacing or changing an exclusion can bring items back, so the index
rescans when needed.

## Performance

**Ranking a command palette.** These are selected measurements from tui-lipan
on Linux x86-64. Both versions prepared the query, found matches and sorted
the results. The integration also changed how it stores highlights and handles
ties, so these numbers measure the whole ranking operation.

| Query | Matches / items | With nucleo-matcher 0.3.1 | With lipan-match |
|---|---:|---:|---:|
| `git` in a small palette | 24 / 64 | 11.78 µs | **2.41 µs** |
| `094spl` in paths | 11 / 8,192 | 324.39 µs | **94.60 µs** |
| `src render` in paths | 2,048 / 8,192 | 1,535.09 µs | **462.22 µs** |
| `rs` in paths | 8,192 / 8,192 | 2,549.90 µs | **194.81 µs** |
| `cafe` in city names | 1,024 / 8,192 | 2,232.86 µs | **553.80 µs** |

![Ranking speedups range from 3.32× for src render to 13.09× for rs across the five selected queries.](https://raw.githubusercontent.com/tui-lipan/lipan-match/ed19aa47be76bd4d660f71910d2d5e46b98ca38e/docs/figures/performance.svg)

**Matching and highlighting alone.** With both libraries given prepared
labels, lipan-match was 2.06× to 13.17× faster across six queries. When
only Nucleo had prepared labels, it won three of the six. The scorers
can rank the same candidates differently. The
[file search comparison](https://github.com/tui-lipan/lipan-match/blob/main/BENCHMARKS.md#check-the-results-on-file-searches)
shows what lipan-match, Nucleo, Skim, Frizbee, sublime_fuzzy, fzf and fzy
find, miss and highlight.

**Typing into a fixed list.** Over 8,192 paths, typing `search` one letter
at a time took **0.85 ms** with a warm index and **1.41 ms** with six full
rescans. Preparing the index took another 0.29 ms. Try the
[standalone benchmark](https://github.com/tui-lipan/lipan-match/blob/main/BENCHMARKS.md) with your own paths.

## Highlight the original text

For a stream of results, compile one query and reuse the output buffer.
Offsets count **Unicode scalar values** in the original string, starting at
zero. Use them with `chars().enumerate()`. A single letter can match several
query characters.

```rust
use lipan_match::Matcher;

let mut matcher = Matcher::fuzzy("strasse");
let mut hits = Vec::new();
assert!(matcher.indices("Straße", &mut hits).is_some());
assert_eq!(hits, [0, 1, 2, 3, 4, 5]);
assert!(matcher.indices("Road", &mut hits).is_none());
assert!(hits.is_empty());
```

When you already own the collection and its ordering, prepare each field
with `PreparedText::new` and call `indices_prepared` to reuse its folded text.
For ranking, `score_prepared` uses cached character positions on ASCII labels
of 32–128 bytes for case-insensitive fuzzy terms up to 16 bytes. The masks
use 56, 84 or 112 bytes per label, plus shared allocation overhead.
Unicode labels cache the folded text and record where offsets change
after a letter expands or a combining mark joins the preceding letter.
Compare scores within the same query.

## Search paths

`Matcher::fuzzy` treats spaces as term separators. Every term must match in
the same field. Escape a literal space with `\ `. When scores would otherwise
tie, adjacent path components get a small preference. For example,
`core flags mod` favors `crates/core/flags/mod.rs` over
`crates/core/flags/doc/mod.rs`.

Choose `Matcher::explorer` when you want these extra operators.

| Query | Match |
|---|---|
| `^src/` | Paths starting with `src/` |
| `.rs$` | Paths ending in `.rs` |
| `^main.rs$` | The whole label `main.rs` |
| `'render` | The consecutive letters `render` |
| `^src/ .rs$ !test` | Rust files under `src/` whose paths omit `test` |

```rust
use lipan_match::{Matcher, SearchIndex};

let mut files = SearchIndex::new(["src/app.rs", "src/tests.rs", "README.md"]);
let matches = files.search(Matcher::explorer("^src/ .rs$ !test"));
assert_eq!(matches.len(), 1);
assert_eq!(matches[0].index, 0);
```

## Control how forgiving a search is

- **Case.** An uppercase letter makes its term case-sensitive. Use
  `Matcher::new` to set the case policy, accent handling and match mode.
- **Accents.** Plain terms fold common Latin and Greek accents. Accented
  terms keep their accents. Folding covers common decomposed forms, ligatures
  and case expansions. It implements a subset of Unicode normalization.
- **Typos.** Opt in with `Matcher::fuzzy("serach").typo_tolerance(true)`.
  Each positive fuzzy term of 4–64 folded characters may match a contiguous
  span with one substitution, adjacent swap or extra query character.
  Ordinary subsequences already allow missing letters. A swap that corrects
  a filename or stem (such as `serach` in `src/search.rs`) can outrank
  scattered matches. Literal runs still score higher.

## Documentation

- [The benchmark guide](https://github.com/tui-lipan/lipan-match/blob/main/BENCHMARKS.md) separates ranking, highlighting and index preparation.
- [Typing example](https://github.com/tui-lipan/lipan-match/blob/main/examples/typing.rs) shows how to verify every result against a full rescan.
- [Contributing](https://github.com/tui-lipan/lipan-match/blob/main/CONTRIBUTING.md) covers native and WebAssembly checks.

## License

Use lipan-match under either the [MIT license](https://github.com/tui-lipan/lipan-match/blob/main/LICENSE-MIT)
or the [Apache License 2.0](https://github.com/tui-lipan/lipan-match/blob/main/LICENSE-APACHE).
