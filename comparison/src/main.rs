//! Rank the same file searches with nucleo-matcher and lipan-match.
//! `cargo run --release --locked` prints results.md. Add `-- --time` for timings.

use std::cmp::Reverse;
use std::hint::black_box;
use std::process::Command;
use std::time::Instant;

use lipan_match::PreparedText;
use nucleo_matcher::pattern::{AtomKind, CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher as Nucleo, Utf32String};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
use unicode_segmentation::UnicodeSegmentation;

const ENGINES: [&str; 3] = ["nucleo-matcher", "lipan-match", "lipan-match, typos on"];
const KINDS: [&str; 5] = ["name", "short", "separator", "typo", "accent"];
const TOP: usize = 3;
const PROCESSES: usize = 5;
const ROUNDS: usize = 31;
const PASSES: usize = 10;

type Hits = Vec<(usize, u32)>;

struct Case {
    kind: &'static str,
    query: &'static str,
    /// Path index and expected highlight, most wanted first.
    wanted: Vec<(usize, Vec<u32>)>,
}

struct Corpus {
    paths: Vec<&'static str>,
    cases: Vec<Case>,
    nucleo_fields: Vec<Utf32String>,
    lipan_fields: Vec<PreparedText>,
    nucleo: Nucleo,
    buffer: Vec<u32>,
}

/// Remove the brackets from an expected result and return the marked offsets.
fn unmark(marked: &str) -> (String, Vec<u32>) {
    let (mut text, mut hits, mut inside, mut offset) = (String::new(), vec![], false, 0);
    for c in marked.chars() {
        match c {
            '[' => inside = true,
            ']' => inside = false,
            _ => {
                if inside && !is_combining_mark(c) {
                    hits.push(offset);
                }
                text.push(c);
                offset += 1;
            }
        }
    }
    (text, hits)
}

fn mark(text: &str, hits: &[u32]) -> String {
    let mut out = String::new();
    let mut open = false;
    for (i, c) in (0..).zip(text.chars()) {
        let hit = hits.contains(&i) || (open && is_combining_mark(c));
        if hit != open {
            out.push(if hit { '[' } else { ']' });
            open = hit;
        }
        out.push(c);
    }
    if open {
        out.push(']');
    }
    out
}

/// Fold with Unicode tables that neither matcher uses.
fn fold(text: &str) -> Vec<char> {
    let text = text.to_lowercase().replace('ß', "ss").replace('æ', "ae");
    text.replace('ø', "o")
        .nfkd()
        .filter(|&c| !is_combining_mark(c))
        .collect()
}

fn subsequence(needle: &[char], hay: &[char]) -> bool {
    let mut hay = hay.iter();
    needle.iter().all(|n| hay.any(|c| c == n))
}

/// Whether one substitution, adjacent swap or removed letter turns `term` into `text`.
fn one_edit(term: &[char], text: &[char]) -> bool {
    let same = term.iter().zip(text).take_while(|(a, b)| a == b).count();
    let (a, b) = (&term[same..], &text[same..]);
    match (a, b) {
        ([_, rest @ ..], b) if rest == b => true,
        ([x, y, a @ ..], [p, q, b @ ..]) if x == q && y == p && a == b => true,
        ([_, a @ ..], [_, b @ ..]) => a == b,
        _ => false,
    }
}

/// Every term must be spelled by the highlighted letters, with none left over.
fn spells(query: &str, path: &str, hits: &[u32], typos: bool) -> bool {
    let chars: Vec<char> = path.chars().collect();
    let marked: String = hits.iter().map(|&i| chars[i as usize]).collect();
    let marked = fold(&marked);
    let terms: Vec<_> = query.split(' ').map(fold).collect();
    hits.len() <= terms.iter().map(Vec::len).sum()
        && terms.iter().all(|term| {
            subsequence(term, &marked)
                || typos
                    && (term.len() - 1..=term.len())
                        .any(|n| marked.windows(n).any(|text| one_edit(term, text)))
        })
}

