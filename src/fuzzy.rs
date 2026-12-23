//! Linear subsequence matching with no per-candidate score matrix. Work on
//! borrowed bytes for ASCII, and on already folded characters for Unicode.

// Keep path-aware ranking bounded even on long log lines and documents.
pub(super) const MAX_PATH_LEN: usize = 1024;

pub(super) trait Unit: Copy + Eq + Into<char> {
    fn basename(hay: &[Self]) -> usize {
        hay.iter()
            .rposition(|&c| matches!(c.into(), '/' | '\\'))
            .map_or(0, |i| i + 1)
    }
    fn folded(self, ignore_case: bool) -> Self;
    fn matches(self, c: Self, ignore_case: bool) -> bool {
        c.folded(ignore_case) == self
    }
    fn alphanumeric(self) -> bool {
        self.into().is_alphanumeric()
    }
    fn lower(self) -> bool {
        self.into().is_lowercase()
    }
    fn upper(self) -> bool {
        self.into().is_uppercase()
    }
    fn is_word_start(prev: Self, cur: Self) -> bool {
        !prev.alphanumeric() || (prev.lower() && cur.upper())
    }
    fn find(self, hay: &[Self], ignore_case: bool) -> Option<usize>;
    fn rfind(self, hay: &[Self], ignore_case: bool) -> Option<usize> {
        hay.iter().rposition(|&c| c.folded(ignore_case) == self)
    }
    fn find_substring(hay: &[Self], needle: &[Self], ignore_case: bool) -> Option<usize> {
        let Some((&first, rest)) = needle.split_first() else {
            return Some(0);
        };
        let last = hay.len().checked_sub(needle.len())?;
        let mut start = 0;
        while start <= last {
            start += first.find(&hay[start..=last], ignore_case)?;
            if rest
                .iter()
                .zip(&hay[start + 1..])
                .all(|(&n, &c)| n.matches(c, ignore_case))
            {
                return Some(start);
            }
            start += 1;
        }
        None
    }
}

impl Unit for char {
    fn folded(self, _: bool) -> Self {
        self
    }

    fn find(self, hay: &[Self], _: bool) -> Option<usize> {
        hay.iter().position(|&c| c == self)
    }
}

#[inline(always)]
fn ascii_case_mask(target: u8, ignore_case: bool) -> u8 {
    // Only fold when looking for letters. Applying the same bit to
    // punctuation would e.g. make '@' match '`'.
    if ignore_case && target.is_ascii_lowercase() {
        0x20
    } else {
        0
    }
}

#[inline(always)]
fn eq_ascii(hay: &[u8], needle: &[u8], ignore_case: bool) -> bool {
    if !ignore_case {
        hay == needle
    } else {
        hay.iter()
            .zip(needle)
            .all(|(&c, &n)| (c | ascii_case_mask(n, true)) == n)
    }
}

impl Unit for u8 {
    #[inline]
    fn basename(hay: &[Self]) -> usize {
        const ONES: u64 = 0x0101_0101_0101_0101;
        const SLASH: u64 = ONES * (b'/' as u64);
        const BACKSLASH: u64 = ONES * (b'\\' as u64);
        let (head, blocks) = hay.as_rchunks::<8>();
        for (i, &block) in blocks.iter().enumerate().rev() {
            let word = u64::from_be_bytes(block);
            let a = word ^ SLASH;
            let b = word ^ BACKSLASH;
            let zero = (a.wrapping_sub(ONES) & !a | b.wrapping_sub(ONES) & !b) & (ONES << 7);
            if zero != 0 {
                return head.len() + i * 8 + 8 - (zero.trailing_zeros() as usize / 8);
            }
        }
        head.iter()
            .rposition(|&c| matches!(c, b'/' | b'\\'))
            .map_or(0, |i| i + 1)
    }

