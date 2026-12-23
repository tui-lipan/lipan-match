//! Differential checks with reproducible input. Run the full corpus with
//! `cargo test --release --test properties`. Debug builds use a smaller sample.

use lipan_match::{
    CaseMatching as C, MatchMode as M, Matcher, Normalization as N, PreparedText, SearchIndex,
    SearchMatch, contiguous,
};
// Deterministic xorshift64. Keep the tests independent of external crates.
struct Rand(u64);
impl Rand {
    fn int(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 as usize) % n
    }
    fn text(&mut self, n: usize, alphabet: &[char]) -> String {
        (0..n).map(|_| alphabet[self.int(alphabet.len())]).collect()
    }
}

fn validate(
    x: &str,
    q: &str,
    mut m: Matcher,
    f: &PreparedText,
    hits: &mut Vec<u32>,
    hits2: &mut Vec<u32>,
) {
    let s = m.indices(x, hits);
    let p = m.indices_prepared(f, hits2);
    assert_eq!((s, &*hits), (p, &*hits2), "q:{q:?} in {x:?}");
    let s = s.map(|s| (s, contiguous(x, hits)));
    assert_eq!(s, m.score(x, hits2), "q:{q:?} in {x:?}");
    assert_eq!(s, m.score_prepared(f, hits2), "q:{q:?} in {x:?}");
    assert!(
        hits.windows(2).all(|p| p[0] < p[1])
            && hits
                .last()
                .is_none_or(|&i| (i as usize) < x.chars().count())
    );
}

fn generate(n: usize) -> Vec<String> {
    (0..1 << n)
        .map(|x| {
            (0..n)
                .map(|i| if x & (1 << i) == 0 { 'a' } else { 'b' })
                .collect()
        })
        .collect()
}

// Enumerate edits on short ASCII queries and check each variant using
// ordinary string operations, independent of the matcher implementation.
fn expected(query: &str, x: &str) -> bool {
    let mut chars = x.chars();
    if query.chars().all(|q| chars.any(|c| q == c)) {
        return true;
    }
    if !(4..=64).contains(&query.len()) {
        return false;
    }
    for i in 0..query.len() {
        let mut shorter = query.to_owned();
        shorter.remove(i);
        if x.contains(&shorter) {
            return true;
        }
        let mut s = query.as_bytes().to_owned();
        if i + 1 < s.len() {
            s.swap(i, i + 1);
            if x.contains(std::str::from_utf8(&s).unwrap()) {
                return true;
            }
        }
    }
    x.as_bytes().windows(query.len()).any(|w| {
        w.iter()
            .zip(query.as_bytes())
            .filter(|(a, b)| a != b)
            .count()
            == 1
    })
}

#[test]
fn prepared_and_raw_fields_have_identical_scores_and_highlights() {
    let mut r = Rand(12345);
    let mut hits = vec![];
    let mut hits2 = vec![];
    let cases = if cfg!(debug_assertions) { 200 } else { 15_000 };
    for alpha in [
        "abcdeABCDE @`^!'$\\./",
        "123_ßẞςσΣİıżółćΑθήναΐẇĉäÄ院ßæœÆﬃ❤️😺\u{301}\u{307}\u{303}abcÉé e~\u{301}",
        "aabbaabbccAABC._",
    ] {
        let alpha: Vec<char> = alpha.chars().collect();
        for t in 0..cases {
            let len = match t % 200 {
                0 => 1100,
                1 => 1024,
                2 => 65,
                3 => 64,
                4 => 127,
                5 => 128,
                6 => 129,
                _ => r.int(64),
            };
            let x = r.text(len, &alpha);
            let f = PreparedText::new(x.as_str());
            for l in 0..8 {
                let q = if l % 2 == 0 {
                    let start = r.int(len + 1);
                    x.chars()
                        .skip(start)
                        .take(r.int(17))
                        .collect::<String>()
                        .to_lowercase()
                } else {
                    let len = r.int(10);
                    r.text(len, &alpha)
                };
                let norm = [N::Smart, N::Never][r.int(2)];
                let case = [C::Ignore, C::Respect, C::Smart][r.int(3)];
                let mode = [M::Fuzzy, M::Substring, M::Exact][r.int(3)];
                for m in [
                    Matcher::fuzzy(&q),
                    Matcher::explorer(&q),
                    Matcher::new(&q, mode, case, norm),
                    Matcher::new(&q, M::Fuzzy, case, norm).typo_tolerance(true),
                ] {
                    validate(&x, &q, m, &f, &mut hits, &mut hits2);
                }
            }
        }
    }
}