impl Corpus {
    fn load() -> Self {
        let paths: Vec<_> = include_str!("../paths.txt").lines().collect();
        let cases = include_str!("../queries.tsv").lines().map(|line| {
            let mut fields = line.split('\t');
            let kind = fields.next().unwrap();
            assert!(KINDS.contains(&kind), "{line}");
            let query = fields.next().unwrap();
            let wanted: Vec<_> = fields
                .map(|marked| {
                    let (path, hits) = unmark(marked);
                    let index = paths.iter().position(|p| *p == path).expect(marked);
                    (index, hits)
                })
                .collect();
            assert!(!wanted.is_empty(), "{line}");
            Case {
                kind,
                query,
                wanted,
            }
        });
        Self {
            cases: cases.collect(),
            nucleo_fields: paths.iter().map(|&p| p.into()).collect(),
            lipan_fields: paths.iter().map(|&p| PreparedText::new(p)).collect(),
            nucleo: Nucleo::new(Config::DEFAULT.match_paths()),
            buffer: vec![],
            paths,
        }
    }

    /// Compile the query, score every path and sort. This is the timed work.
    fn rank(&mut self, engine: usize, query: &str, out: &mut Hits) {
        out.clear();
        if engine == 0 {
            let pattern = nucleo_pattern(query);
            let fields = self.nucleo_fields.iter().enumerate();
            out.extend(fields.filter_map(|(i, field)| {
                Some((i, pattern.score(field.slice(..), &mut self.nucleo)?))
            }));
        } else {
            let mut matcher = lipan_matcher(engine, query);
            let fields = self.lipan_fields.iter().enumerate();
            out.extend(fields.filter_map(|(i, field)| {
                Some((i, matcher.score_prepared(field, &mut self.buffer)?.0))
            }));
        }
        out.sort_by_key(|row| Reverse(row.1));
    }

    /// Highlighted character offsets in the original path, without combining marks.
    fn highlight(&mut self, engine: usize, query: &str, (index, score): (usize, u32)) -> Vec<u32> {
        let mut hits = vec![];
        let path = self.paths[index];
        let found = if engine == 0 {
            let field = self.nucleo_fields[index].slice(..);
            let found = nucleo_pattern(query).indices(field, &mut self.nucleo, &mut hits);
            // Nucleo counts graphemes. Convert to the first character of each.
            let mut starts = vec![];
            let mut offset = 0;
            for grapheme in path.graphemes(true) {
                starts.push(offset);
                offset += grapheme.chars().count() as u32;
            }
            for hit in &mut hits {
                *hit = starts[*hit as usize];
            }
            hits.sort_unstable();
            hits.dedup();
            found
        } else {
            lipan_matcher(engine, query).indices_prepared(&self.lipan_fields[index], &mut hits)
        };
        assert_eq!(found, Some(score), "{query} in {path}");
        let chars: Vec<char> = path.chars().collect();
        hits.retain(|&i| !is_combining_mark(chars[i as usize]));
        hits
    }
}

fn nucleo_pattern(query: &str) -> Pattern {
    Pattern::new(
        query,
        CaseMatching::Smart,
        Normalization::Smart,
        AtomKind::Fuzzy,
    )
}

fn lipan_matcher(engine: usize, query: &str) -> lipan_match::Matcher {
    lipan_match::Matcher::fuzzy(query).typo_tolerance(engine == 2)
}

/// One-based position of the first wanted path, and whether input order
/// alone put it before or after an unwanted path with the same score.
fn position(case: &Case, rows: &Hits) -> Option<(usize, bool)> {
    let wanted = |i| case.wanted.iter().any(|w| w.0 == i);
    let at = rows.iter().position(|row| wanted(row.0))?;
    let tied = rows.iter().any(|r| r.1 == rows[at].1 && !wanted(r.0));
    Some((at + 1, tied))
}

fn label(position: Option<(usize, bool)>) -> String {
    position.map_or("miss".into(), |(rank, tied)| {
        format!("{rank}{}", if tied { "=" } else { "" })
    })
}

#[derive(Default, Clone, Copy)]
struct Tally {
    first: usize,
    top_five: usize,
    missed: usize,
    expected: usize,
    rows: usize,
    spelled: usize,
}