    #[inline(always)]
    fn alphanumeric(self) -> bool {
        self.is_ascii_alphanumeric()
    }
    #[inline(always)]
    fn lower(self) -> bool {
        self.is_ascii_lowercase()
    }
    #[inline(always)]
    fn upper(self) -> bool {
        self.is_ascii_uppercase()
    }

    #[inline(always)]
    fn is_word_start(prev: Self, cur: Self) -> bool {
        if prev.is_ascii_lowercase() {
            cur.is_ascii_uppercase()
        } else {
            !prev.is_ascii_digit() && !prev.is_ascii_uppercase()
        }
    }

    #[inline(always)]
    fn folded(self, ignore_case: bool) -> Self {
        if ignore_case {
            self.to_ascii_lowercase()
        } else {
            self
        }
    }

    #[inline(always)]
    fn matches(self, c: Self, ignore_case: bool) -> bool {
        (c | ascii_case_mask(self, ignore_case)) == self
    }

    #[inline]
    fn find(self, hay: &[Self], ignore_case: bool) -> Option<usize> {
        let mask = ascii_case_mask(self, ignore_case);
        // A non-short-circuiting reduction over a fixed block lets LLVM
        // vectorize the search. Only the first matching block (or the final
        // tail) needs a precise position. Keep short labels on the fast path.
        let mut skipped = 0;
        if hay.len() >= 64 {
            for block in hay.as_chunks::<64>().0 {
                if block.iter().fold(false, |any, &c| any | (c | mask == self)) {
                    break;
                }
                skipped += 64;
            }
        }
        let (blocks, tail) = hay[skipped..].as_chunks::<8>();
        const ONES: u64 = 0x0101_0101_0101_0101;
        let mask_word = ONES * u64::from(mask);
        let target_word = ONES * u64::from(self);
        for (i, &block) in blocks.iter().enumerate() {
            let word = u64::from_le_bytes(block) | mask_word;
            let x = word ^ target_word;
            // A zero byte borrows from its neighbour, leaving the high bit
            // set. A borrow may affect later lanes but never the first hit.
            let zero = x.wrapping_sub(ONES) & !x & (ONES << 7);
            if zero != 0 {
                return Some(skipped + i * 8 + zero.trailing_zeros() as usize / 8);
            }
        }
        tail.iter()
            .position(|&c| c | mask == self)
            .map(|i| skipped + blocks.len() * 8 + i)
    }

    #[inline]
    fn rfind(self, hay: &[Self], ignore_case: bool) -> Option<usize> {
        let mask = ascii_case_mask(self, ignore_case);
        const ONES: u64 = 0x0101_0101_0101_0101;
        let mask_word = ONES * u64::from(mask);
        let target_word = ONES * u64::from(self);
        let (head, blocks) = hay.as_rchunks::<8>();
        for (i, &block) in blocks.iter().enumerate().rev() {
            // Reversing byte order places the rightmost byte in the lowest
            // lane, so cross-byte borrows never affect the first hit from the end.
            let word = u64::from_be_bytes(block) | mask_word;
            let x = word ^ target_word;
            let zero = x.wrapping_sub(ONES) & !x & (ONES << 7);
            if zero != 0 {
                return Some(head.len() + i * 8 + 7 - (zero.trailing_zeros() as usize / 8));
            }
        }
        head.iter().rposition(|&c| c | mask == self)
    }

