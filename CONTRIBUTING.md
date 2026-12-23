# Contributing to lipan-match

Keep the matcher dependency-free and safe on native and WebAssembly targets.
Preserve the same scores and original character offsets when using prepared
and unprepared fields. Include a regression test with each behavior change.

Run these checks before submitting a patch.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --release --test properties
cargo check --target wasm32-unknown-unknown
cargo package
```

Contributions use MIT OR Apache-2.0. Use `git commit -s` to certify the
[Developer Certificate of Origin](https://developercertificate.org/).

## Timing a search

Run `cargo run --release --example typing` to compare rescanning and indexed
ranking over six keystrokes. To try your own paths, run
`git ls-files | cargo run --release --example typing -- --stdin`.
The example checks every result and separates initial preparation from the
median time to rank the full sequence.

## Checking file search results

After a change to matching, scoring or highlights, review the difference in
the wanted files and their highlights. The comparison needs Git, Go 1.23+
with cgo enabled and a C compiler for the upstream fzf and fzy scorers.

```sh
cd comparison
sh native/build.sh
cargo run --release --locked > results.md
git diff results.md
```

CI fails when `results.md` is out of date. Keep the queries and expected
answers as they are when a result gets worse. The [comparison notes](comparison/README.md)
list the sources of the paths and the rules.

For changes to query refinement or prepared fields, check each keystroke
against a raw rescan from `comparison/` as CI does.

```sh
cargo run --release --locked --example typos -- --stdin --dump < paths.txt > /dev/null
```

For performance measurements, use the [six-repository corpus](comparison/README.md#typing-across-six-repositories).
