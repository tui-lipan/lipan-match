//! Immutable field preparation and a one-query incremental search cache.

pub(super) mod positions;

use std::cmp::Reverse;
use std::sync::Arc;

use self::positions::Positions;
use super::{Kind, Matcher, Scratch, Term, contiguous, fuzzy, unicode};

/// A field indexed once for repeated queries. Clones share the original
/// UTF-8 string and any folded Unicode data or ASCII position masks.
#[derive(Clone, Debug)]
pub struct PreparedText {
    text: Arc<str>,
    cache: Cache,
    mask: u64,
}

// Only one representation is needed per field. Store the basename offset
// with that representation so a short ASCII offset fits beside the tag.
#[derive(Clone, Debug)]
enum Cache {
    Plain(usize),
    Bits64(u8, Arc<Positions<8>>),
    Bits96(u8, Arc<Positions<12>>),
    Bits128(u8, Arc<Positions<16>>),
    Folded(Arc<Folded>),
}

#[derive(Debug)]
struct Folded {
    basename: usize,
    chars: Box<[char]>,
    positions: Box<[(u32, u32)]>,
    initials: Box<[u64]>,
}

// Collisions only admit extra candidates. Keep the 26 letters and 10
// digits distinct. The same mapping works on bytes and folded scalars.
fn bit(c: char) -> u64 {
    1 << (c.to_ascii_uppercase() as u32 & 63)
}

impl PreparedText {
    /// Index a single label or path. Pass an existing Arc to reuse its storage.
    pub fn new(text: impl Into<Arc<str>>) -> Self {
        let text = text.into();
        let (mask, cache) = if text.is_ascii() {
            let mask = text.bytes().fold(0, |mask, c| mask | bit(char::from(c)));
            let bytes = text.as_bytes();
            let base = <u8 as fuzzy::Unit>::basename(bytes);
            // The offset fits in one byte whenever we cache position masks.
            let cache = match bytes.len() {
                32..=64 => Cache::Bits64(base as u8, Arc::new(Positions::new(bytes))),
                65..=96 => Cache::Bits96(base as u8, Arc::new(Positions::new(bytes))),
                97..=128 => Cache::Bits128(base as u8, Arc::new(Positions::new(bytes))),
                _ => Cache::Plain(base),
            };
            (mask, cache)
        } else {
            let mut scratch = Scratch {
                chars: Vec::with_capacity(text.chars().count()),
                ..Scratch::default()
            };
            scratch.fold(&text, true, true);
            let mask = mask(&scratch.chars);
            let folded = Folded {
                basename: <char as fuzzy::Unit>::basename(&scratch.chars),
                chars: scratch.chars.into_boxed_slice(),
                positions: scratch.positions.into_boxed_slice(),
                initials: scratch.initials.into_boxed_slice(),
            };
            (mask, Cache::Folded(Arc::new(folded)))
        };
        Self { text, mask, cache }
    }

    fn basename(&self) -> usize {
        match self.cache {
            Cache::Plain(base) => base,
            Cache::Bits64(base, _) | Cache::Bits96(base, _) | Cache::Bits128(base, _) => {
                usize::from(base)
            }
            Cache::Folded(ref data) => data.basename,
        }
    }

    /// The original label, including its case and accents.
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

pub(super) fn mask(chars: &[char]) -> u64 {
    chars.iter().fold(0, |mask, &c| mask | bit(c))
}

pub(super) fn required(terms: &[Term]) -> u64 {
    terms
        .iter()
        .filter(|term| !term.negative && !term.typo)
        .fold(0, |mask, term| mask | term.mask)
}

impl Term {
    fn can_use_folded(&self) -> bool {
        self.ignore_case && self.normalize && matches!(self.kind, Kind::Fuzzy | Kind::Substring)
    }

    // A substitution or deletion may remove one required character, a
    // swap removes none. Collisions and repeated letters can admit extra
    // candidates. Check each term separately for its own edit budget.
    fn may_match(&self, field: &PreparedText) -> bool {
        if self.negative || matches!(field.cache, Cache::Folded(_)) && !self.can_use_folded() {
            return true;
        }
        if self.needs_unicode && !matches!(field.cache, Cache::Folded(_)) {
            return false;
        }
        let missing = self.mask & !field.mask;
        missing == 0 || self.typo && missing.is_power_of_two()
    }
}

impl Matcher {
    /// Can searching only the previous matches produce the complete result?
    ///
    /// Both searches must use the same fields. Never reuse truncated results.
    /// A new accent, a change in case policy or enabling edits (including
    /// typing the fourth folded character) can bring back excluded fields.
    /// Once edits are enabled, extending the term can refine its results.
    pub fn can_refine(&self, previous: &Self) -> bool {
        !previous.terms.is_empty()
            && self.terms.len() >= previous.terms.len()
            && previous.terms.iter().zip(&self.terms).all(|(old, new)| {
                old.kind == new.kind
                    && old.negative == new.negative
                    && old.ignore_case == new.ignore_case
                    && old.normalize == new.normalize
                    // A prefix of a one-edit match needs at most one edit.
                    // Even a swap across the cut leaves a subsequence.
                    // Enabling edits (e.g. at length four) needs a full scan.
                    && (!new.typo || old.typo)
                    && if old.negative || matches!(old.kind, Kind::Exact | Kind::Suffix) {
                        new.chars == old.chars
                    } else {
                        new.chars.starts_with(&old.chars)
                    }
            })
    }

