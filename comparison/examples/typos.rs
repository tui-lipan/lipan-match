//! Type into a larger version of the file comparison. Use --dump to compare
//! every ranked row and its highlights across builds with the same policy.
use lipan_match::{Matcher, SearchIndex, SearchMatch};
use std::cmp::Reverse;
use std::hint::black_box;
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

fn matcher(key: &str) -> Matcher {
    Matcher::fuzzy(key).typo_tolerance(true)
}

// Check the whole ranking against an independent rescan before writing
// the prepared highlights in rank order for comparison across builds.
fn dump_rows(index: &mut SearchIndex, key: &str) {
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

fn main() {
    let dump = match std::env::args().nth(1).as_deref() {
        None => false,
        Some("--dump") => true,
        Some(other) => panic!("unknown argument {other}"),
    };
    let paths = (0..36).flat_map(|i| {
        include_str!("../paths.txt")
            .lines()
            .map(move |path| format!("repo-{i}/{path}"))
    });
    let mut index = SearchIndex::new(paths);
    for query in QUERIES {
        let keys: Vec<_> = query
            .char_indices()
            .map(|(i, c)| &query[..i + c.len_utf8()])
            .collect();
        if dump {
            for key in keys {
                dump_rows(&mut index, key);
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
}
