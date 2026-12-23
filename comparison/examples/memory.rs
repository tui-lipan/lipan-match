//! Measure resident memory added by a prepared index on Linux. Feed one
//! UTF-8 label per line and use a fresh process for each measurement.
use lipan_match::{PreparedText, SearchIndex};
use std::hint::black_box;
use std::io;
use std::sync::Arc;
use std::time::Instant;

fn resident_kib() -> io::Result<i64> {
    std::fs::read_to_string("/proc/self/status")?
        .lines()
        .find_map(|line| line.strip_prefix("VmRSS:"))
        .and_then(|value| value.split_whitespace().next()?.parse().ok())
        .ok_or_else(|| io::Error::other("missing VmRSS in /proc/self/status"))
}

fn main() -> io::Result<()> {
    let labels: Vec<Arc<str>> = io::stdin()
        .lines()
        .map(|line| line.map(Arc::from))
        .collect::<io::Result<_>>()?;
    if labels.is_empty() {
        return Err(io::Error::other("expected at least one label"));
    }
    let before = resident_kib()?;
    let start = Instant::now();
    let index = SearchIndex::new(labels.iter().cloned());
    let elapsed = start.elapsed();
    let after = resident_kib()?;
    black_box((&labels, &index));
    println!(
        "{} labels, {} bytes per PreparedText before shared allocations",
        labels.len(),
        size_of::<PreparedText>()
    );
    println!(
        "RSS before {before} KiB, after {after} KiB, added {} KiB in {elapsed:?}",
        after - before
    );
    Ok(())
}
