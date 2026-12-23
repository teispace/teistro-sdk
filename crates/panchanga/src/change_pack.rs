//! The ends of a sky's tithis, karanas, nakshatras, yogas and signs over a
//! run of years, found once and read back (`03-design/change-packs.md`,
//! SR-119): a day read from a pack is the day computed, to the bit.
//!
//! None of these quantities ever goes backwards, so a stream is its
//! first boundary's place on the lattice and its instants in order. The
//! instants are kept whole: their bits, differenced, in variable-length
//! integers.

use teistro_core::envelope::Hash;
use teistro_core::error::Error;
use teistro_core::interval::Interval;

/// The first bytes of a pack, its format and version.
const MAGIC: &[u8; 8] = b"TSTRCP\x00\x01";

/// The largest pack read, in bytes.
const LARGEST_PACK: usize = 16 << 20;

/// The highest order of differences a stream is written in.
const MOST_ORDER: u8 = 6;

/// The bytes of the hash that closes a pack.
const HASH_BYTES: usize = 32;

/// How many streams a pack holds.
pub(crate) const STREAM_COUNT: usize = 6;

/// The streams a pack holds, in the order they are written, each with how
/// many boundaries its circle has.
pub(crate) const STREAMS: [(&str, u32); STREAM_COUNT] = [
    ("elongation", 60),
    ("nakshatra", 27),
    ("yoga", 27),
    ("moon_signs", 12),
    ("sun_signs", 12),
    // Not the elongation's boundary at nought: the month looks for its new
    // moons on a coarser grid, and the two refine to different last bits.
    ("new_moons", 1),
];

/// One quantity's crossings: the lattice place of the first, each later one
/// being the next place, and their instants.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Stream {
    pub(crate) first: u32,
    pub(crate) at: Vec<f64>,
}

impl Stream {
    /// The crossings from `from` to `to`, both ends included, with the
    /// lattice place of the first of them.
    pub(crate) fn within(&self, from: f64, to: f64, places: u32) -> (u32, &[f64]) {
        let start = self.at.partition_point(|at| *at < from);
        let end = self.at.partition_point(|at| *at <= to).max(start);
        // A pack's count is far inside 32 bits: `LARGEST_PACK` bounds it.
        let skipped = u32::try_from(start).unwrap_or(0) % places;
        (
            (self.first + skipped) % places,
            self.at.get(start..end).unwrap_or_default(),
        )
    }
}

/// A sky's change points over a run of years.
#[derive(Clone, Debug, PartialEq)]
pub struct ChangePack {
    sky: Hash,
    run: Interval,
    streams: [Stream; STREAM_COUNT],
    hash: Hash,
}

