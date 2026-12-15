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