    #[inline]
    fn ascii_fuzzy(&self) -> Option<&Term> {
        match self.terms.as_slice() {
            [term] if term.kind == Kind::Fuzzy && !term.negative && !term.typo && term.ascii() => {
                Some(term)
            }
            _ => None,
        }
    }

    /// Like [`Matcher::indices`], using cached character data when compatible.
    pub fn indices_prepared(&mut self, field: &PreparedText, hits: &mut Vec<u32>) -> Option<u32> {
        hits.clear();
        // Non-default folding and anchors operate on the original text.
        // A mask computed after folding cannot reject a raw Unicode query.
        if let Cache::Folded(folded) = &field.cache {
            if let [term] = self.terms.as_slice()
                && !term.negative
                && term.can_use_folded()
            {
                if !term.may_match(field) {
                    return None;
                }
                let score = if term.kind == Kind::Fuzzy && !term.typo {
                    fuzzy::scan_prepared(
                        &folded.chars,
                        &term.chars,
                        true,
                        Some(hits),
                        Some(folded.basename),
                        &folded.initials,
                    )?
                    .0
                } else {
                    term.measure(
                        &folded.chars,
                        &term.chars,
                        hits,
                        &folded.initials,
                        term.mask & !field.mask != 0,
                    )?
                };
                unicode::remap(&folded.positions, hits);
                hits.dedup();
                return Some(score);
            }
        } else {
            if self.required & !field.mask != 0 {
                return None;
            }
            if let [term] = self.terms.as_slice()
                && term.typo
                && term.ascii()
            {
                if !term.may_match(field) {
                    return None;
                }
                return term.measure(
                    field.text.as_bytes(),
                    term.text.as_bytes(),
                    hits,
                    &[],
                    term.mask & !field.mask != 0,
                );
            }
            if let Some(term) = self.ascii_fuzzy() {
                return fuzzy::scan_prepared(
                    field.text.as_bytes(),
                    term.text.as_bytes(),
                    term.ignore_case,
                    Some(hits),
                    Some(field.basename()),
                    &[],
                )
                .map(|pair| pair.0);
            }
        }
        if !self.terms.iter().all(|term| term.may_match(field)) {
            return None;
        }
        self.indices(field.as_str(), hits)
    }

    /// Like [`Matcher::score`], using a prepared field. The vector is scratch
    /// space. Request [`Matcher::indices_prepared`] to obtain highlights.
    #[inline]
    pub fn score_prepared(
        &mut self,
        field: &PreparedText,
        scratch: &mut Vec<u32>,
    ) -> Option<(u32, bool)> {
        if !matches!(field.cache, Cache::Folded(_)) {
            if self.required & !field.mask != 0 {
                return None;
            }
            if self.use_positions {
                match &field.cache {
                    Cache::Bits64(base, p) => return p.rank(self, field, *base, scratch),
                    Cache::Bits96(base, p) => return p.rank(self, field, *base, scratch),
                    Cache::Bits128(base, p) => return p.rank(self, field, *base, scratch),
                    _ => {}
                }
            }
            if let Some(term) = self.ascii_fuzzy() {
                return fuzzy::scan_prepared(
                    field.text.as_bytes(),
                    term.text.as_bytes(),
                    term.ignore_case,
                    None,
                    Some(field.basename()),
                    &[],
                );
            }
        }
        let score = self.indices_prepared(field, scratch)?;
        Some((score, contiguous(field.as_str(), scratch)))
    }
}

/// A ranked result. The index refers to the original input order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SearchMatch {
    /// Zero-based index of the field passed to [`SearchIndex::new`].
    pub index: usize,
    /// Higher scores rank first. Compare scores only within the same query.
    pub score: u32,
}

/// A reusable search over a fixed collection of strings.
///
/// Keeps the complete results of the last search. Extending a term rescans
/// only those results when [`Matcher::can_refine`] proves that it is safe.
/// Create a new index when the source collection changes.
///
/// ```
/// use lipan_match::{Matcher, SearchIndex};
///
/// let mut index = SearchIndex::new(["Open file", "Open folder", "Close"]);
/// assert_eq!(index.search(Matcher::fuzzy("op")).len(), 2);
/// assert_eq!(index.search(Matcher::fuzzy("open fi"))[0].index, 0);
/// assert_eq!(index.search(Matcher::fuzzy("c"))[0].index, 2);
/// ```
pub struct SearchIndex {
    fields: Vec<PreparedText>,
    previous: Option<Matcher>,
    matches: Vec<SearchMatch>,
    scratch: Vec<u32>,
}