#[test]
fn typo_matching_agrees_with_enumerating_single_edits() {
    let mut hits = vec![];
    let max_field = if cfg!(debug_assertions) { 6 } else { 10 };
    // Padding with a non-query byte exercises the ASCII position masks.
    let fields = (0..=max_field)
        .flat_map(generate)
        .flat_map(|x| [PreparedText::new(format!("{x:_<32}")), PreparedText::new(x)])
        .collect::<Vec<_>>();
    let mut scratch = vec![];
    for query in (1..=7).flat_map(generate) {
        let mut m = Matcher::fuzzy(&query).typo_tolerance(true);
        for field in &fields {
            let x = field.as_str();
            let raw = m.indices(x, &mut hits);
            assert_eq!(expected(&query, x), raw.is_some(), "q={query:?}, x={x:?}");
            assert_eq!(
                raw.map(|score| (score, contiguous(x, &hits))),
                m.score_prepared(field, &mut scratch),
                "q={query:?}, x={x:?}"
            );
        }
    }
}

#[test]
fn edit_filters_keep_both_sides_of_the_query_and_folded_offsets() {
    let mut hits = vec![];
    let mut prepared = vec![];
    // Edits can touch either fragment, cross the middle or shift the
    // intact suffix one position left, including in a minimal field.
    for (query, text, matched) in [
        ("xbcd", "bcd", true),
        ("abcx", "abc", true),
        ("abdc", "abcd", true),
        ("abcedfgh", "abcdefgh", true),
        ("xtrasse", "Straße", true),
        ("strasxe", "Straße", true),
        ("漢earch", "search", true),
        ("漢漢arch", "search", false),
        ("漢漢arch", "漢earch", true),
    ] {
        let matcher = || Matcher::fuzzy(query).typo_tolerance(true);
        assert_eq!(
            matcher().indices(text, &mut hits).is_some(),
            matched,
            "{query}"
        );
        validate(
            text,
            query,
            matcher(),
            &PreparedText::new(text),
            &mut hits,
            &mut prepared,
        );
    }
}

#[test]
fn typo_prefixes_preserve_scores_order_and_original_highlights() {
    let fields = [
        "search.rs",
        "src/search.rs",
        "src/Search.rs",
        "seacrh.rs",
        "Café/Straße",
        "Cafe\u{301}/Straße",
        "ß/STRASSE",
        "汉语/βάρβαροι.js",
    ];
    let mut index = SearchIndex::new(fields);
    let mut raw = vec![];
    let mut prepared = vec![];
    for query in [
        "xearch.rs", // "xea" excludes search.rs, "xear" admits it again
        "seacrh.rs", // the swap crosses the end of "seac"
        "seearch",
        "cafx strasze", // one substitution per term after folding
        "café",
        "βαρβαροι.js",
    ] {
        for (start, c) in query.char_indices() {
            let prefix = &query[..start + c.len_utf8()];
            let matcher = || Matcher::fuzzy(prefix).typo_tolerance(true);
            let mut reference = matcher();
            let mut expected = Vec::new();
            for (i, field) in fields.iter().enumerate() {
                let score = reference.indices(field, &mut raw);
                let actual = reference.indices_prepared(index.get(i).unwrap(), &mut prepared);
                assert_eq!((actual, &prepared), (score, &raw), "{prefix} in {field}");
                if let Some(score) = score {
                    expected.push(SearchMatch { index: i, score });
                }
            }
            expected.sort_by_key(|m| std::cmp::Reverse(m.score));
            assert_eq!(index.search(matcher()), expected, "{prefix}");
        }
    }
}