fn report(corpus: &mut Corpus) {
    let cases = std::mem::take(&mut corpus.cases);
    let mut tallies = [[Tally::default(); ENGINES.len()]; KINDS.len()];
    let mut ranks = String::new();
    let mut details = String::new();
    let mut invalid = String::new();
    let mut rows = vec![];
    for case in &cases {
        let kind = KINDS.iter().position(|k| *k == case.kind).unwrap();
        ranks += &format!("| {} | `{}` |", case.kind, case.query);
        details += &format!("\n{} `{}`\n", case.kind, case.query);
        for engine in 0..ENGINES.len() {
            corpus.rank(engine, case.query, &mut rows);
            let tally = &mut tallies[kind][engine];
            let position = position(case, &rows);
            tally.first += usize::from(position.is_some_and(|p| p.0 == 1));
            tally.top_five += usize::from(position.is_some_and(|p| p.0 <= 5));
            tally.missed += usize::from(position.is_none());
            details += &format!("  {} ({} rows)\n", ENGINES[engine], rows.len());
            let mut note = "";
            for (n, &row) in rows.iter().enumerate() {
                let path = corpus.paths[row.0];
                let hits = corpus.highlight(engine, case.query, row);
                tally.rows += 1;
                if spells(case.query, path, &hits, engine == 2) {
                    tally.spelled += 1;
                } else {
                    let marked = mark(path, &hits);
                    invalid += &format!("- {} `{}` {marked}\n", ENGINES[engine], case.query);
                }
                let wanted = position.is_some_and(|p| p.0 == n + 1);
                if wanted {
                    let expected = case.wanted.iter().any(|w| w.0 == row.0 && w.1 == hits);
                    tally.expected += usize::from(expected);
                    note = if expected { "" } else { " *" };
                }
                if n < TOP || wanted {
                    let marked = mark(path, &hits);
                    let sign = if wanted { '>' } else { ' ' };
                    details += &format!("  {sign} {:>3} {:>4}  {marked}\n", n + 1, row.1);
                }
            }
            ranks += &format!(" {}{note} |", label(position));
        }
        ranks.push('\n');
    }

    println!(
        "# File search results\n\nGenerated by `cargo run --release --locked`. See README.md for the inputs and rules.\n"
    );
    println!("## Summary\n");
    println!(
        "| Queries | Engine | First | Top five | Missed | Expected highlight | Rows spelling the query |\n|---|---|---:|---:|---:|---:|---:|"
    );
    for (kind, name) in KINDS.iter().chain(&["all"]).enumerate() {
        for (engine, title) in ENGINES.iter().enumerate() {
            let mut sum = Tally::default();
            for tally in tallies
                .iter()
                .enumerate()
                .filter(|t| *name == "all" || t.0 == kind)
            {
                let t = tally.1[engine];
                sum.first += t.first;
                sum.top_five += t.top_five;
                sum.missed += t.missed;
                sum.expected += t.expected;
                sum.rows += t.rows;
                sum.spelled += t.spelled;
            }
            let total = cases
                .iter()
                .filter(|c| *name == "all" || c.kind == *name)
                .count();
            println!(
                "| {name} | {title} | {}/{total} | {}/{total} | {} | {}/{} | {}/{} |",
                sum.first,
                sum.top_five,
                sum.missed,
                sum.expected,
                total - sum.missed,
                sum.spelled,
                sum.rows
            );
        }
    }
    println!(
        "\n## Position of the wanted file\n\nAn `=` means an unwanted path has the same score, so input order decided.\nA `*` means the wanted path has a different highlight from the expected one.\n"
    );
    println!(
        "| Kind | Query | {} |\n|---|---|---:|---:|---:|\n{ranks}",
        ENGINES.join(" | ")
    );
    println!(
        "## Highlights that do not spell the query\n\n{}",
        if invalid.is_empty() {
            "None.\n"
        } else {
            &invalid
        }
    );
    println!(
        "## Top results\n\nEach row shows its position, score and highlighted path. `>` marks the first\nwanted path. Scores from different engines are not comparable.\n\n```text{details}```"
    );
}

