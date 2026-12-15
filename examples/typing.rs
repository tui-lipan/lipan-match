//! Run `cargo run --release --example typing` to measure a six-key search
//! over a fixed collection. Optionally pipe a UTF-8 file with one label per
//! line into `cargo run --release --example typing -- --stdin`.

use lipan_match::{Matcher, SearchIndex, SearchMatch};
use std::cmp::Reverse;
use std::hint::black_box;
use std::io;
use std::sync::Arc;
use std::time::{Duration, Instant};

const KEYS: [&str; 6] = ["s", "se", "sea", "sear", "searc", "search"];

fn measure(mut run: impl FnMut()) -> Duration {
    let mut samples = [Duration::ZERO; 31];
    for time in &mut samples {
        let start = Instant::now();
        run();
        *time = start.elapsed();
    }
    samples.sort_unstable();
    samples[samples.len() / 2]
}

fn main() -> io::Result<()> {
    let labels: Vec<Arc<str>> = if std::env::args().nth(1).as_deref() == Some("--stdin") {
        io::stdin()
            .lines()
            .map(|line| line.map(Arc::from))
            .collect::<io::Result<_>>()?
    } else {
        let files = [
            "search.rs",
            "settings.rs",
            "main.rs",
            "edit.rs",
            "text.rs",
            "render.rs",
        ];
        (0..8192)
            .map(|i| Arc::from(format!("project-{i}/src/{}", files[i % files.len()])))
            .collect()
    };
    let start = Instant::now();
    let mut index = SearchIndex::new(labels.iter().cloned());
    println!("Prepared {} labels in {:?}", labels.len(), start.elapsed());

    let mut hits = Vec::new();
    let mut results = Vec::new();
    let mut rescan = |query: &str, results: &mut Vec<SearchMatch>| {
        let mut matcher = Matcher::fuzzy(query);
        results.clear();
        results.extend(labels.iter().enumerate().filter_map(|(index, text)| {
            let (score, _) = matcher.score(text, &mut hits)?;
            Some(SearchMatch { index, score })
        }));
        results.sort_by_key(|row| Reverse(row.score));
    };
    for key in KEYS {
        rescan(key, &mut results);
        assert_eq!(index.search(Matcher::fuzzy(key)), results);
        println!("{key:<6}  {:>8} matches", results.len());
    }

    let full = measure(|| {
        for key in KEYS {
            rescan(black_box(key), &mut results);
            black_box(&results);
        }
    });
    let indexed = measure(|| {
        for key in KEYS {
            black_box(index.search(Matcher::fuzzy(black_box(key))));
        }
    });
    println!("Median per sequence   full scan {full:?}   warm index {indexed:?}");
    Ok(())
}