    #[inline]
    fn find_substring(hay: &[Self], needle: &[Self], ignore_case: bool) -> Option<usize> {
        let len = needle.len();
        if len == 0 {
            return Some(0);
        }
        if len == 1 {
            return needle[0].find(hay, ignore_case);
        }
        let n_starts = hay.len().checked_sub(len - 1)?;
        let first = needle[0];
        let last_c = needle[len - 1];
        let mask0 = ascii_case_mask(first, ignore_case);
        let mask1 = ascii_case_mask(last_c, ignore_case);

        const ONES: u64 = 0x0101_0101_0101_0101;
        const LO7: u64 = 0x7f7f_7f7f_7f7f_7f7f;
        let m0 = ONES * u64::from(mask0);
        let f0 = ONES * u64::from(first);
        let m1 = ONES * u64::from(mask1);
        let f1 = ONES * u64::from(last_c);

        let (b0, t0) = hay[..n_starts].as_chunks::<8>();
        let (b1, t1) = hay[len - 1..len - 1 + n_starts].as_chunks::<8>();
        for (chunk_idx, (&c0, &c1)) in b0.iter().zip(b1).enumerate() {
            let x0 = (u64::from_le_bytes(c0) | m0) ^ f0;
            let x1 = (u64::from_le_bytes(c1) | m1) ^ f1;
            let x = x0 | x1;
            let zero = x.wrapping_sub(ONES) & !x & (ONES << 7);
            if zero != 0 {
                let base = chunk_idx * 8;
                if len == 2 {
                    return Some(base + zero.trailing_zeros() as usize / 8);
                }
                // Recompute without cross-byte borrows so every matching lane
                // in the chunk can be verified cleanly.
                let mut exact = !((x & LO7).wrapping_add(LO7) | x | LO7);
                while exact != 0 {
                    let hit = base + exact.trailing_zeros() as usize / 8;
                    if eq_ascii(
                        &hay[hit + 1..hit + len - 1],
                        &needle[1..len - 1],
                        ignore_case,
                    ) {
                        return Some(hit);
                    }
                    exact &= exact - 1;
                }
            }
        }
        let tail_base = b0.len() * 8;
        for (i, (&c0, &c1)) in t0.iter().zip(t1).enumerate() {
            if (c0 | mask0) == first
                && (c1 | mask1) == last_c
                && (len == 2
                    || eq_ascii(
                        &hay[tail_base + i + 1..tail_base + i + len - 1],
                        &needle[1..len - 1],
                        ignore_case,
                    ))
            {
                return Some(tail_base + i);
            }
        }
        None
    }
}

/// Find the first contiguous run. The query has already been case folded
/// when required. For short terms, skip from one possible start to the next.
pub(super) fn substring<T: Unit>(hay: &[T], needle: &[T], ignore_case: bool) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    if hay.len() < needle.len() {
        return None;
    }
    if needle.len() > 32 {
        return long_substring(hay, needle, ignore_case, |_| true);
    }
    T::find_substring(hay, needle, ignore_case)
}

// Use Knuth-Morris-Pratt for long terms so a log line full of repeated
// prefixes can't cause a quadratic scan.
fn long_substring<T: Unit>(
    hay: &[T],
    needle: &[T],
    ignore_case: bool,
    mut accept: impl FnMut(usize) -> bool,
) -> Option<usize> {
    let mut prefix = vec![0; needle.len()];
    let mut len = 0;
    for i in 1..needle.len() {
        while len > 0 && needle[i] != needle[len] {
            len = prefix[len - 1];
        }
        len += usize::from(needle[i] == needle[len]);
        prefix[i] = len;
    }
    len = 0;
    for (i, &c) in hay.iter().enumerate() {
        let c = c.folded(ignore_case);
        while len > 0 && c != needle[len] {
            len = prefix[len - 1];
        }
        len += usize::from(c == needle[len]);
        if len == needle.len() {
            if accept(i + 1 - len) {
                return Some(i + 1 - len);
            }
            len = prefix[len - 1];
        }
    }
    None
}

#[inline]
fn word_start<T: Unit>(hay: &[T], i: usize, initials: &[u64]) -> bool {
    if i == 0
        || (!initials.is_empty()
            && initials
                .get(i / 64)
                .is_some_and(|word| word & (1 << (i % 64)) != 0))
    {
        return true;
    }
    T::is_word_start(hay[i - 1], hay[i])
}

/// Append sorted character offsets for a single term. Reject misses before
/// touching the output buffer, even for partial matches.
#[cfg(test)]
fn fuzzy<T: Unit>(hay: &[T], needle: &[T], ignore_case: bool, hits: &mut Vec<u32>) -> Option<u32> {
    scan(hay, needle, ignore_case, Some(hits)).map(|(score, _)| score)
}

