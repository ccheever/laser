// [inferred] A readable safe baseline; copies are deliberately ordinary byte loops.
// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — strict result and capacity checks
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Empty,
    Length,
    Capacity,
    OffsetZero,
    OffsetBeforeStart,
    EndConditions,
}

fn length(src: &[u8], i: &mut usize, mut len: usize, limit: usize) -> Result<usize, Error> {
    loop {
        let x = *src.get(*i).ok_or(Error::Length)? as usize;
        *i += 1;
        len = len
            .checked_add(x)
            .filter(|&n| n <= limit)
            .ok_or(Error::Length)?;
        if x != 255 {
            return Ok(len);
        }
    }
}

// [inferred] MASK is used only for diagnostic ablations. 15 is the complete decoder;
// 0 parses without copying; 1/2/4 select literal, small-offset and large-offset stores.
// The fourth bit is reserved so all active variants remain visually distinct from zero.
#[inline(never)]
pub fn decode<const MASK: u8>(src: &[u8], dst: &mut [u8]) -> Result<usize, Error> {
    let n = src.len();
    if n == 0 {
        return Err(Error::Empty);
    }
    let cap = dst.len();
    let (mut i, mut o) = (0, 0);
    let mut last_start = None;
    while i < n {
        let token = src[i];
        i += 1;
        let mut lit = (token >> 4) as usize;
        if lit == 15 {
            lit = length(src, &mut i, lit, cap - o)?;
        }
        if lit > n - i {
            return Err(Error::Length);
        }
        if lit > cap - o {
            return Err(Error::Capacity);
        }
        if MASK & 1 != 0 {
            for j in 0..lit {
                dst[o + j] = src[i + j];
            }
        }
        i += lit;
        o += lit;
        if i == n {
            if last_start.is_some_and(|start| lit < 5 || o - start < 12) {
                return Err(Error::EndConditions);
            }
            if cap == 0 && token != 0 {
                return Err(Error::EndConditions);
            }
            return Ok(o);
        }
        if n - i < 2 {
            return Err(Error::Length);
        }
        let offset = u16::from_le_bytes([src[i], src[i + 1]]) as usize;
        i += 2;
        if offset == 0 {
            return Err(Error::OffsetZero);
        }
        if offset > o {
            return Err(Error::OffsetBeforeStart);
        }
        let mut len = (token & 15) as usize + 4;
        if token & 15 == 15 {
            len = length(src, &mut i, len, cap - o)?;
        }
        if len > cap - o {
            return Err(Error::Capacity);
        }
        last_start = Some(o);
        if (offset < 16 && MASK & 2 != 0) || (offset >= 16 && MASK & 4 != 0) {
            for j in 0..len {
                dst[o + j] = dst[o + j - offset];
            }
        }
        o += len;
    }
    Err(Error::EndConditions)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_blocks_and_overlap() {
        for off in 1..=32 {
            let mut src = vec![(off.min(15) << 4) as u8 | 4];
            if off >= 15 {
                src.push((off - 15) as u8);
            }
            src.extend((0..off).map(|x| x as u8));
            src.extend([off as u8, 0, 0x50]);
            src.extend(b"abcde");
            let mut dst = vec![0xcc; off + 13];
            assert_eq!(decode::<15>(&src, &mut dst), Ok(off + 13));
            for j in 0..8 {
                assert_eq!(dst[off + j], (j % off) as u8);
            }
        }
    }
    #[test]
    fn exact_capacity_and_terminal_literals() {
        assert_eq!(decode::<15>(&[0], &mut []), Ok(0));
        assert_eq!(decode::<15>(&[1], &mut []), Err(Error::EndConditions));
        assert_eq!(
            decode::<15>(&[0x50, b'h', b'e', b'l', b'l', b'o'], &mut [0; 5]),
            Ok(5)
        );
        assert_eq!(
            decode::<15>(&[0x50, b'h', b'e', b'l', b'l', b'o'], &mut [0; 4]),
            Err(Error::Capacity)
        );
        assert_eq!(
            decode::<15>(&[0xf0, 255], &mut [0; 1024]),
            Err(Error::Length)
        );
    }
    #[test]
    fn zero_and_prehistory_offsets_refused() {
        for off in [0, 2] {
            let src = [0x14, b'x', off, 0, 0x50, b'a', b'b', b'c', b'd', b'e'];
            assert_eq!(
                decode::<15>(&src, &mut [0; 14]),
                Err(if off == 0 {
                    Error::OffsetZero
                } else {
                    Error::OffsetBeforeStart
                })
            );
        }
    }
}
