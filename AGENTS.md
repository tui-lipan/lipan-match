# lipan-match

This Rust library ranks commands, paths and symbols for native and WebAssembly
clients. Keep the published crate safe and dependency-free. The comparison
harness has its own Cargo workspace, dependencies and lockfile.

Before editing a file, read every `AGENTS.md` between the root and that file.

## Matcher changes

- Add a regression test for behavior changes. Check raw strings and
  `PreparedText` with both ASCII and Unicode. Scores and highlights must
  agree, including after folding expands a letter or removes an accent.
  Highlights are zero-based scalar positions in the original text.
- Use `indices` and `indices_prepared` to check highlights. The vectors passed
  to `score` and `score_prepared` are scratch space.
- When changing candidate filters or `Matcher::can_refine`, compare
  `SearchIndex` with a full rescan across query edits. Ties keep input order.
- [README.md](README.md) doubles as crate documentation. Its Rust examples
  run as doctests.

## Verification

- Follow [CONTRIBUTING.md](CONTRIBUTING.md) for the root checks and commit
  sign-off. Run `cargo package` from a clean checkout. For a focused test use
  `cargo test --test properties incremental_ranking_agrees_with_rebuilding_from_raw_fields`.
  Run the full release properties suite too. Debug builds sample fewer cases.
- For scoring, matching or highlight changes, rerun the file comparison
  from `comparison/` after building the fzf and fzy runner with
  `sh native/build.sh`. Inspect the diff in `results.md`. Keep the frozen
  paths, queries and expected answers intact. Commit intentional result
  changes. [CI](.github/workflows/ci.yml) checks this workspace separately.
- For performance claims, follow [BENCHMARKS.md](BENCHMARKS.md) and compare
  identical inputs and matching policies. Keep timings separate from the
  deterministic [results](comparison/results.md).

Report the surfaces tested, checks run and any gaps. Update instructions and
their references in the same commit as the change that makes them stale.
