use crate::{k, result};
fn check_size(enc: Encoding, side: u32, chain: bool) {
    if cfg!(debug_assertions) {
        match k::ga_mip_overflow(enc as _, side, chain).unwrap() {
            0 => (),
            1 => panic!("attempt to multiply with overflow"),
            2 => panic!("attempt to add with overflow"),
            _ => unreachable!(),
        }
    }
}
impl Encoding {
    pub const PRIORITY: [Self; 4] = [Self::Astc4x4, Self::Astc8x8, Self::Bc7, Self::Rgba8];
    pub fn from_byte(x: u8) -> Option<Self> {
        [Self::Rgba8, Self::Astc4x4, Self::Astc8x8, Self::Bc7]
            .get(k::ga_encoding(x.into()).unwrap() as usize)
            .copied()
    }
    pub fn bit(self) -> u8 {
        k::ga_bit(self as _).unwrap() as u8
    }
    pub fn block_size(self) -> u32 {
        k::ga_block(self as _).unwrap()
    }
    pub fn bytes_per_block(self) -> u32 {
        k::ga_unit(self as _).unwrap()
    }
    pub fn level_bytes(self, n: u32) -> usize {
        check_size(self, n, false);
        k::ga_level_bytes(self as _, n).unwrap() as _
    }
    pub fn chain_bytes(self, n: u32) -> usize {
        check_size(self, n, true);
        k::ga_chain_bytes(self as _, n).unwrap() as _
    }
}
impl EncodingSet {
    pub const EMPTY: Self = Self(0);
    pub const RGBA8: Self = Self(1);
    pub const ASTC_4X4: Self = Self(2);
    pub const ASTC_8X8: Self = Self(4);
    pub const BC7: Self = Self(8);
    pub const ALL: Self = Self(15);
    pub fn of(e: Encoding) -> Self {
        Self(e.bit())
    }
    pub fn union(self, b: Self) -> Self {
        Self(k::ga_union(self.0.into(), b.0.into()).unwrap() as _)
    }
    pub fn with(self, e: Encoding) -> Self {
        self.union(Self::of(e))
    }
    pub fn contains(self, e: Encoding) -> bool {
        k::ga_contains(self.0.into(), e as _).unwrap()
    }
    pub fn bits(self) -> u8 {
        k::ga_bits(self.0.into()).unwrap() as u8
    }
}
impl<'a> Mips<'a> {
    pub fn read(bytes: &'a [u8]) -> Result<Self, Refused> {
        crate::count(bytes.len())?;
        let mut x = [0; 4];
        result(k::ga_mips(bytes, &mut x).unwrap())?;
        Ok(Self {
            bytes,
            size: x[0],
            srgb: x[1] != 0,
            encoding: Encoding::from_byte(x[2] as _).unwrap(),
        })
    }
    pub fn levels(&self) -> u32 {
        k::ga_levels(self.size).unwrap()
    }
    pub fn level(&self, mip: u32) -> Option<(u32, &'a [u8])> {
        let mut x = [0; 3];
        k::ga_level(self.encoding as _, self.size, mip, &mut x)
            .unwrap()
            .then(|| (x[0], &self.bytes[x[1] as usize..x[2] as usize]))
    }
}
pub fn write(size: u32, srgb: bool, bytes: &[u8]) -> Result<Vec<u8>, Refused> {
    write_encoded(size, srgb, Encoding::Rgba8, bytes)
}
pub fn write_encoded(
    size: u32,
    srgb: bool,
    encoding: Encoding,
    src: &[u8],
) -> Result<Vec<u8>, Refused> {
    let mut dst = vec![0; crate::capacity(src.len(), 1, 16)? as usize];
    result(k::ga_write_mips(encoding as _, size, srgb as _, src, &mut dst).unwrap())?;
    Ok(dst)
}
