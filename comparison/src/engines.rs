use fuzzy_matcher::{FuzzyMatcher, skim::SkimMatcherV2};
use lipan_match::PreparedText;
use nucleo_matcher::pattern::{AtomKind, CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Utf32String};
use std::process::Command;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Engine {
    Lipan,
    LipanTypos,
    Nucleo,
    Skim,
    Frizbee,
    FrizbeeTypos,
    Sublime,
    Fzf,
    Fzy,
}

use Engine::*;
pub const ENGINES: [Engine; 9] = [
    Lipan,
    LipanTypos,
    Nucleo,
    Skim,
    Frizbee,
    FrizbeeTypos,
    Sublime,
    Fzf,
    Fzy,
];
pub type Hits = Vec<(usize, f64)>;

impl Engine {
    pub fn name(self) -> &'static str {
        match self {
            Lipan => "lipan-match",
            LipanTypos => "lipan-match, typos on",
            Nucleo => "nucleo-matcher",
            Skim => "SkimMatcherV2",
            Frizbee => "frizbee",
            FrizbeeTypos => "frizbee, typos on",
            Sublime => "sublime_fuzzy",
            Fzf => "fzf",
            Fzy => "fzy",
        }
    }

    pub fn typos(self) -> bool {
        matches!(self, LipanTypos | FrizbeeTypos)
    }

    pub fn native(self) -> bool {
        matches!(self, Fzf | Fzy)
    }

    pub fn run_native(self, paths: &str, queries: &[&str], rounds: usize, passes: usize) -> String {
        let out = Command::new("target/native")
            .args([self.name(), paths])
            .arg(rounds.to_string())
            .arg(passes.to_string())
            .args(queries)
            .output()
            .expect("build the fzf/fzy runner with sh native/build.sh from comparison/");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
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

fn frizbee_pattern(query: &str, typos: bool) -> frizbee::Matcher {
    let patterns: Vec<_> = query
        .split_whitespace()
        .map(|word| {
            let edits = typos && (4..=64).contains(&word.chars().count());
            frizbee::Pattern::new(word, Default::default()).max_typos(Some(u16::from(edits)))
        })
        .collect();
    frizbee::Matcher::from_patterns(&patterns, &frizbee::Config::default())
}

// Frizbee reports every matching byte, including UTF-8 continuation bytes.
fn byte_to_scalar(path: &str, offset: u32) -> u32 {
    let start = path.floor_char_boundary(offset as usize);
    assert!((offset as usize) < path.len());
    path[..start].chars().count() as u32
}

// Skim and Sublime take one term at a time. Require all terms in the same field.
fn terms_score(
    skim: Option<&SkimMatcherV2>,
    terms: &[&str],
    path: &str,
    mut hits: Option<&mut Vec<u32>>,
) -> Option<f64> {
    let mut total = 0.0;
    for &term in terms {
        if let Some(skim) = skim {
            if let Some(out) = hits.as_mut() {
                let (score, indices) = skim.fuzzy_indices(path, term)?;
                out.extend(indices.into_iter().map(|i| i as u32));
                total += score as f64;
            } else {
                total += skim.fuzzy_match(path, term)? as f64;
            }
        } else {
            let m = sublime_fuzzy::best_match(term, path)?;
            if let Some(out) = hits.as_mut() {
                out.extend(m.matched_indices().map(|&i| i as u32));
            }
            total += m.score() as f64;
        }
    }
    Some(total)
}

// Allocate prepared fields only for the engine being measured.
pub struct Scorer<'a> {
    engine: Engine,
    paths: &'a [&'a str],
    lipan: Vec<PreparedText>,
    nucleo: Option<(Box<nucleo_matcher::Matcher>, Vec<Utf32String>)>,
    skim: Option<SkimMatcherV2>,
    scratch: Vec<u32>,
}

impl<'a> Scorer<'a> {
    pub fn new(engine: Engine, paths: &'a [&'a str]) -> Self {
        Self {
            paths,
            engine,
            lipan: if matches!(engine, Lipan | LipanTypos) {
                paths.iter().map(|&p| PreparedText::new(p)).collect()
            } else {
                vec![]
            },
            nucleo: (engine == Nucleo).then(|| {
                (
                    Box::new(nucleo_matcher::Matcher::new(Config::DEFAULT.match_paths())),
                    paths.iter().map(|&p| p.into()).collect(),
                )
            }),
            skim: (engine == Skim).then(|| SkimMatcherV2::default().smart_case()),
            scratch: vec![],
        }
    }

    pub fn rank(&mut self, query: &str, rows: &mut Hits) {
        rows.clear();
        match self.engine {
            Lipan | LipanTypos => {
                let mut m = lipan_match::Matcher::fuzzy(query).typo_tolerance(self.engine.typos());
                rows.extend(self.lipan.iter().enumerate().filter_map(|(i, f)| {
                    Some((i, m.score_prepared(f, &mut self.scratch)?.0 as f64))
                }));
            }
            Nucleo => {
                let pattern = nucleo_pattern(query);
                let (m, fields) = self.nucleo.as_mut().unwrap();
                rows.extend(
                    fields
                        .iter()
                        .enumerate()
                        .filter_map(|(i, f)| Some((i, pattern.score(f.slice(..), m)? as f64))),
                );
            }
            Skim | Sublime => {
                let terms: Vec<_> = query.split_whitespace().collect();
                rows.extend(self.paths.iter().enumerate().filter_map(|(i, p)| {
                    Some((i, terms_score(self.skim.as_ref(), &terms, p, None)?))
                }));
            }
            Frizbee | FrizbeeTypos => {
                let mut m = frizbee_pattern(query, self.engine.typos());
                rows.extend(
                    m.match_list(self.paths)
                        .into_iter()
                        .map(|r| (r.index as usize, r.score as f64)),
                );
                return; // match_list already sorts by score and input index.
            }
            Fzf | Fzy => unreachable!(),
        }
        rows.sort_by(|a, b| b.1.total_cmp(&a.1));
    }

    pub fn highlight(&mut self, query: &str, i: usize) -> (f64, Vec<u32>) {
        let path = self.paths[i];
        let mut hits = vec![];
        let found = match self.engine {
            Lipan | LipanTypos => lipan_match::Matcher::fuzzy(query)
                .typo_tolerance(self.engine.typos())
                .indices_prepared(&self.lipan[i], &mut hits)
                .map(f64::from),
            Nucleo => {
                let (m, fields) = self.nucleo.as_mut().unwrap();
                let result = nucleo_pattern(query).indices(fields[i].slice(..), m, &mut hits);
                let starts: Vec<_> = path
                    .grapheme_indices(true)
                    .map(|(byte, _)| path[..byte].chars().count() as u32)
                    .collect();
                for hit in &mut hits {
                    *hit = starts[*hit as usize];
                }
                result.map(f64::from)
            }
            Frizbee | FrizbeeTypos => {
                let m = frizbee_pattern(query, self.engine.typos())
                    .match_one_indices(path, i as u32)
                    .unwrap();
                hits.extend(m.indices.into_iter().map(|b| byte_to_scalar(path, b)));
                Some(m.score as f64)
            }
            Skim | Sublime => terms_score(
                self.skim.as_ref(),
                &query.split_whitespace().collect::<Vec<_>>(),
                path,
                Some(&mut hits),
            ),
            Fzf | Fzy => unreachable!(),
        };
        (found.expect("ranked row must also highlight"), hits)
    }
}
