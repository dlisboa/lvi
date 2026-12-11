//! A small LZSS compressor for the help archive.
//!
//! `build.rs` compresses the files of `help/` with `compress`, and
//! `help::archive` decompresses them with `decompress`. Both include this
//! file, so the format has one definition. It uses only `std`, because
//! `build.rs` cannot use the crate.
//!
//! ```text
//! u32 LE   length of the original data
//! groups:  one flag byte, then 8 items, low bit first
//!          bit 1: a literal byte
//!          bit 0: a match, 3 bytes: u16 LE distance (1..=65535), u8 length - 3
//! ```
//!
//! A match copies `length` bytes from `distance` bytes back; the copy can
//! overlap its own output (a run). The compressor finds matches with hash
//! chains of 3-byte prefixes. The help pages compress to about half.

/// The shortest match. A match of 3 bytes costs 3 bytes, so it must be at
/// least this long to save space with its flag bit.
const MIN_MATCH: usize = 3;
/// The longest match: `u8::MAX + MIN_MATCH`.
const MAX_MATCH: usize = 255 + MIN_MATCH;
/// The farthest distance back.
const WINDOW: usize = 65_535;
/// How many earlier positions the compressor tries for each match.
const MAX_CHAIN: usize = 128;
const HASH_BITS: u32 = 15;

/// Compress `input`.
///
/// # Panics
///
/// Panics if `input` is 4 GiB or larger.
pub fn compress(input: &[u8]) -> Vec<u8> {
    let len = u32::try_from(input.len()).expect("help archive under 4 GiB");
    let mut out = len.to_le_bytes().to_vec();
    let mut chains = Chains::new(input.len());
    let mut pos = 0;
    while pos < input.len() {
        let flag_at = out.len();
        out.push(0);
        for bit in 0..8 {
            if pos >= input.len() {
                break;
            }
            let (distance, length) = chains.longest(input, pos);
            if length >= MIN_MATCH {
                out.extend_from_slice(&u16::try_from(distance).unwrap_or(0).to_le_bytes());
                out.push(u8::try_from(length - MIN_MATCH).unwrap_or(0));
                for p in pos..pos + length {
                    chains.insert(input, p);
                }
                pos += length;
            } else {
                out[flag_at] |= 1 << bit;
                out.push(input[pos]);
                chains.insert(input, pos);
                pos += 1;
            }
        }
    }
    out
}

/// Decompress the output of `compress`.
///
/// # Errors
///
/// Returns a reason if `data` is cut short or has a match that points
/// before the start.
pub fn decompress(data: &[u8]) -> Result<Vec<u8>, &'static str> {
    let header: [u8; 4] = data
        .get(..4)
        .and_then(|h| h.try_into().ok())
        .ok_or("no header")?;
    let len = usize::try_from(u32::from_le_bytes(header)).map_err(|_| "too long")?;
    let mut out = Vec::with_capacity(len);
    let mut at = 4;
    while out.len() < len {
        let flags = *data.get(at).ok_or("cut short")?;
        at += 1;
        for bit in 0..8 {
            if out.len() >= len {
                break;
            }
            if flags & (1 << bit) != 0 {
                out.push(*data.get(at).ok_or("cut short")?);
                at += 1;
            } else {
                let item = data.get(at..at + 3).ok_or("cut short")?;
                at += 3;
                copy_match(
                    &mut out,
                    usize::from(u16::from_le_bytes([item[0], item[1]])),
                    usize::from(item[2]) + MIN_MATCH,
                )?;
            }
        }
    }
    Ok(out)
}

/// Append `length` bytes from `distance` bytes back. The source can
/// overlap the bytes that this call appends.
fn copy_match(out: &mut Vec<u8>, distance: usize, length: usize) -> Result<(), &'static str> {
    if distance == 0 || distance > out.len() {
        return Err("bad distance");
    }
    let start = out.len() - distance;
    for i in 0..length {
        out.push(out[start + i]);
    }
    Ok(())
}

/// Hash chains: for each 3-byte hash the newest position, and for each
/// position the one before it with the same hash.
struct Chains {
    head: Vec<usize>,
    prev: Vec<usize>,
}

/// "No position", for the chains.
const NONE: usize = usize::MAX;

impl Chains {
    fn new(len: usize) -> Self {
        Self {
            head: vec![NONE; 1 << HASH_BITS],
            prev: vec![NONE; len],
        }
    }

    fn hash(input: &[u8], pos: usize) -> Option<usize> {
        let b = input.get(pos..pos + MIN_MATCH)?;
        let h = (u32::from(b[0]) << 16 | u32::from(b[1]) << 8 | u32::from(b[2]))
            .wrapping_mul(2_654_435_761);
        usize::try_from(h >> (32 - HASH_BITS)).ok()
    }

    fn insert(&mut self, input: &[u8], pos: usize) {
        if let Some(h) = Self::hash(input, pos) {
            self.prev[pos] = self.head[h];
            self.head[h] = pos;
        }
    }

    /// The distance and length of the longest earlier match at `pos`.
    fn longest(&self, input: &[u8], pos: usize) -> (usize, usize) {
        let Some(h) = Self::hash(input, pos) else {
            return (0, 0);
        };
        let max = MAX_MATCH.min(input.len() - pos);
        let (mut best, mut candidate) = ((0, 0), self.head[h]);
        for _ in 0..MAX_CHAIN {
            if candidate == NONE || pos - candidate > WINDOW {
                break;
            }
            let length = input[candidate..]
                .iter()
                .zip(&input[pos..pos + max])
                .take_while(|(a, b)| a == b)
                .count();
            if length > best.1 {
                best = (pos - candidate, length);
            }
            candidate = self.prev[candidate];
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let unicode = "é日本 text\n".repeat(50);
        let samples: [&[u8]; 5] = [
            b"",
            b"a",
            b"abcabcabcabcabc",
            &[b'a'; 300],
            unicode.as_bytes(),
        ];
        for sample in samples {
            assert_eq!(decompress(&compress(sample)).as_deref(), Ok(sample));
        }
    }

    #[test]
    fn text_gets_smaller() {
        let text = "Delete the text that {motion} moves over.\nSee also |:delete|.\n".repeat(40);
        assert!(compress(text.as_bytes()).len() < text.len() / 4);
    }

    #[test]
    fn rejects_bad_data() {
        assert!(decompress(&[1, 0]).is_err());
        assert_eq!(decompress(&[3, 0, 0, 0, 0, 5, 0, 0]), Err("bad distance"));
    }
}