impl SearchIndex {
    /// Prepare all fields in input order.
    pub fn new(fields: impl IntoIterator<Item = impl Into<Arc<str>>>) -> Self {
        Self {
            fields: fields.into_iter().map(PreparedText::new).collect(),
            previous: None,
            matches: Vec::new(),
            scratch: Vec::new(),
        }
    }

    /// Look up a prepared field by source index.
    pub fn get(&self, index: usize) -> Option<&PreparedText> {
        self.fields.get(index)
    }

    /// Rank matches by decreasing score and break ties in source order.
    pub fn search(&mut self, mut matcher: Matcher) -> &[SearchMatch] {
        let narrow = self
            .previous
            .as_ref()
            .is_some_and(|prev| matcher.can_refine(prev));
        let mut score = |index: usize| {
            matcher
                .score_prepared(&self.fields[index], &mut self.scratch)
                .map(|(score, _)| SearchMatch { index, score })
        };
        if narrow {
            self.matches.retain_mut(|hit| {
                if let Some(updated) = score(hit.index) {
                    *hit = updated;
                    true
                } else {
                    false
                }
            });
            // The previous ranking may differ. Restore input order for ties.
            self.matches
                .sort_unstable_by_key(|m| (Reverse(m.score), m.index));
        } else {
            self.matches.clear();
            self.matches
                .extend((0..self.fields.len()).filter_map(score));
            // Input order already breaks ties, so a stable sort only needs
            // to group equal scores.
            self.matches.sort_by_key(|m| Reverse(m.score));
        }
        self.previous = Some(matcher);
        &self.matches
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CaseMatching, MatchMode, Normalization};

    #[test]
    fn prepared_fields_preserve_scores_and_original_character_positions() {
        let mut expected = Vec::new();
        let mut actual = Vec::new();
        for field in [
            "src/RenderFrame.rs",
            "search",
            "Straße Café",
            "Café",
            "cafe\u{301}",
            "ABC",
            "🇵🇱 Łódź",
            "Αθήνα",
            "👩‍💻 Café",
            "Æther",
            " file.rs ",
            "",
        ] {
            let prepared = PreparedText::new(field);
            for query in [
                "", "rf", "rs", "cafe", "café", "strasse", "ss", "λο", "αθη", "lodz", "abc", "ae",
                "searxh", "file rs", "Caf", "!rs", ".rs$",
            ] {
                for mut matcher in [
                    Matcher::fuzzy(query),
                    Matcher::explorer(query),
                    Matcher::fuzzy(query).typo_tolerance(true),
                    Matcher::new(
                        query,
                        MatchMode::Exact,
                        CaseMatching::Ignore,
                        Normalization::Smart,
                    ),
                    Matcher::new(
                        query,
                        MatchMode::Substring,
                        CaseMatching::Respect,
                        Normalization::Never,
                    ),
                ] {
                    let score = matcher.indices(field, &mut expected);
                    assert_eq!(
                        matcher.indices_prepared(&prepared, &mut actual),
                        score,
                        "{query} in {field}"
                    );
                    assert_eq!(actual, expected, "{query} in {field}");
                    assert_eq!(
                        matcher.score_prepared(&prepared, &mut actual),
                        score.map(|s| (s, contiguous(field, &expected))),
                        "{query} in {field}"
                    );
                }
            }
        }
    }

    #[test]
    fn editing_a_query_recovers_rows_excluded_by_the_previous_search() {
        let data = [
            "Café",
            "cafe",
            "Cafe",
            "foo bar",
            "foo",
            "bar",
            "search",
            "sea",
            "src/search.rs",
            "src/lib.rs",
        ];
        let mut index = SearchIndex::new(data);
        for query in [
            "c", "ca", "caf", "cafe", "café", "Cafe", "ca", "", "foo", "foo b", "foo bar", "foo",
            "!foo", "!food", "s", "src", "^src", "rs$", "s$", "cafe$", "search", "searxh",
        ] {
            let expected = SearchIndex::new(data)
                .search(Matcher::explorer(query))
                .to_vec();
            assert_eq!(index.search(Matcher::explorer(query)), expected, "{query}");
        }
        let corrected = index.search(Matcher::fuzzy("searxh").typo_tolerance(true));
        assert!(corrected.iter().any(|m| m.index == 6));
    }

    #[test]
    fn refinement_requires_a_monotone_change_to_the_matching_rules() {
        let refines = |a, b| Matcher::explorer(b).can_refine(&Matcher::explorer(a));
        assert!(refines("foo", "foob"));
        assert!(refines("foo", "foo bar"));
        assert!(refines("^src", "^src/"));
        assert!(!refines("a", "a$"));
        assert!(!refines("a$", "ab$"));
        assert!(!refines("!test", "!tests"));
        assert!(!refines("xyz", "x"));
        assert!(!refines("cafe", "café"));
        let tolerant = |q| Matcher::fuzzy(q).typo_tolerance(true);
        assert!(!tolerant("test").can_refine(&tolerant("tes")));
        assert!(tolerant("tests").can_refine(&tolerant("test")));
        assert!(!tolerant("tests").can_refine(&Matcher::fuzzy("test")));
        assert!(Matcher::fuzzy("tests").can_refine(&tolerant("test")));
    }
}