#[inline]
fn first_span<T: Unit>(
    hay: &[T],
    first: T,
    rest: &[T],
    slack: usize,
    ignore_case: bool,
) -> Option<(usize, usize)> {
    let start = first.find(&hay[..=slack], ignore_case)?;
    let mut end = start + 1;
    for (i, &n) in rest.iter().enumerate() {
        // Leave at least one character for each remaining query character.
        if !n.matches(hay[end], ignore_case) {
            end += 1 + n.find(&hay[end + 1..slack + i + 2], ignore_case)?;
        }
        end += 1;
    }

    Some((start, end))
}

/// Return the score and whether at least two characters matched in a run.
/// Standalone ranking can skip writing positions entirely.
#[inline]
pub(super) fn scan<T: Unit>(
    hay: &[T],
    needle: &[T],
    ignore_case: bool,
    hits: Option<&mut Vec<u32>>,
) -> Option<(u32, bool)> {
    scan_prepared(hay, needle, ignore_case, hits, None, &[])
}

/// The basename offset is one past the last slash, or zero without a slash.
/// Defer its computation until we know the term is present.
#[inline]
pub(super) fn scan_prepared<T: Unit>(
    hay: &[T],
    needle: &[T],
    ignore_case: bool,
    mut hits: Option<&mut Vec<u32>>,
    basename: Option<usize>,
    initials: &[u64],
) -> Option<(u32, bool)> {
    let (&first, rest) = needle.split_first()?;
    let slack = hay.len().checked_sub(needle.len())?;
    let (start, mut end) = first_span(hay, first, rest, slack, ignore_case)?;
    let basename = |from: usize| {
        if hay.len() > MAX_PATH_LEN {
            0
        } else {
            basename.unwrap_or_else(|| from + T::basename(&hay[from..]))
        }
    };
    let count = u32::try_from(needle.len()).ok()?;
    // Keep length a tie-breaker within comparable alignments. Bucketing
    // limits the penalty for deeply nested paths and verbose descriptions.
    let compact = 6u32.saturating_sub((slack + 1).ilog2());
    let offset = end - needle.len();
    let run = if start == offset {
        Some(start)
    } else if first.matches(hay[slack], ignore_case)
        && hay[slack + 1..]
            .iter()
            .zip(rest)
            .all(|(&c, &n)| n.matches(c, ignore_case))
        && (offset == slack || word_start(hay, slack, initials))
    {
        // A whole-word suffix (often a file extension) beats a scattered
        // match and cannot be inside a parent directory.
        Some(slack)
    } else if offset < slack {
        substring(&hay[offset..], needle, ignore_case).map(|i| offset + i)
    } else {
        None
    };
    if let Some(i) = run {
        let (i, bonus) = if i == slack {
            // A suffix reaches the filename by definition.
            (i, run_quality(hay, i, hay.len(), 0, initials))
        } else {
            // All later runs end after this one, so only subsequent
            // separators can distinguish them from this occurrence.
            best_run(
                hay,
                needle,
                ignore_case,
                i,
                basename(i + needle.len()),
                initials,
            )
        };
        let last = u32::try_from(i + needle.len()).ok()?;
        if let Some(hits) = hits {
            hits.extend(last - count..last);
        }
        return Some((
            count.saturating_mul(30).saturating_add(bonus + compact),
            count >= 2,
        ));
    }

    // Work back from the earliest completion to close gaps. A second,
    // independent cursor lets each hit move right to a better initial
    // (e.g. "ss" in "System Settings") without losing earlier characters.
    let basename = basename(0);
    if start < basename
        && basename <= slack
        && let Some((_, local_end)) =
            first_span(&hay[basename..], first, rest, slack - basename, ignore_case)
    {
        end = basename + local_end;
    }
    let mut cursor = end - 1;
    let mut next = hay.len();
    let mut search_from = 0usize;
    let mut score = 0u32;
    u32::try_from(hay.len()).ok()?;
    let base = hits.as_mut().map_or(0, |out| {
        out.reserve(needle.len());
        out.len()
    });
    for (k, &n) in needle.iter().enumerate().rev() {
        let prev_cursor = cursor;
        let mut i = cursor;
        if k > 0 {
            let prev = needle[k - 1];
            cursor = if prev.matches(hay[cursor - 1], ignore_case) {
                cursor - 1
            } else {
                prev.rfind(&hay[..cursor - 1], ignore_case)?
            };
        }
        let bonus = if next != hay.len() && next == i + 1 {
            12
        } else {
            let mut is_start = word_start(hay, i, initials);
            if next > i + 1 && !is_start {
                // Keep a run on the left intact before seeking a later initial.
                // A repeated letter in the gap can otherwise split a word.
                if k > 0 && cursor + 1 == i {
                    // Already adjacent on the left; `is_start` remains false.
                } else if k > 0 && n.matches(hay[cursor + 1], ignore_case) {
                    i = cursor + 1;
                    is_start = word_start(hay, i, initials);
                } else {
                    // Bound alternate placements even on long log lines.
                    // `rfind` already proved `n` does not appear in `i + 1..search_from`.
                    let limit = next.min(i + 24);
                    let mut j = search_from.max(i + 1);
                    while j < limit {
                        let Some(step) = n.find(&hay[j..limit], ignore_case) else {
                            break;
                        };
                        j += step;
                        if word_start(hay, j, initials) {
                            i = j;
                            is_start = true;
                            break;
                        }
                        j += 1;
                    }
                }
            }
            if next != hay.len() && next == i + 1 {
                12
            } else if is_start {
                8
            } else {
                0
            }
        };
        let gap = if next == hay.len() { 0 } else { next - i - 1 };
        score = score.saturating_add(17 + bonus - gap.min(7) as u32);
        if let Some(out) = &mut hits {
            out.push(i as u32);
        }
        next = i;
        search_from = prev_cursor;
    }
    if let Some(out) = hits {
        out[base..].reverse();
    }
    let position = if next >= basename {
        6 + 4u32.saturating_sub((next - basename) as u32)
    } else {
        0
    };
    Some((score.saturating_add(position + compact), false))
}