fn refused(message: impl Into<String>, field: &str) -> Error {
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

fn push_varint(out: &mut Vec<u8>, mut value: u64) {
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
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize, field: &str) -> Result<&'a [u8], Error> {
        let (taken, rest) = self
            .0
            .split_at_checked(count)
            .ok_or_else(|| refused("the pack ends before this is read", field))?;
        self.0 = rest;
        Ok(taken)
    }

    fn array<const N: usize>(&mut self, field: &str) -> Result<[u8; N], Error> {
        <[u8; N]>::try_from(self.take(N, field)?)
            .map_err(|_| Error::internal("a slice of another length than was taken"))
    }

    fn varint(&mut self, field: &str) -> Result<u64, Error> {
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

impl ChangePack {
    /// A pack over what was found, for the writer.
    pub(crate) fn of(
        sky: Hash,
        run: Interval,
        streams: [Stream; STREAM_COUNT],
    ) -> Result<ChangePack, Error> {
        let mut pack = ChangePack {
            sky,
            run,
            streams,
            hash: Hash::of(&[]),
        };
        let bytes = pack.body();
        pack.hash = Hash::of(&bytes);
        pack.check()?;
        Ok(pack)
    }

    /// Everything a pack writes but its closing hash.
    fn body(&self) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        out.extend_from_slice(self.sky.bytes());
        out.extend_from_slice(&self.run.from.get().to_le_bytes());
        out.extend_from_slice(&self.run.to.get().to_le_bytes());
        for stream in &self.streams {
            let (order, bytes) = packed(&stream.at);
            push_varint(&mut out, stream.at.len() as u64);
            push_varint(&mut out, u64::from(stream.first));
            out.push(order);
            out.extend_from_slice(&bytes);
        }
        out
    }

    /// The pack's bytes, which [`ChangePack::from_bytes`] reads. Sealed over
    /// what is written here rather than with the hash read: one instant has
    /// more than one spelling, and another writer's need not be this one's.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = self.body();
        let hash = Hash::of(&out);
        out.extend_from_slice(hash.bytes());
        out
    }

    /// A pack from its bytes and the publisher's detached Ed25519 signature
    /// over them, against the key the caller fixes at its own build (the SDK
    /// embeds none). The signature is checked before a byte is read. There
    /// is no oldest version to hold it to, as a zone pack has: every pack of
    /// a sky holds the instants the SDK would find, so a replayed one only
    /// covers other years.
    ///
    /// ```
    /// use teistro_panchanga::ChangePack;
    ///
    /// // A key whose y-coordinate, 2, has no curve point is refused before
    /// // any signature is checked.
    /// let mut key = [0_u8; 32];
    /// key[0] = 2;
    /// let refused = ChangePack::from_signed(b"", &[0; 64], &key).unwrap_err();
    /// assert_eq!(refused.field(), Some("key"));
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` on `key` and `signature`, as
    /// [`teistro_core::signed::verify`]; otherwise as
    /// [`ChangePack::from_bytes`].
    #[cfg(feature = "signed-packs")]
    pub fn from_signed(pack: &[u8], signature: &[u8], key: &[u8]) -> Result<ChangePack, Error> {
        teistro_core::signed::verify(pack, signature, key)?;
        ChangePack::from_bytes(pack)
    }

    /// A pack from its bytes, unsigned: for a caller whose own transport
    /// has checked who wrote them. The closing hash is checked here, and
    /// every instant is read, so a bad stream refuses the pack and never a
    /// later answer.
    ///
    /// # Errors
    ///
    /// `LIMIT` on `pack` past 16 MiB; `INVALID_ARG` on `format` for a
    /// format this SDK does not read, on `hash` for bytes that are not the
    /// ones written, on `run` for a run that is not one, and on the
    /// stream's name for a stream that is not one.
    pub fn from_bytes(bytes: &[u8]) -> Result<ChangePack, Error> {
        if bytes.len() > LARGEST_PACK {
            return Err(Error::limit(format!(
                "a change pack of {} bytes is past the {LARGEST_PACK} this SDK reads",
                bytes.len()
            ))
            .with_field("pack"));
        }
        if !bytes.starts_with(MAGIC) {
            return Err(refused(
                "these bytes are no change pack this SDK reads",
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
        reader.take(MAGIC.len(), "format")?;
        let sky = Hash::from_bytes(reader.array("sky")?);
        let from = f64::from_le_bytes(reader.array("run")?);
        let to = f64::from_le_bytes(reader.array("run")?);
        if !(from.is_finite() && to.is_finite() && from < to) {
            return Err(refused("a pack's run ends after it begins", "run"));
        }
        let mut streams = STREAMS.map(|_| Stream {
            first: 0,
            at: Vec::new(),
        });
        for (stream, (name, places)) in streams.iter_mut().zip(STREAMS) {
            let count = usize::try_from(reader.varint(name)?)
                .ok()
                // Each instant is a byte at least, so a count past what is
                // left is refused before anything is allocated for it.
                .filter(|count| *count <= reader.0.len())
                .ok_or_else(|| {
                    refused(format!("`{name}` counts more than the pack holds"), name)
                })?;
            stream.first = u32::try_from(reader.varint(name)?)
                .ok()
                .filter(|first| *first < places)
                .ok_or_else(|| {
                    refused(format!("`{name}` begins past its {places} places"), name)
                })?;
            let [order] = reader.array::<1>(name)?;
            if order > MOST_ORDER {
                return Err(refused(format!("`{name}` is of order {order}"), name));
            }
            let mut values = Vec::with_capacity(count);
            for _ in 0..count {
                values.push(unzigzag(reader.varint(name)?));
            }
            stream.at = summed(values, order);
        }
        if !reader.0.is_empty() {
            return Err(refused("the pack goes on past its last stream", "pack"));
        }
        let pack = ChangePack {
            sky,
            run: Interval::literal(from, to),
            streams,
            hash: Hash::from_bytes(*hash),
        };
        pack.check()?;
        Ok(pack)
    }

    /// Refuses a stream whose instants are not finite and increasing.
    fn check(&self) -> Result<(), Error> {
        for (stream, (name, _)) in self.streams.iter().zip(STREAMS) {
            let rising = stream.at.iter().all(|at| at.is_finite())
                && stream
                    .at
                    .windows(2)
                    .all(|pair| matches!(pair, [a, b] if a < b));
            if !rising {
                return Err(refused(
                    format!("`{name}`'s instants do not increase"),
                    name,
                ));
            }
        }
        Ok(())
    }

    /// The days it answers for.
    #[must_use]
    pub const fn run(&self) -> Interval {
        self.run
    }

    /// The sky it was found in: the hash of all that shapes one.
    #[must_use]
    pub const fn sky(&self) -> Hash {
        self.sky
    }

    /// The hash its bytes close with.
    #[must_use]
    pub const fn hash(&self) -> Hash {
        self.hash
    }

    pub(crate) const fn streams(&self) -> &[Stream; STREAM_COUNT] {
        &self.streams
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::*;

    fn stream(first: u32, step: f64, count: u32) -> Stream {
        Stream {
            first,
            at: (0..count)
                .map(|n| 2_415_020.5 + f64::from(n) * step + (f64::from(n) * 0.7).sin() * 0.03)
                .collect(),
        }
    }

    fn pack() -> ChangePack {
        ChangePack::of(
            Hash::of(b"a sky"),
            Interval::literal(2_415_022.5, 2_415_100.5),
            [
                stream(59, 0.49, 200),
                stream(3, 1.01, 100),
                stream(26, 0.94, 100),
                stream(0, 2.3, 40),
                stream(11, 30.4, 4),
                stream(0, 29.5, 6),
            ],
        )
        .unwrap()
    }

    /// Bytes with their closing hash made right again, so that a test
    /// reaches the check past it.
    fn sealed(mut body: Vec<u8>) -> Vec<u8> {
        let hash = Hash::of(&body);
        body.extend_from_slice(hash.bytes());
        body
    }

    #[test]
    fn a_pack_reads_back_to_the_bit() {
        let pack = pack();
        assert_eq!(ChangePack::from_bytes(&pack.to_bytes()).unwrap(), pack);
    }

    #[test]
    fn every_order_sums_back() {
        let at = stream(0, 0.49, 50).at;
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
    fn a_cut_begins_at_its_own_place() {
        let stream = stream(59, 1.0, 10);
        let (first, at) = stream.within(stream.at[2], stream.at[4], 60);
        assert_eq!((first, at), (1, &stream.at[2..=4]));
        assert_eq!(stream.within(0.0, 1.0, 60).1, [0.0; 0]);
        assert_eq!(stream.within(5.0, 1.0, 60).1, [0.0; 0]);
    }

    #[test]
    fn a_month_is_read_between_the_new_moons_either_side() {
        let pack = pack();
        let [.., moons] = pack.streams();
        let month = |from: f64| {
            crate::limb::lunar_month_packed(&pack, Interval::literal(from, from + 1.0))
                .map(|month| (month.span.from.get(), month.span.to.get()))
        };
        let (one, two) = (moons.at[1], moons.at[2]);
        assert_eq!(month(one), Some((one, two)));
        assert_eq!(month(two - 0.25), Some((one, two)));
        assert_eq!(month(two), Some((two, moons.at[3])));
        // Outside the run the month is searched for, whatever the stream
        // holds there.
        assert_eq!(month(2_415_021.5), None);
        assert_eq!(month(2_415_101.5), None);
    }

    #[test]
    fn a_pack_that_is_not_one_is_refused_by_name() {
        let good = pack().to_bytes();
        let field = |bytes: &[u8]| {
            ChangePack::from_bytes(bytes)
                .unwrap_err()
                .field()
                .map(str::to_string)
        };
        assert_eq!(field(b"{}").as_deref(), Some("format"));
        assert_eq!(field(&good[..20]).as_deref(), Some("hash"));
        let mut changed = good.clone();
        changed[100] ^= 1;
        assert_eq!(field(&changed).as_deref(), Some("hash"));

        let body = &good[..good.len() - HASH_BYTES];
        // The run is 8 + 32 bytes in, and the first stream 16 past it.
        let mut backwards = body.to_vec();
        backwards[40..48].copy_from_slice(&9e9_f64.to_le_bytes());
        assert_eq!(field(&sealed(backwards)).as_deref(), Some("run"));
        let mut counted = body[..56].to_vec();
        push_varint(&mut counted, u64::MAX);
        assert_eq!(field(&sealed(counted)).as_deref(), Some("elongation"));
        let mut long = body.to_vec();
        long.push(0);
        assert_eq!(field(&sealed(long)).as_deref(), Some("pack"));
        let mut falling = pack();
        falling.streams[1].at.reverse();
        assert_eq!(field(&sealed(falling.body())).as_deref(), Some("nakshatra"));
        for end in 56..body.len() {
            assert!(ChangePack::from_bytes(&sealed(body[..end].to_vec())).is_err());
        }
    }
}
