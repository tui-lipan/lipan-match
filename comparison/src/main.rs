//! Compare complete file searches. See comparison/README.md for setup.
use comparison::engines;
mod timing;

use engines::{ENGINES, Engine, Hits, Scorer};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

const KINDS: [&str; 5] = ["name", "short", "separator", "typo", "accent"];
const TOP: usize = 3;
struct Case {
    kind: &'static str,
    query: &'static str,
    /// Path index and expected highlight, most wanted first.
    wanted: Vec<(usize, Vec<u32>)>,
}

struct Corpus {
    paths: Vec<&'static str>,
    cases: Vec<Case>,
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

/// Fold independently of the matchers.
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
                    && (4..=64).contains(&term.len())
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
            paths,
        }
    }
}

struct Ranking {
    rows: Hits,
    highlights: Vec<Vec<u32>>,
    discrepancies: String,
}

fn rankings(engine: Engine, paths: &[&str], cases: &[Case]) -> Vec<Ranking> {
    let mut lists = Vec::new();
    if engine.native() {
        let queries: Vec<_> = cases.iter().map(|c| c.query).collect();
        let data = engine.run_native("paths.txt", &queries, 0, 0);
        lists.resize_with(cases.len(), || Ranking {
            rows: vec![],
            highlights: vec![],
            discrepancies: String::new(),
        });
        for line in data.lines() {
            let mut fields = line.split_whitespace();
            let q: usize = fields.next().unwrap().parse().unwrap();
            let i = fields.next().unwrap().parse().unwrap();
            let score = fields.next().unwrap().parse().unwrap();
            lists[q].rows.push((i, score));
            lists[q]
                .highlights
                .push(fields.map(|p| p.parse().unwrap()).collect());
        }
    } else {
        let mut scorer = Scorer::new(engine, paths);
        for case in cases {
            let mut rows = vec![];
            scorer.rank(case.query, &mut rows);
            let mut discrepancies = String::new();
            let mut highlights = Vec::with_capacity(rows.len());
            for &(i, score) in &rows {
                let (with_positions, hits) = scorer.highlight(case.query, i);
                if matches!(engine, Engine::Lipan | Engine::LipanTypos | Engine::Nucleo) {
                    assert_eq!(score, with_positions, "{} in {}", case.query, paths[i]);
                }
                if with_positions != score {
                    discrepancies += &format!(
                        "- {} `{}` in `{}` scored {score} when ranking and {with_positions} with positions.\n",
                        engine.name(),
                        case.query,
                        paths[i]
                    );
                }
                highlights.push(hits);
            }
            lists.push(Ranking {
                rows,
                highlights,
                discrepancies,
            });
        }
    }
    for list in &mut lists {
        assert!(
            list.rows
                .windows(2)
                .all(|p| p[0].1 > p[1].1 || p[0].1 == p[1].1 && p[0].0 < p[1].0),
            "{engine:?} sort order"
        );
        for (&(i, _), hits) in list.rows.iter().zip(&mut list.highlights) {
            hits.sort_unstable();
            hits.dedup();
            let chars: Vec<_> = paths[i].chars().collect();
            hits.retain(|&p| !is_combining_mark(chars[p as usize]));
        }
    }
    lists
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

fn report(corpus: Corpus) {
    let cases = corpus.cases;
    let mut tallies = [[Tally::default(); ENGINES.len()]; KINDS.len()];
    let mut ranks = String::new();
    let mut details = String::new();
    let mut invalid = String::new();
    let all = ENGINES.map(|engine| rankings(engine, &corpus.paths, &cases));
    for (q, case) in cases.iter().enumerate() {
        let kind = KINDS.iter().position(|k| *k == case.kind).unwrap();
        ranks += &format!("| {} | `{}` |", case.kind, case.query);
        details += &format!("\n{} `{}`\n", case.kind, case.query);
        for engine in 0..ENGINES.len() {
            let Ranking {
                rows, highlights, ..
            } = &all[engine][q];
            let tally = &mut tallies[kind][engine];
            let position = position(case, rows);
            tally.first += usize::from(position.is_some_and(|p| p.0 == 1));
            tally.top_five += usize::from(position.is_some_and(|p| p.0 <= 5));
            tally.missed += usize::from(position.is_none());
            details += &format!("  {} ({} rows)\n", ENGINES[engine].name(), rows.len());
            let mut note = "";
            let mut examples = 0;
            for (n, &row) in rows.iter().enumerate() {
                let path = corpus.paths[row.0];
                let hits = &highlights[n];
                tally.rows += 1;
                if spells(case.query, path, hits, ENGINES[engine].typos()) {
                    tally.spelled += 1;
                } else if examples < 2 {
                    examples += 1;
                    let marked = mark(path, hits);
                    invalid +=
                        &format!("- {} `{}` `{marked}`\n", ENGINES[engine].name(), case.query);
                }
                let wanted = position.is_some_and(|p| p.0 == n + 1);
                if wanted {
                    let expected = case.wanted.iter().any(|w| w.0 == row.0 && w.1 == *hits);
                    tally.expected += usize::from(expected);
                    note = if expected { "" } else { " *" };
                }
                if n < TOP || wanted {
                    let marked = mark(path, hits);
                    let sign = if wanted { '>' } else { ' ' };
                    let score = if ENGINES[engine] == Engine::Fzy {
                        format!("{:.3}", row.1)
                    } else {
                        row.1.to_string()
                    };
                    details += &format!("  {sign} {:>3} {score:>4}  {marked}\n", n + 1);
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
        for (engine, title) in ENGINES.map(Engine::name).iter().enumerate() {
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
        "| Kind | Query | {} |\n|---|---|{}\n{ranks}",
        ENGINES.map(Engine::name).join(" | "),
        "---:|".repeat(ENGINES.len())
    );
    println!("## Differences between ranking and highlight scores\n");
    for ranking in all.iter().flatten() {
        print!("{}", ranking.discrepancies);
    }
    println!(
        "\n## Highlights outside the common spelling check\n\nUp to two examples per query and engine. The summary counts every row.\n\n{}",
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

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => report(Corpus::load()),
        Some("--time") => timing::time(false),
        Some("--large") => timing::time(true),
        Some("--sample") => timing::sample(&args[1..]),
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
        assert!(!spells("a", "b", &[0], true));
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
    fn rust_scorers_require_all_terms_and_preserve_tied_unicode_offsets() {
        let paths = ["é/汉语.txt", "é/汉语.txt", "é/汉语", "txt"];
        let case = Case {
            kind: "accent",
            query: "汉语 txt",
            wanted: vec![],
        };
        for engine in ENGINES.into_iter().filter(|e| !e.native()) {
            let lists = rankings(engine, &paths, std::slice::from_ref(&case));
            let list = &lists[0];
            assert_eq!(list.rows.len(), 2, "{engine:?}");
            assert_eq!(list.rows[0].0, 0);
            assert_eq!(list.rows[1].0, 1);
            assert_eq!(list.rows[0].1, list.rows[1].1);
            assert_eq!(
                list.highlights,
                [vec![2, 3, 5, 6, 7], vec![2, 3, 5, 6, 7]],
                "{engine:?}"
            );
        }
    }

    #[test]
    fn brackets_round_trip_through_combining_accents() {
        for text in ["a[bc]/[d]", "les-[mise\u{301}rables].webp"] {
            let (path, hits) = unmark(text);
            assert_eq!(mark(&path, &hits), text);
        }
    }
}