// Prefer whole words to prefixes and prefixes to interior substrings.
// A run reaching the filename beats one confined to a parent directory.
fn run_quality<T: Unit>(hay: &[T], i: usize, end: usize, basename: usize, initials: &[u64]) -> u32 {
    let path = 14 * u32::from(end >= basename);
    if !word_start(hay, i, initials) {
        return path;
    }
    let prefix = i == 0 || matches!(hay[i - 1].into(), '/' | '\\');
    let whole = end == hay.len() || !hay[end].alphanumeric() || word_start(hay, end, initials);
    path + 7 + 4 * u32::from(whole) + 2 * u32::from(prefix)
}

fn best_run<T: Unit>(
    hay: &[T],
    needle: &[T],
    ignore_case: bool,
    first: usize,
    basename: usize,
    initials: &[u64],
) -> (usize, u32) {
    let quality = |i: usize| run_quality(hay, i, i + needle.len(), basename, initials);
    let mut best = (first, quality(first));
    // A whole word in the filename is the highest remaining tier.
    const WHOLE_WORD: u32 = 14 + 7 + 4;
    if best.1 >= WHOLE_WORD {
        return best;
    }
    let initial_quality = best.1;
    let offset = first + 1;
    let mut consider = |i: usize, stop: u32| {
        let bonus = quality(i);
        if bonus > best.1 {
            best = (i, bonus);
        }
        bonus >= stop
    };
    if let [letter] = needle {
        let mut start = offset;
        let mut limit = hay.len();
        if offset < basename {
            // Search the filename first. A single letter may recur in many
            // directories, none of which can improve on a filename hit.
            if let Some(step) = letter.find(&hay[basename..], ignore_case) {
                if consider(basename + step, WHOLE_WORD) {
                    return best;
                }
                start = basename + step + 1;
            } else {
                limit = basename;
            }
        }
        while let Some(step) = letter.find(&hay[start..limit], ignore_case) {
            start += step;
            if consider(start, WHOLE_WORD) {
                break;
            }
            start += 1;
        }
    } else if needle.len() > 32 {
        long_substring(&hay[offset..], needle, ignore_case, |i| {
            consider(offset + i, WHOLE_WORD)
        });
    } else {
        const DIR_WHOLE_PREFIX: u32 = 7 + 4 + 2;
        let mut start = offset;
        let mut limit = hay.len();
        let mut stop = WHOLE_WORD;
        let file_start = basename.saturating_sub(needle.len());
        if offset < file_start {
            // Search runs that reach the filename first. Any such match
            // beats every directory-only occurrence (max quality 13 < 14).
            if let Some(step) = substring(&hay[file_start..], needle, ignore_case) {
                start = file_start + step;
                if consider(start, WHOLE_WORD) {
                    return best;
                }
                start += 1;
            } else {
                // No run reaches the filename; stop early if we already
                // matched a whole-word directory prefix (quality 13).
                if initial_quality >= DIR_WHOLE_PREFIX {
                    return best;
                }
                limit = basename - 1;
                stop = DIR_WHOLE_PREFIX;
            }
        }
        while let Some(step) = substring(&hay[start..limit], needle, ignore_case) {
            start += step;
            if consider(start, stop) {
                break;
            }
            start += 1;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::{fuzzy, substring};

    #[test]
    fn ascii_case_folding_preserves_punctuation_across_block_boundaries() {
        for offset in 0..151 {
            let mut line = [b'@'; 151];
            line[offset] = b'`';
            assert_eq!(substring(&line, b"`", true), Some(offset));
            line[offset] = b'A';
            assert_eq!(substring(&line, b"a", true), Some(offset));
            assert_eq!(substring(&line, b"a", false), None);
        }
    }

    #[test]
    fn literal_runs_win_even_after_a_complete_subsequence() {
        let mut hits = vec![1];
        let run = fuzzy(b"a-b-c ABC", b"abc", true, &mut hits).unwrap();
        assert_eq!(hits, [1, 6, 7, 8]);
        let scattered = fuzzy(b"a-b-c ABC", b"abc", false, &mut hits).unwrap();
        assert_eq!(hits, [1, 6, 7, 8, 0, 2, 4]);
        assert!(run > scattered);
        assert!(fuzzy(b"a-b-c", b"abcc", true, &mut hits).is_none());
        assert_eq!(hits, [1, 6, 7, 8, 0, 2, 4]);
    }

    #[test]
    fn prefer_initials_and_close_gaps() {
        let score = |s: &[u8]| fuzzy(s, b"fb", true, &mut Vec::new()).unwrap();
        assert!(score(b"FooBar") > score(b"foobar"));
        assert!(score(b"foo bar") > score(b"foo_far_away_baz"));
        let mut hits = Vec::new();
        fuzzy(&['α', 'β', 'α', 'δ', 'γ'], &['α', 'γ'], false, &mut hits).unwrap();
        assert_eq!(hits, [2, 4]);
    }

    #[test]
    fn score_and_highlights_choose_the_same_alignment() {
        for (text, query, expected) in [
            ("catalog log", "log", [8, 9, 10].as_slice()),
            ("app/apple/NewActivity", "a", &[13]),
            ("repo/src/lib.rs", "p", &[2]),
            ("part/pack/path", "/", &[9]),
            ("barbecue FooBar", "bar", &[12, 13, 14]),
            ("src/lib/src.rs", "src", &[8, 9, 10]),
            (r"test\unit\test.rs", "test", &[10, 11, 12, 13]),
            ("System Settings", "ss", &[0, 7]),
            ("fooBar Baz", "fb", &[0, 3]),
            ("FooBar/src/FooBar", "fb", &[11, 14]),
            ("aabb/bundle/aabb", "aabb", &[12, 13, 14, 15]),
        ] {
            let mut hits = vec![];
            let score = fuzzy(text.as_bytes(), query.as_bytes(), true, &mut hits).unwrap();
            assert_eq!(hits, expected, "{text}");
            let expected = Some((
                score,
                expected.len() > 1 && expected.windows(2).all(|p| p[0] + 1 == p[1]),
            ));
            let text = text.as_bytes();
            let query = query.as_bytes();
            assert_eq!(super::scan(text, query, true, None), expected);
            let base = <u8 as super::Unit>::basename(text);
            assert_eq!(
                super::scan_prepared(text, query, true, None, Some(base), &[]),
                expected
            );
        }
    }

    #[test]
    fn compact_labels_and_basename_matches_rank_above_distractors() {
        for (query, better, worse) in [
            ("src", "src", "src/lib.rs"),
            ("log", "Log file", "Log all incoming network connections"),
            ("log", "Open log", "Catalog"),
            ("bar", "FooBar", "foobar"),
            ("mod", "src/mod.rs", "mod/src/lib.rs"),
            ("fb", "src/FooBar", "FooBar/src/lib.rs"),
        ] {
            let score = |text: &str| {
                super::scan(text.as_bytes(), query.as_bytes(), true, None)
                    .unwrap()
                    .0
            };
            assert!(score(better) > score(worse), "{query}: {better} vs {worse}");
        }
    }

    #[test]
    fn long_repeated_prefixes_match_at_the_right_offset() {
        let mut hay = vec![b'A'; 100_000];
        hay.push(b'B');
        let mut needle = vec![b'a'; 500];
        needle.push(b'b');
        assert_eq!(substring(&hay, &needle, true), Some(99_500));
        assert_eq!(substring(&hay, &needle, false), None);
    }

    #[test]
    fn swar_rfind_basename_and_substring_match_scalar_across_boundaries() {
        use super::Unit;
        for len in 0..=40 {
            for pos in 0..len {
                let mut line = vec![b'x'; len];
                line[pos] = b'A';
                assert_eq!(b'a'.rfind(&line, true), Some(pos));
                assert_eq!(b'a'.rfind(&line, false), None);
                line[pos] = b'/';
                assert_eq!(u8::basename(&line), pos + 1);
                line[pos] = b'\\';
                assert_eq!(u8::basename(&line), pos + 1);
            }
            // Test borrow-prone adjacent bytes (`b'b'` next to `b'a'`) in SWAR substring.
            if len >= 4 {
                let mut line = vec![b'a'; len];
                for pos in 0..=len - 4 {
                    line.fill(b'b');
                    line[pos..pos + 4].copy_from_slice(b"AbCd");
                    assert_eq!(substring(&line, b"abcd", true), Some(pos));
                    assert_eq!(substring(&line, b"abcd", false), None);
                    assert_eq!(substring(&line, b"ab", true), Some(pos));
                }
            }
        }
    }

    #[test]
    fn best_run_prefers_filename_and_respects_directory_tiers() {
        let mut hits = vec![];
        // Filename hit beats earlier directory prefix match.
        fuzzy(b"foo/bar/foo_x/foo", b"foo", true, &mut hits).unwrap();
        assert_eq!(hits, [14, 15, 16]);
        hits.clear();
        // Without a filename hit, a later directory whole-word beats an interior hit.
        fuzzy(b"xfoox/foo/bar/baz", b"foo", true, &mut hits).unwrap();
        assert_eq!(hits, [6, 7, 8]);
        hits.clear();
        // Alternate placement still finds a shifted word start when the next char moved right.
        fuzzy(b"xaxbA_B", b"ab", true, &mut hits).unwrap();
        assert_eq!(hits, [4, 6]);
    }
}
