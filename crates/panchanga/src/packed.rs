//! What the packs share (`03-design/change-packs.md`,
//! `03-design/sunrise-packs.md`): instants kept whole, as differences of
//! their bits in variable-length integers, a reader that never runs past its
//! bytes, and the hash that closes them.

use teistro_core::envelope::Hash;
use teistro_core::error::Error;

/// The highest order of differences a stream is written in.
const MOST_ORDER: u8 = 6;

/// The bytes of the hash that closes a pack.
pub(crate) const HASH_BYTES: usize = 32;

pub(crate) fn refused(message: impl Into<String>, field: &str) -> Error {
    Error::invalid_arg(message.into()).with_field(field)
}

/// The same bits, signed. `u64::cast_signed` is newer than the oldest Rust
/// this crate builds on.
const fn signed(bits: u64) -> i64 {
    i64::from_ne_bytes(bits.to_ne_bytes())
}

/// The same bits, unsigned.
const fn unsigned(value: i64) -> u64 {
    u64::from_ne_bytes(value.to_ne_bytes())
}

/// A signed integer as an unsigned one that is small when it is.
const fn zigzag(value: i64) -> u64 {
    unsigned((value << 1) ^ (value >> 63))
}

const fn unzigzag(value: u64) -> i64 {
    signed(value >> 1) ^ -signed(value & 1)
}

pub(crate) fn push_varint(out: &mut Vec<u8>, mut value: u64) {
    loop {
        let [low, ..] = value.to_le_bytes();
        value >>= 7;
        if value == 0 {
            out.push(low);
            return;
        }
        out.push(low | 0x80);
    }
}

/// What is left of a pack to read.
pub(crate) struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    /// A reader of a part of a pack already opened.
    pub(crate) const fn over(bytes: &'a [u8]) -> Reader<'a> {
        Reader(bytes)
    }

    pub(crate) fn take(&mut self, count: usize, field: &str) -> Result<&'a [u8], Error> {
        let (taken, rest) = self
            .0
            .split_at_checked(count)
            .ok_or_else(|| refused("the pack ends before this is read", field))?;
        self.0 = rest;
        Ok(taken)
    }

    pub(crate) fn array<const N: usize>(&mut self, field: &str) -> Result<[u8; N], Error> {
        <[u8; N]>::try_from(self.take(N, field)?)
            .map_err(|_| Error::internal("a slice of another length than was taken"))
    }

    pub(crate) fn varint(&mut self, field: &str) -> Result<u64, Error> {
        let mut value = 0_u64;
        for shift in (0..64).step_by(7) {
            let [byte] = self.array::<1>(field)?;
            let bits = u64::from(byte & 0x7f);
            if shift == 63 && bits > 1 {
                break;
            }
            value |= bits << shift;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err(refused("a number runs past 64 bits", field))
    }

    /// How many bytes are left.
    pub(crate) const fn left(&self) -> usize {
        self.0.len()
    }

    /// `count` instants that [`push_series`] wrote. The count is held to
    /// what is left before anything is allocated for it, since an instant is
    /// a byte at least.
    pub(crate) fn series(&mut self, count: usize, field: &str) -> Result<Vec<f64>, Error> {
        let [order] = self.array::<1>(field)?;
        if order > MOST_ORDER {
            return Err(refused(format!("`{field}` is of order {order}"), field));
        }
        if count > self.left() {
            return Err(refused(
                format!("`{field}` counts more than the pack holds"),
                field,
            ));
        }
        let mut values = Vec::with_capacity(count);
        for _ in 0..count {
            values.push(unzigzag(self.varint(field)?));
        }
        Ok(summed(values, order))
    }

    /// Refuses a pack that holds more than was read of it.
    pub(crate) fn finished(&self) -> Result<(), Error> {
        if self.0.is_empty() {
            return Ok(());
        }
        Err(refused("the pack goes on past its last stream", "pack"))
    }
}

