//! Bit-parallel scoring for short, case-insensitive ASCII searches.
//!
//! Each set bit denotes one source offset. Seven bit planes encode every
//! lowercase ASCII byte, so letter lookup takes constant time regardless
//! of the path length. The scalar scanner handles highlights, other
//! policies and fields that do not fit in one word.

use super::{Matcher, PreparedText, Term};
use crate::{Kind, fuzzy, typo};

const WIDTH: usize = u128::BITS as usize;
// Bound per-call stack space for the reverse pass.
const MAX_TERM: usize = 16;

pub(crate) fn supports(terms: &[Term]) -> bool {
    !terms.is_empty()
        && terms.iter().all(|t| {
            t.kind == Kind::Fuzzy
                && !t.negative
                && t.ignore_case
                && t.ascii()
                && (1..=MAX_TERM).contains(&t.text.len())
        })
}

// Each plane occupies 8, 12 or 16 bytes. Widen it only during lookup.
#[derive(Debug)]
pub(super) struct Positions<const N: usize> {
    planes: [[u8; N]; 7],
}

#[inline]
fn expand<const N: usize>(bytes: [u8; N]) -> u128 {
    let mut full = [0; 16];
    full[..N].copy_from_slice(&bytes);
    u128::from_le_bytes(full)
}

// Invert the planes where the corresponding query bit is zero. After
// inversion, only matching positions have a one in every plane.
const INVERT: [[u128; 7]; 128] = {
    let mut table = [[0; 7]; 128];
    let mut c = 0;
    while c < 128 {
        let mut i = 0;
        while i < 7 {
            if c & (1 << i) == 0 {
                table[c][i] = u128::MAX;
            }
            i += 1;
        }
        c += 1;
    }
    table
};

fn span(first: u32, last: u32) -> u128 {
    (u128::MAX << first) & (u128::MAX >> (127 - last))
}

// All positions strictly beyond the earliest possible completion.
fn after(bits: u128) -> u128 {
    (bits | bits.wrapping_neg()) << 1
}

impl<const N: usize> Positions<N> {
    pub(super) fn new(text: &[u8]) -> Self {
        debug_assert!(text.is_ascii() && text.len() <= 8 * N);
        let mut planes = [[0u8; N]; 7];
        for (i, chunk) in text.chunks(8).enumerate() {
            let mut block = 0u64;
            for (j, &c) in chunk.iter().enumerate() {
                let b = u64::from(c.to_ascii_lowercase());
                // Multiply by the sum of 1 << (7*k), for k in 0..7.
                // This copies bit k to bit 8*k in its own byte lane.
                let bits = (b * 0x0000_0408_1020_4081) & 0x0001_0101_0101_0101;
                block |= bits << j;
            }
            for (plane, bits) in planes.iter_mut().zip(block.to_le_bytes()) {
                plane[i] = bits;
            }
        }
        Self { planes }
    }

    #[inline]
    fn get(&self, c: u8) -> u128 {
        let mut positions = u128::MAX >> (WIDTH - N * 8);
        for (&plane, &invert) in self.planes.iter().zip(&INVERT[c as usize]) {
            positions &= expand(plane) ^ invert;
        }
        positions
    }

    #[inline]
    pub(super) fn rank(
        &self,
        matcher: &Matcher,
        field: &PreparedText,
        basename: u8,
        scratch: &mut Vec<u32>,
    ) -> Option<(u32, bool)> {
        let base = usize::from(basename);
        let mut total = 0u32;
        let mut hits = 0u128;
        for term in &matcher.terms {
            if term.typo && !term.may_match(field) {
                return None;
            }
            let (score, selected) = self.score(field, term, base, scratch)?;
            total = total.saturating_add(score);
            hits |= selected;
        }
        // The union is already sorted and deduplicated. A direct path
        // has at least one gap, and all its gaps are path separators.
        let gaps = span(hits.trailing_zeros(), 127 - hits.leading_zeros()) ^ hits;
        if matcher.terms.len() > 1 && gaps != 0 && gaps & !(self.get(b'/') | self.get(b'\\')) == 0 {
            total = total.saturating_add(1);
        }
        Some((total, gaps == 0 && !hits.is_power_of_two()))
    }