#[test]
fn incremental_ranking_agrees_with_rebuilding_from_raw_fields() {
    let mut r = Rand(6789);
    let mut hits = vec![];
    let steps = if cfg!(debug_assertions) { 400 } else { 12_000 };
    let alphabet: Vec<char> = "aabBC éß́ŐŒΣςİ!^$/'\\.".chars().collect();
    let mut fields = Vec::new();
    for _ in 0..300 {
        let len = r.int(18);
        fields.push(r.text(len, &alphabet))
    }
    let mut index = SearchIndex::new(fields.iter().map(String::as_str));
    let mut query = String::new();
    for n in 0..steps {
        match r.int(7) {
            0 => query.clear(),
            1 => {
                query.pop();
            }
            _ => query.push(alphabet[r.int(alphabet.len())]),
        }
        let m = || match n / 75 % 5 {
            0 => Matcher::explorer(&query),
            1 => Matcher::fuzzy(&query),
            2 => Matcher::new(&query, M::Substring, C::Ignore, N::Smart),
            3 => Matcher::new(&query, M::Exact, C::Respect, N::Never),
            _ => Matcher::fuzzy(&query).typo_tolerance(true),
        };
        let mut reference = m();
        let mut expected: Vec<_> = fields
            .iter()
            .enumerate()
            .filter_map(|(i, f)| {
                reference
                    .indices(f, &mut hits)
                    .map(|s| (std::cmp::Reverse(s), i))
            })
            .collect();
        expected.sort_unstable();
        let actual: Vec<_> = index
            .search(m())
            .iter()
            .map(|m| (std::cmp::Reverse(m.score), m.index))
            .collect();
        assert_eq!(expected, actual, "q={query:?}");
    }
}

#[test]
fn prepared_scores_at_word_and_mask_boundaries() {
    let mut hits = vec![];
    let mut scratch = vec![];
    for len in [7, 8, 9, 31, 32, 33, 63, 64, 65, 95, 96, 97, 127, 128, 129] {
        let path = format!("{}abc/Def", "_".repeat(len - 7));
        let field = PreparedText::new(path.as_str());
        for q in [
            "abc def", "abc/def", "abc dfe", "abc xdef", "abc defx", "abc df", "abcd", "f", "dF",
            "def abc", "def def", "\0",
        ] {
            for typo in [false, true] {
                validate(
                    &path,
                    q,
                    Matcher::fuzzy(q).typo_tolerance(typo),
                    &field,
                    &mut hits,
                    &mut scratch,
                );
            }
        }
    }
    let path = format!("{}aBcDeFgHiJkLmNoPq", "x".repeat(111));
    let field = PreparedText::new(path.as_str());
    for q in [
        "bcdefghijklmnopq",
        "abcdefghijklmnopq",
        "bcdefghijklmonpq",
        "abcdefgopq",
        "bdfhjlnp",
    ] {
        validate(
            &path,
            q,
            Matcher::fuzzy(q).typo_tolerance(true),
            &field,
            &mut hits,
            &mut scratch,
        );
    }
}

#[test]
fn sparse_unicode_offsets_survive_expansions_and_consecutive_marks() {
    // Folded positions 0..7 map to [0, 3, 3, 4, 4, 4, 5].
    let text = "a\u{301}\u{300}ßﬃx";
    let field = PreparedText::new(text);
    let mut raw = vec![];
    let mut prepared = vec![];
    for (q, expected) in [
        ("assffix", &[0, 3, 4, 5][..]),
        ("ssff", &[3, 4]),
        ("ix", &[4, 5]),
        ("x ss", &[3, 5]),
    ] {
        let mut m = Matcher::fuzzy(q);
        let score = m.indices(text, &mut raw).unwrap();
        assert_eq!(raw, expected, "{q}");
        assert_eq!(m.indices_prepared(&field, &mut prepared), Some(score));
        assert_eq!(prepared, expected, "{q}");
    }
}
