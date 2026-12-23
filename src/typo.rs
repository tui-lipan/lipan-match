//! One edit in a contiguous span. A missing query letter is already a
//! subsequence of the field.

use std::ops::Range;

use crate::fuzzy::{MAX_PATH_LEN, Unit, substring};

pub(super) const LENGTHS: std::ops::RangeInclusive<usize> = 4..=64;

// The term length cap bounds work per candidate regardless of the input.
// No matrix or per-window allocation is needed: the first mismatch must be
// the edit (or one of several equivalent edits within a run of repeats).
pub(super) fn find<T: Unit>(
    hay: &[T],
    needle: &[T],
    ignore_case: bool,
    hits: &mut Vec<u32>,
) -> Option<u32> {
    let len = needle.len();
    debug_assert!(LENGTHS.contains(&len));
    let last = hay.len().checked_sub(len - 1)?;
    // A one-character gap prevents a swap from touching both fragments.
    // One of them must survive verbatim. Bound the probe so an early hit
    // in a long document never requires searching to the end first.
    let left = ((len - 1) / 2).min(4);
    let right = (len - 1 - left).min(4);
    let suffix = len - right;
    if hay.len() <= MAX_PATH_LEN
        && substring(&hay[..last + left], &needle[..left], ignore_case).is_none()
        && substring(&hay[suffix - 1..], &needle[suffix..], ignore_case).is_none()
    {
        return None;
    }
    let equals = |a: &[T], b: &[T]| a.iter().zip(b).all(|(&x, &y)| x.folded(ignore_case) == y);
    for start in 0..=last {
        let field = &hay[start..];
        // If the first letter differs, the second query letter must
        // stay in place (substitution) or move up (swap or deletion).
        let first = field[0].folded(ignore_case);
        if first != needle[0] && first != needle[1] && field[1].folded(ignore_case) != needle[1] {
            continue;
        }
        let mismatch = first_mismatch(field, needle, ignore_case);
        let replacement =
            field.len() >= len && equals(&field[mismatch + 1..], &needle[mismatch + 1..]);

        let (start, width) = if replacement
            && field[mismatch].into().is_whitespace()
            && (mismatch == 0 || mismatch + 1 == len)
        {
            // Dropping an extra query letter at a word edge is just as
            // accurate as substituting the space and keeps it unhighlighted.
            (start + usize::from(mismatch == 0), len - 1)
        } else if replacement || is_swap(field, needle, mismatch, ignore_case) {
            (start, len)
        } else if equals(&field[mismatch..], &needle[mismatch + 1..]) {
            // The query has an extra letter.
            (start, len - 1)
        } else {
            continue;
        };
        hits.extend(u32::try_from(start).ok()?..u32::try_from(start + width).ok()?);
        return Some(4 * len as u32);
    }
    None
}

fn first_mismatch<T: Unit>(field: &[T], needle: &[T], ignore_case: bool) -> usize {
    field
        .iter()
        .zip(needle)
        .take(needle.len() - 1)
        .take_while(|&(&x, &y)| x.folded(ignore_case) == y)
        .count()
}

fn is_swap<T: Unit>(field: &[T], needle: &[T], i: usize, ignore_case: bool) -> bool {
    field.len() >= needle.len()
        && i + 1 < needle.len()
        && field[i].folded(ignore_case) == needle[i + 1]
        && field[i + 1].folded(ignore_case) == needle[i]
        && field[i + 2..]
            .iter()
            .zip(&needle[i + 2..])
            .all(|(&x, &y)| x.folded(ignore_case) == y)
}

