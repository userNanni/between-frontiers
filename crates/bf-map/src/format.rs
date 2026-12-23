//! Writing and reading `provinces.arcs`.

use std::fmt;

use crate::{Arc, Arcs, Point};

const MAGIC: &[u8; 8] = b"BFARCS1\n";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadError {
    /// Not an arcs file, or one of another version.
    Magic,
    /// The file ends in the middle of a value.
    Truncated,
    /// Bytes left after the last arc.
    TrailingBytes,
    /// A value out of its range; what it was.
    Invalid(&'static str),
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Magic => write!(f, "not an arcs file of this version"),
            Self::Truncated => write!(f, "the arcs file is cut short"),
            Self::TrailingBytes => write!(f, "bytes after the last arc"),
            Self::Invalid(what) => write!(f, "invalid {what} in the arcs file"),
        }
    }
}

impl std::error::Error for ReadError {}

fn put(out: &mut Vec<u8>, mut v: u32) {
    while v >= 0x80 {
        out.push(v as u8 | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

fn zigzag(v: i32) -> u32 {
    ((v << 1) ^ (v >> 31)) as u32
}

fn unzigzag(v: u32) -> i32 {
    (v >> 1) as i32 ^ -((v & 1) as i32)
}

struct Reader<'a> {
    bytes: &'a [u8],
}

impl Reader<'_> {
    fn u32(&mut self) -> Result<u32, ReadError> {
        let mut v = 0u32;
        for shift in (0..35).step_by(7) {
            let (&b, rest) = self.bytes.split_first().ok_or(ReadError::Truncated)?;
            self.bytes = rest;
            let bits = u32::from(b & 0x7F);
            if shift == 28 && bits > 0x0F {
                break;
            }
            v |= bits << shift;
            if b & 0x80 == 0 {
                return Ok(v);
            }
        }
        Err(ReadError::Invalid("varint"))
    }

    /// A count of items that take at least `size` bytes each, so a corrupt count cannot ask for
    /// more memory than the file justifies.
    fn count(&mut self, size: usize) -> Result<usize, ReadError> {
        let n = self.u32()? as usize;
        if n > self.bytes.len() / size {
            return Err(ReadError::Truncated);
        }
        Ok(n)
    }
}

impl Arcs {
    pub fn to_bytes(&self) -> Vec<u8> {
        let points: usize = self.arcs.iter().map(|a| a.points.len()).sum();
        let mut out = Vec::with_capacity(points * 3 + self.arcs.len() * 8 + 64);
        out.extend_from_slice(MAGIC);
        for v in [
            self.width,
            self.height,
            self.scale,
            u32::from(self.provinces),
            self.arcs.len() as u32,
            points as u32,
        ] {
            put(&mut out, v);
        }
        let mut at: Point = (0, 0);
        for arc in &self.arcs {
            put(&mut out, u32::from(arc.left));
            put(&mut out, u32::from(arc.right));
            put(&mut out, arc.points.len() as u32);
            for &(x, y) in &arc.points {
                put(&mut out, zigzag(x - at.0));
                put(&mut out, zigzag(y - at.1));
                at = (x, y);
            }
        }
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ReadError> {
        let bytes = bytes.strip_prefix(MAGIC).ok_or(ReadError::Magic)?;
        let mut r = Reader { bytes };
        let (width, height, scale) = (r.u32()?, r.u32()?, r.u32()?);
        if width == 0 || height == 0 || scale == 0 {
            return Err(ReadError::Invalid("size"));
        }
        let max = width.max(height).checked_mul(scale);
        if max.is_none_or(|m| m > i32::MAX as u32) {
            return Err(ReadError::Invalid("size"));
        }
        let provinces =
            u16::try_from(r.u32()?).map_err(|_| ReadError::Invalid("province count"))?;
        let arc_count = r.count(7)?;
        let point_count = r.u32()? as usize;
        let mut total = 0;
        let mut at: Point = (0, 0);
        let mut arcs = Vec::with_capacity(arc_count);
        for _ in 0..arc_count {
            let mut side = || match u16::try_from(r.u32()?) {
                Ok(id) if id <= provinces => Ok(id),
                _ => Err(ReadError::Invalid("province id")),
            };
            let (left, right) = (side()?, side()?);
            if left == right {
                return Err(ReadError::Invalid("arc with one province on both sides"));
            }
            let n = r.count(2)?;
            if n < 2 {
                return Err(ReadError::Invalid("arc length"));
            }
            total += n;
            let mut points = Vec::with_capacity(n);
            for _ in 0..n {
                let (dx, dy) = (unzigzag(r.u32()?), unzigzag(r.u32()?));
                at = match (at.0.checked_add(dx), at.1.checked_add(dy)) {
                    (Some(x), Some(y)) => (x, y),
                    _ => return Err(ReadError::Invalid("coordinate")),
                };
                points.push(at);
            }
            arcs.push(Arc {
                left,
                right,
                points,
            });
        }
        if total != point_count {
            return Err(ReadError::Invalid("point count"));
        }
        if !r.bytes.is_empty() {
            return Err(ReadError::TrailingBytes);
        }
        Ok(Self {
            width,
            height,
            scale,
            provinces,
            arcs,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Arcs {
        Arcs {
            width: 8192,
            height: 4103,
            scale: 128,
            provinces: 300,
            arcs: vec![
                Arc {
                    left: 0,
                    right: 300,
                    points: vec![(1_048_576, 5), (0, 525_000), (-3, 7), (1_048_576, 5)],
                },
                Arc {
                    left: 2,
                    right: 1,
                    points: vec![(64, 64), (63, 65)],
                },
            ],
        }
    }

    #[test]
    fn round_trip() {
        let arcs = sample();
        assert_eq!(Arcs::from_bytes(&arcs.to_bytes()), Ok(arcs));
    }

    #[test]
    fn varints_keep_the_extremes() {
        for v in [0, 1, -1, 63, -64, 64, i32::MAX, i32::MIN] {
            let mut out = Vec::new();
            put(&mut out, zigzag(v));
            assert_eq!(Reader { bytes: &out }.u32().map(unzigzag), Ok(v));
        }
    }

    #[test]
    fn a_damaged_file_is_refused() {
        let bytes = sample().to_bytes();
        for cut in 0..bytes.len() {
            assert!(Arcs::from_bytes(&bytes[..cut]).is_err(), "cut at {cut}");
        }
        let mut longer = bytes.clone();
        longer.push(0);
        assert_eq!(Arcs::from_bytes(&longer), Err(ReadError::TrailingBytes));
        let mut other = bytes;
        other[6] = b'9';
        assert_eq!(Arcs::from_bytes(&other), Err(ReadError::Magic));
    }
}
