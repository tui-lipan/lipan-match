//! Replay typing on the repeated comparison paths or a UTF-8 list from stdin.
//! Use --dump to compare every ranked row and its highlights across builds.
use lipan_match::{Matcher, SearchIndex, SearchMatch};
use std::cmp::Reverse;
use std::hint::black_box;
use std::io;
use std::time::{Duration, Instant};

const QUERIES: [&str; 7] = [
    "serach.rs",
    "gitingore",
    "core flags mod",
    "main.rs",
    "strasse",
    "βαρβαροι",
    "汉语.txt",
];

const EXTRA_QUERIES: [&str; 5] = [
    "mian.go",
    "package.json",
    "vite config",
    "extensoin.ts",
    "テスト",
];

// Check the whole ranking against an independent rescan before writing
// the prepared highlights in rank order for comparison across builds.
fn dump_rows(index: &mut SearchIndex, key: &str, matcher: impl Fn(&str) -> Matcher) {
    let mut reference = matcher(key);
    let mut raw = vec![];
    let mut prepared = vec![];
    let mut expected = vec![];
    for (i, field) in (0..).map_while(|i| index.get(i)).enumerate() {
        let score = reference.indices(field.as_str(), &mut raw);
        assert_eq!(reference.indices_prepared(field, &mut prepared), score);
        assert_eq!(raw, prepared, "{key} in {}", field.as_str());
        if let Some(score) = score {
            expected.push(SearchMatch { index: i, score });
        }
    }
    expected.sort_by_key(|row| Reverse(row.score));
    assert_eq!(index.search(matcher(key)), expected, "{key}");
    for row in expected {
        let field = index.get(row.index).unwrap();
        reference.indices_prepared(field, &mut prepared);
        println!("{key}\t{}\t{}\t{prepared:?}", row.index, row.score);
    }
}

fn main() -> io::Result<()> {
    let (mut dump, mut stdin, mut typos) = (false, false, true);
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--dump" => dump = true,
            "--stdin" => stdin = true,
            "--defaults" => typos = false,
            other => panic!("unknown argument {other}"),
        }
    }
    let matcher = |key: &str| Matcher::fuzzy(key).typo_tolerance(typos);
    let mut queries = QUERIES.to_vec();
    let mut index = if stdin {
        let paths = io::stdin().lines().collect::<io::Result<Vec<_>>>()?;
        if paths.is_empty() {
            return Err(io::Error::other("expected a UTF-8 path per line"));
        }
        queries.extend(EXTRA_QUERIES);
        SearchIndex::new(paths)
    } else {
        SearchIndex::new((0..36).flat_map(|i| {
            include_str!("../paths.txt")
                .lines()
                .map(move |path| format!("repo-{i}/{path}"))
        }))
    };
    for query in queries {
        let keys: Vec<_> = query
            .char_indices()
            .map(|(i, c)| &query[..i + c.len_utf8()])
            .collect();
        if dump {
            for key in keys {
                dump_rows(&mut index, key, matcher);
            }
            continue;
        }
        // Warm the index before timing. The first key cannot refine
        // the complete query from the previous repetition.
        for &key in &keys {
            index.search(matcher(key));
        }
        let mut samples = [Duration::ZERO; 31];
        for sample in &mut samples {
            let start = Instant::now();
            for &key in &keys {
                black_box(index.search(matcher(black_box(key))));
            }
            *sample = start.elapsed();
        }
        samples.sort_unstable();
        println!("{query}\t{:?}", samples[samples.len() / 2]);
    }
    Ok(())
}