/// Microseconds per query and engine, median of interleaved rounds.
fn sample(corpus: &mut Corpus) {
    let queries: Vec<_> = corpus.cases.iter().map(|c| c.query).collect();
    let mut rows = Vec::with_capacity(corpus.paths.len());
    for query in queries {
        let mut times = [const { Vec::new() }; ENGINES.len()];
        for round in 0..ROUNDS + 1 {
            for turn in 0..ENGINES.len() {
                let engine = (round + turn) % ENGINES.len();
                let start = Instant::now();
                for _ in 0..PASSES {
                    corpus.rank(engine, black_box(query), &mut rows);
                    black_box(&rows);
                }
                // The first round only warms up caches.
                if round > 0 {
                    times[engine].push(start.elapsed().as_secs_f64() * 1e6 / PASSES as f64);
                }
            }
        }
        println!("{}", times.map(|t| median(t).to_string()).join("\t"));
    }
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

fn time(corpus: &mut Corpus) {
    let exe = std::env::current_exe().unwrap();
    let runs: Vec<Vec<Vec<f64>>> = (0..PROCESSES)
        .map(|_| {
            let output = Command::new(&exe).arg("--sample").output().unwrap();
            assert!(output.status.success());
            let text = String::from_utf8(output.stdout).unwrap();
            text.lines()
                .map(|l| l.split('\t').map(|v| v.parse().unwrap()).collect())
                .collect()
        })
        .collect();
    println!("| Query | {} |\n|---|---:|---:|---:|", ENGINES.join(" | "));
    let mut rows = vec![];
    for (n, case) in corpus.cases.iter().enumerate() {
        assert!(runs.iter().all(|run| run.len() > n));
        print!("| `{}` |", case.query);
        for engine in 0..ENGINES.len() {
            print!(
                " {:.2} µs |",
                median(runs.iter().map(|run| run[n][engine]).collect())
            );
        }
        println!();
    }
    for engine in 0..ENGINES.len() {
        let totals: Vec<f64> = runs
            .iter()
            .map(|run| run.iter().map(|q| q[engine]).sum())
            .collect();
        rows.push((ENGINES[engine], totals));
    }
    println!("\nAll queries, one pass each. Median and range of {PROCESSES} processes.\n");
    for (engine, totals) in rows {
        let low = totals.iter().copied().fold(f64::MAX, f64::min);
        let high = totals.iter().copied().fold(0.0, f64::max);
        println!(
            "- {engine} {:.1} µs ({low:.1} to {high:.1})",
            median(totals)
        );
    }
}

fn main() {
    let mut corpus = Corpus::load();
    match std::env::args().nth(1).as_deref() {
        None => report(&mut corpus),
        Some("--time") => time(&mut corpus),
        Some("--sample") => sample(&mut corpus),
        Some(other) => panic!("unknown argument {other}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_highlight_check_rejects_wrong_letters() {
        assert!(spells("fb", "FooBar", &[0, 3], false));
        assert!(!spells("fb", "FooBar", &[0, 4], false));
        assert!(!spells("fb", "FooBar", &[0, 1, 3], false));
        assert!(spells("strasse", "Straße", &[0, 1, 2, 3, 4, 5], false));
        assert!(spells("a c", "a-c", &[0, 2], false));
        assert!(!spells("a c", "a-c", &[0], false));
        for query in ["serach", "searrch", "seurch"] {
            assert!(
                spells(query, "search", &[0, 1, 2, 3, 4, 5], true),
                "{query}"
            );
            assert!(!spells(query, "search", &[0, 1, 2, 3, 4, 5], false));
        }
        assert!(!spells("seruch", "search", &[0, 1, 2, 3, 4, 5], true));
    }

    #[test]
    fn brackets_round_trip_through_combining_accents() {
        for text in ["a[bc]/[d]", "les-[mise\u{301}rables].webp"] {
            let (path, hits) = unmark(text);
            assert_eq!(mark(&path, &hits), text);
        }
    }
}
