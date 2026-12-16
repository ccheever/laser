use exact_store_api::{Batch, Bound, Operation, Range, Refusal};
use kbridge::ffi::wh_packet;
pub(crate) fn invalid() -> Refusal {
    Refusal::HostFailure("invalid byte store request".into())
}
pub(crate) struct Packet<'a>(&'a [u8]);
impl<'a> Packet<'a> {
    pub(crate) fn new(data: &'a [u8]) -> Self {
        Self(data)
    }
    fn decode(&self, mode: u32, reverse: bool) -> Result<([u32; 3], Vec<u32>), Refusal> {
        let mut h = [0; 3];
        let mut rows = Vec::new();
        loop {
            match wh_packet(self.0, mode, reverse, &mut h, &mut rows).unwrap() {
                0 => return Ok((h, rows)),
                1 => {
                    return Err(Refusal::KeyOutOfBounds {
                        bytes: h[0] as usize,
                    })
                }
                2 => return Err(Refusal::ReservedKey),
                3 => return Err(Refusal::BatchOutOfBounds),
                7 => return Err(invalid()),
                11 => {
                    rows.try_reserve_exact(h[0] as usize)
                        .map_err(|_| Refusal::Full)?;
                    rows.resize(h[0] as usize, 0)
                }
                _ => unreachable!(),
            }
        }
    }
    fn view(&self, r: &[u32]) -> &'a [u8] {
        &self.0[r[0] as usize..][..r[1] as usize]
    }
    pub(crate) fn keys(self) -> Result<Vec<&'a [u8]>, Refusal> {
        let (_, rows) = self.decode(1, false)?;
        Ok(rows.chunks_exact(2).map(|r| self.view(r)).collect())
    }
    pub(crate) fn range(self, reverse: bool) -> Result<Range<'a>, Refusal> {
        let (h, rows) = self.decode(2, reverse)?;
        let bound = |r: &[u32]| {
            if r[0] == 0 {
                return Bound::Unbounded;
            }
            let key = self.view(&r[1..]);
            match r[0] {
                1 => Bound::Included(key),
                2 => Bound::Excluded(key),
                _ => unreachable!(),
            }
        };
        Ok(Range {
            lo: bound(&rows),
            hi: bound(&rows[3..]),
            limit: h[1] as usize,
            reverse: h[2] != 0,
        })
    }
    pub(crate) fn batch(self) -> Result<Batch, Refusal> {
        let (_, rows) = self.decode(3, false)?;
        Batch::new(rows.chunks_exact(4).map(|r| {
            let k = self.view(r).to_vec();
            match r[3] {
                u32::MAX => Operation::Delete(k),
                _ => Operation::Put(k, self.view(&r[2..]).to_vec()),
            }
        }))
    }
}
#[cfg(test)]
#[path = "../tests/packet/unit.rs"]
mod tests;