/// The instants' bits differenced `order` times. Wrapping throughout, so
/// that summing back is exact whatever the bits are.
fn differenced(at: &[f64], order: u8) -> Vec<i64> {
    let mut values: Vec<i64> = at.iter().map(|at| signed(at.to_bits())).collect();
    for _ in 0..order {
        let mut before = 0_i64;
        for value in &mut values {
            let here = *value;
            *value = here.wrapping_sub(before);
            before = here;
        }
    }
    values
}

fn summed(mut values: Vec<i64>, order: u8) -> Vec<f64> {
    for _ in 0..order {
        let mut sum = 0_i64;
        for value in &mut values {
            sum = sum.wrapping_add(*value);
            *value = sum;
        }
    }
    values
        .into_iter()
        .map(|bits| f64::from_bits(unsigned(bits)))
        .collect()
}

/// A stream's instants in the order of differences that writes them
/// smallest.
fn packed(at: &[f64]) -> (u8, Vec<u8>) {
    let mut best: Option<(u8, Vec<u8>)> = None;
    for order in 0..=MOST_ORDER {
        let mut bytes = Vec::new();
        for value in differenced(at, order) {
            push_varint(&mut bytes, zigzag(value));
        }
        if best
            .as_ref()
            .is_none_or(|(_, least)| bytes.len() < least.len())
        {
            best = Some((order, bytes));
        }
    }
    best.unwrap_or_default()
}

/// Writes instants in the order of differences that takes least, which goes
/// before them. Their count is the caller's to write.
pub(crate) fn push_series(out: &mut Vec<u8>, at: &[f64]) {
    let (order, bytes) = packed(at);
    out.push(order);
    out.extend_from_slice(&bytes);
}

/// A pack's bytes: its body, and the hash of it.
pub(crate) fn sealed(mut body: Vec<u8>) -> Vec<u8> {
    let hash = Hash::of(&body);
    body.extend_from_slice(hash.bytes());
    body
}

/// A pack's body past its format, and the hash it closes with, once its
/// size, its format and the hash have been checked.
pub(crate) fn opened<'a>(
    bytes: &'a [u8],
    magic: [u8; 8],
    largest: usize,
    kind: &str,
) -> Result<(Reader<'a>, Hash), Error> {
    if bytes.len() > largest {
        return Err(Error::limit(format!(
            "a {kind} of {} bytes is past the {largest} this SDK reads",
            bytes.len()
        ))
        .with_field("pack"));
    }
    if !bytes.starts_with(&magic) {
        return Err(refused(
            format!("these bytes are no {kind} this SDK reads"),
            "format",
        ));
    }
    let (body, hash) = bytes
        .split_last_chunk::<HASH_BYTES>()
        .ok_or_else(|| refused("the pack ends before its hash", "hash"))?;
    if Hash::of(body).bytes() != hash {
        return Err(refused(
            "the pack's bytes are not the ones it was written with",
            "hash",
        ));
    }
    let mut reader = Reader(body);
    reader.take(magic.len(), "format")?;
    Ok((reader, Hash::from_bytes(*hash)))
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
#[allow(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    #[test]
    fn every_order_sums_back() {
        let at: Vec<f64> = (0..50)
            .map(|n| 2_415_020.5 + f64::from(n) * 0.49 + (f64::from(n) * 0.7).sin() * 0.03)
            .collect();
        for order in 0..=MOST_ORDER {
            assert_eq!(summed(differenced(&at, order), order), at);
        }
        for value in [0, 1, -1, i64::MAX, i64::MIN] {
            let mut bytes = Vec::new();
            push_varint(&mut bytes, zigzag(value));
            assert_eq!(unzigzag(Reader(&bytes).varint("n").unwrap()), value);
        }
    }

    #[test]
    fn a_number_past_64_bits_is_refused() {
        let ending = |last: u8| {
            let mut bytes = [0xff_u8; 10];
            bytes[9] = last;
            Reader(&bytes).varint("n")
        };
        assert_eq!(ending(1).unwrap(), u64::MAX);
        assert!(ending(2).is_err());
        assert!(ending(0x81).is_err());
    }
}