// Only revisit matching fields. A parent directory may have supplied a
// scattered subsequence or an earlier edit before the filename was seen.
pub(super) fn corrected_name<T: Unit>(
    hay: &[T],
    needle: &[T],
    ignore_case: bool,
    score: u32,
    hit_start: u32,
    basename: Option<usize>,
) -> Option<(u32, Range<u32>)> {
    // Stay below a literal run (30 per character). Prefer a full filename
    // to its stem, with or without the leading dot of a hidden file.
    let len = needle.len() as u32;
    let full = 29 * len;
    if score >= full || hay.len() > MAX_PATH_LEN {
        return None;
    }
    let base = basename.unwrap_or_else(|| T::basename(hay));
    for start in [base, base + 1] {
        let end = start + needle.len();
        let name = hay.get(start..end)?;
        if start != base && hay[base].into() != '.' {
            break;
        }
        let better = match hay.get(end) {
            None => full,
            Some(&c) if c.into() == '.' => 28 * len,
            _ => continue,
        };
        let mismatch = first_mismatch(name, needle, ignore_case);
        let span = u32::try_from(start).ok()?..u32::try_from(end).ok()?;
        if better > score && is_swap(name, needle, mismatch, ignore_case) {
            return Some((better, span));
        }
        // A substitution can explain a match that started in a parent
        // directory. Prefer the whole name for display without raising
        // the score of a substitution above an ordinary subsequence.
        if (hit_start as usize) < base
            && name[mismatch + 1..]
                .iter()
                .zip(&needle[mismatch + 1..])
                .all(|(&x, &y)| x.folded(ignore_case) == y)
        {
            return Some((score, span));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use crate::{CaseMatching, MatchMode, Matcher, Normalization, SearchIndex};

    fn fuzzy(query: &str) -> Matcher {
        Matcher::new(
            query,
            MatchMode::Fuzzy,
            CaseMatching::Smart,
            Normalization::Smart,
        )
    }

    #[test]
    fn one_edit_is_opt_in_and_highlights_the_original_span() {
        let mut hits = vec![];
        for query in ["serach", "searrch", "seurch", "séarch", "xearch", "searchx"] {
            assert!(fuzzy(query).indices("Search", &mut hits).is_none());
            let mut matcher = fuzzy(query).typo_tolerance(true);
            let score = matcher.indices("Search", &mut hits).unwrap();
            assert_eq!(hits, [0, 1, 2, 3, 4, 5], "{query}");
            assert_eq!(matcher.score("Search", &mut hits), Some((score, true)));
        }
        let mut matcher = fuzzy("serach").typo_tolerance(true);
        assert!(matcher.indices("猫 search", &mut hits).is_some());
        assert_eq!(hits, [2, 3, 4, 5, 6, 7]);
    }

    #[test]
    fn transposed_filenames_rank_between_literal_and_scattered_matches() {
        for (query, scattered, corrected, literal, span) in [
            (
                "serach.rs",
                "crates/searcher/examples/search-stdin.rs",
                "crates/core/search.rs",
                "src/serach.rs",
                12..21,
            ),
            (
                "gitingore",
                "giti/n/gore",
                ".gitignore",
                "src/.gitingore",
                1..10,
            ),
            ("cafte", "c_a_f_t_e", r"猫\Cafét.rs", "src/cafte.rs", 2..7),
        ] {
            let mut index = SearchIndex::new([scattered, corrected, literal]);
            let rows = index.search(fuzzy(query).typo_tolerance(true));
            assert_eq!(
                rows.iter().map(|m| m.index).collect::<Vec<_>>(),
                [2, 1, 0],
                "{query}"
            );

            let mut hits = vec![];
            let mut matcher = fuzzy(query).typo_tolerance(true);
            assert_eq!(matcher.indices(corrected, &mut hits), Some(rows[1].score));
            assert_eq!(hits, span.collect::<Vec<_>>());
            assert!(fuzzy(query).indices(corrected, &mut hits).is_none());
        }
    }

    #[test]
    fn a_transposed_name_can_beat_an_earlier_match_in_the_same_path() {
        let mut matcher = fuzzy("serach.rs").typo_tolerance(true);
        let mut hits = vec![];
        let score = matcher.indices("search.rs", &mut hits).unwrap();
        // One parent supplies a scattered subsequence, the other a substitution.
        for path in ["searcher/search.rs", "xerach.rs/search.rs"] {
            assert_eq!(matcher.indices(path, &mut hits), Some(score));
            let base = (path.len() - "search.rs".len()) as u32;
            assert_eq!(hits, (base..base + 9).collect::<Vec<_>>());
        }
        let literal = matcher.indices("serach.rs/search.rs", &mut hits).unwrap();
        assert!(literal > score);
        assert_eq!(hits, (0..9).collect::<Vec<_>>());

        let mut multi = fuzzy("src serach.rs").typo_tolerance(true);
        assert!(multi.indices("src/searcher/search.rs", &mut hits).is_some());
        assert_eq!(hits, (0..3).chain(13..22).collect::<Vec<_>>());
    }

    #[test]
    fn swaps_inside_longer_names_or_directories_keep_the_fallback_score() {
        let mut matcher = fuzzy("serach").typo_tolerance(true);
        let mut score = |text: &str| matcher.indices(text, &mut vec![]).unwrap();
        let scattered = score("s_e_r_a_c_h");
        let prefix = "x".repeat(super::MAX_PATH_LEN - "/search.rs".len());
        assert!(score(&format!("{prefix}/search.rs")) > scattered);
        assert!(score(&format!("x{prefix}/search.rs")) < scattered);
        for path in ["src/research.rs", "src/searcher.rs", "search.rs/mod"] {
            assert!(score(path) < scattered, "{path}");
        }
    }

    #[test]
    fn extra_letters_at_word_edges_do_not_highlight_adjacent_spaces() {
        let mut hits = vec![];
        for query in ["xsearch", "searchx"] {
            let mut matcher = fuzzy(query).typo_tolerance(true);
            for text in ["foo Search bar", "foo\u{2003}Search\tbar"] {
                assert!(matcher.indices(text, &mut hits).is_some());
                assert_eq!(hits, [4, 5, 6, 7, 8, 9], "{query} in {text}");
            }
        }
    }

    #[test]
    fn subsequences_beat_substitutions_and_allow_a_missing_letter() {
        let mut hits = vec![];
        let mut matcher = fuzzy("srch").typo_tolerance(true);
        let normal = matcher.indices("such search", &mut hits).unwrap();
        assert_eq!(hits, [5, 8, 9, 10]);
        let typo = matcher.indices("such", &mut hits).unwrap();
        assert!(normal > typo);
        let mut matcher = fuzzy("serch").typo_tolerance(true);
        assert!(matcher.indices("search", &mut hits).is_some());
        assert_eq!(hits, [0, 1, 3, 4, 5]);
    }

    #[test]
    fn substitutions_preserve_literal_runs_and_subsequences_inside_the_filename() {
        let mut hits = vec![];
        let mut tolerant = fuzzy("tesx").typo_tolerance(true);
        for path in ["tesx/test.txt", "root/test.txt"] {
            let mut expected = vec![];
            let score = fuzzy("tesx").indices(path, &mut expected).unwrap();
            assert_eq!(tolerant.indices(path, &mut hits), Some(score));
            assert_eq!(hits, expected);
        }
    }

    #[test]
    fn tolerance_is_limited_to_one_edit_in_positive_fuzzy_terms() {
        for query in [
            "cat",
            "seruch",
            "'serach",
            "^serach",
            "serach$",
            "serach !search",
        ] {
            let mut matcher = Matcher::explorer(query).typo_tolerance(true);
            assert!(matcher.indices("search", &mut vec![]).is_none(), "{query}");
        }
        let mut matcher = Matcher::explorer("serach !serach").typo_tolerance(true);
        assert!(matcher.indices("search", &mut vec![]).is_some());
        assert!(
            fuzzy("dog")
                .typo_tolerance(true)
                .indices("dig", &mut vec![])
                .is_none()
        );
        assert!(
            fuzzy("serach")
                .typo_tolerance(true)
                .typo_tolerance(false)
                .indices("search", &mut vec![])
                .is_none()
        );
    }

    #[test]
    fn fragment_search_preserves_earliest_match_and_window_boundaries() {
        let mut raw = vec![];
        let mut prepared_hits = vec![];
        // A later edit must not conceal an earlier deletion or swap.
        for (query, text, expected) in [
            ("exte", "etxe_extz", [0, 1, 2, 3].as_slice()),
            ("exte", "xte_extz", &[0, 1, 2]),
            ("exte", "ete_extz", &[0, 1, 2]),
            ("exte", "qz_etxe_extz", &[3, 4, 5, 6]),
            ("abcd", "xbcd_abcx", &[0, 1, 2, 3]),
            ("abcd", "bcd_abcx", &[0, 1, 2]),
            ("abcd", "acbd_abcx", &[0, 1, 2, 3]),
            ("serach", "xerach_seracx", &[0, 1, 2, 3, 4, 5]),
            ("serach", "search_seracx", &[0, 1, 2, 3, 4, 5]),
            ("serach", "erach_seracx", &[0, 1, 2, 3, 4]),
            ("exte", "étxe_extz", &[0, 1, 2, 3]),
            ("café", "xafé_cafx", &[0, 1, 2, 3]),
            ("café", "cfé_cafx", &[0, 1, 2]),
        ] {
            let mut matcher = fuzzy(query).typo_tolerance(true);
            let score = matcher.indices(text, &mut raw).unwrap();
            assert_eq!(raw, expected, "raw {query} in {text}");
            let field = crate::PreparedText::new(text);
            assert_eq!(
                matcher.indices_prepared(&field, &mut prepared_hits),
                Some(score),
                "prepared score {query} in {text}"
            );
            assert_eq!(prepared_hits, expected, "prepared {query} in {text}");
            assert_eq!(
                matcher.score_prepared(&field, &mut prepared_hits),
                Some((score, true))
            );
        }

        // Cross the threshold where the fragment prefilter turns off.
        for (query, hit, width) in [
            ("exte", "etxe", 4usize),
            ("exte", "ete", 3),
            ("serach", "search", 6),
            ("strasse", "strase", 6),
        ] {
            for offset in super::MAX_PATH_LEN - 8..=super::MAX_PATH_LEN + 2 {
                let mut text = "q".repeat(offset);
                text.push_str(hit);
                text.push_str("qqqq");
                let mut matcher = fuzzy(query).typo_tolerance(true);
                let score = matcher.indices(&text, &mut raw).unwrap();
                let expected: Vec<u32> = (offset as u32..(offset + width) as u32).collect();
                assert_eq!(raw, expected, "{query}/{hit} at {offset}");
                let field = crate::PreparedText::new(text);
                assert_eq!(
                    matcher.indices_prepared(&field, &mut prepared_hits),
                    Some(score)
                );
                assert_eq!(prepared_hits, expected);
            }
        }
    }
}