    #[inline]
    fn score(
        &self,
        field: &PreparedText,
        term: &Term,
        base: usize,
        scratch: &mut Vec<u32>,
    ) -> Option<(u32, u128)> {
        let hay = field.text.as_bytes();
        let needle = term.text.as_bytes();
        let n = needle.len();

        // Padding also compares equal to a NUL query.
        let valid = u128::MAX >> (WIDTH - hay.len());
        let mut masks = [0; MAX_TERM];
        let first = self.get(needle[0]) & valid;
        masks[0] = first;

        // Track the possible endpoints of the query so far as a
        // subsequence, a filename-only subsequence and a literal run.
        let mut end = first;
        let filename = u128::MAX.checked_shl(base as u32).unwrap_or(0);
        let mut local = first & filename;
        let mut run = first;
        let mut edited = valid;
        let mut before_pair = u128::MAX;
        for (k, &c) in needle.iter().enumerate().skip(1) {
            let current = self.get(c) & valid;
            masks[k] = current;
            if term.typo {
                // Extend an edited run, omit this query letter, substitute
                // one byte, or swap the last pair after an exact prefix.
                // Omitting the first letter can start a match at offset 0.
                let extended = ((edited << 1) | u128::from(k == 1)) & current;
                let swapped = ((before_pair & current) << 1) & masks[k - 1];
                edited = extended | run | (run << 1) | swapped;
                before_pair = run << 1;
            }
            end = after(end) & current;
            if end == 0 && (!term.typo || edited == 0) {
                return None;
            }
            local = after(local) & current;
            run = (run << 1) & current;
        }
        if end == 0 {
            if !term.typo || edited & valid == 0 {
                return None;
            }
            // Let the ordinary edit matcher resolve competing spans,
            // whitespace and filename corrections only on surviving rows.
            scratch.clear();
            let score = term.measure(hay, needle, scratch, &[], true)?;
            return Some((score, span(scratch[0], *scratch.last()?)));
        }

        let slack = hay.len() - n;
        let compact = fuzzy::compact_bonus(slack);
        if run != 0 {
            let mut runs = run >> (n - 1);
            // A whole-word suffix wins when the first span was scattered.
            let suffix = 1u128 << slack;
            if runs & suffix != 0
                && fuzzy::word_start(hay, slack, &[])
                && first.trailing_zeros() + n as u32 != end.trailing_zeros() + 1
            {
                runs = suffix;
            }
            if runs & filename != 0 {
                runs &= filename;
            }
            let mut best = runs.trailing_zeros() as usize;
            let mut bonus = fuzzy::run_quality(hay, best, best + n, base, &[]);
            while bonus < fuzzy::WHOLE_WORD && runs & (runs - 1) != 0 {
                runs &= runs - 1;
                let i = runs.trailing_zeros() as usize;
                let quality = fuzzy::run_quality(hay, i, i + n, base, &[]);
                if quality > bonus {
                    (best, bonus) = (i, quality);
                }
            }
            let selected = ((1u128 << n) - 1) << best;
            return Some((fuzzy::run_score(n as u32, bonus + compact), selected));
        }

        let finish = if local != 0 { local } else { end };
        let (score, hits) = scattered(hay, base, &masks[..n], finish);
        let score = score + compact;
        if term.typo
            && let Some((score, range)) =
                typo::corrected_name(hay, needle, true, score, hits.trailing_zeros(), Some(base))
        {
            return Some((score, span(range.start, range.end - 1)));
        }
        Some((score, hits))
    }
}

// Follow the same two cursors as fuzzy::scan_prepared. The rightmost
// predecessor stays fixed even when a better initial moves a hit.
#[inline]
fn scattered(hay: &[u8], base: usize, masks: &[u128], finish: u128) -> (u32, u128) {
    let len = hay.len();
    let mut cursor = finish & finish.wrapping_neg();
    let mut next = len;
    let mut hits = 0;
    let mut score = 0;
    for k in (0..masks.len()).rev() {
        let mut i = cursor.trailing_zeros() as usize;
        let prev = if k > 0 {
            let earlier = masks[k - 1] & (cursor - 1);
            1u128 << (127 - earlier.leading_zeros())
        } else {
            0
        };
        let mut initial = fuzzy::word_start(hay, i, &[]);
        if next > i + 1 && !initial {
            if (prev << 1) & masks[k] != 0 {
                i = prev.trailing_zeros() as usize + 1;
                initial = fuzzy::word_start(hay, i, &[]);
            } else {
                let mut later = masks[k] & after(cursor);
                while later != 0 {
                    let alt = later.trailing_zeros() as usize;
                    if alt >= next.min(i + fuzzy::LOOKAHEAD) {
                        break;
                    }
                    if fuzzy::word_start(hay, alt, &[]) {
                        i = alt;
                        initial = true;
                        break;
                    }
                    later &= later - 1;
                }
            }
        }
        let bit = 1u128 << i;
        score += fuzzy::gap_score(i, next, len, initial);
        hits |= bit;
        next = i;
        cursor = prev;
    }
    (score + fuzzy::position_bonus(next, base), hits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planes_preserve_every_ascii_byte_and_position() {
        check_planes::<8>();
        check_planes::<12>();
        check_planes::<16>();
    }

    fn check_planes<const N: usize>() {
        let mut bytes = std::array::from_fn::<_, WIDTH, _>(|i| i as u8);
        for _ in 0..WIDTH {
            let positions = Positions::<N>::new(&bytes[..8 * N]);
            for c in 0..=127 {
                let mut expected = 0;
                for (i, &byte) in bytes[..8 * N].iter().enumerate() {
                    if byte.to_ascii_lowercase() == c {
                        expected |= 1u128 << i;
                    }
                }
                assert_eq!(positions.get(c), expected);
            }
            bytes.rotate_left(1);
        }
    }
}
