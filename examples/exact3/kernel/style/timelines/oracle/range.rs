use super::{k, name, offset, packed, read, write_css, Words};
use RangeName::*;
pub(super) const NAMES: [RangeName; 6] = [Cover, Contain, Entry, Exit, EntryCrossing, ExitCrossing];
fn zero_signs() -> u32 {
    let a = std::hint::black_box(0.0_f64);
    let b = std::hint::black_box(-0.0_f64);
    [a.min(b), b.min(a), a.max(b), b.max(a)]
        .into_iter()
        .enumerate()
        .fold(0, |mask, (i, v)| {
            mask | ((v.is_sign_negative() as u32) << i)
        })
}
impl Offset {
    pub fn along(self, start: f64, end: f64) -> f64 {
        f64::from_bits(k::ks_offset_along(packed(self), start.to_bits(), end.to_bits()).unwrap())
    }
}
impl RangeName {
    pub fn name(self) -> &'static str {
        let part = k::ks_range_name_name(self as u32 + 1).unwrap();
        &SPELLINGS[part.first as usize..][..part.count as usize]
    }
    pub fn offsets(self, start: f64, size: f64, port: f64, inset: [f64; 2]) -> [f64; 2] {
        let mut result = [0; 2];
        assert!(k::ks_range_name_offsets(
            self as u32 + 1,
            zero_signs(),
            &[start, size, port, inset[0], inset[1]].map(f64::to_bits),
            &mut result
        )
        .unwrap());
        result.map(f64::from_bits)
    }
}
impl AnimationRange {
    pub fn parse(css: &str) -> Option<Self> {
        let (v, _) = read(4, css)?;
        Some(Self((v[0] != 0).then(|| {
            std::array::from_fn(|i| RangeEdge {
                name: name(v[1 + i]),
                offset: offset(v[3 + i]),
            })
        })))
    }
    fn words(&self) -> Words {
        let Some([a, b]) = self.0 else { return [0; 5] };
        [
            1,
            a.name.map_or(0, |v| v as u64 + 1),
            b.name.map_or(0, |v| v as u64 + 1),
            packed(a.offset),
            packed(b.offset),
        ]
    }
    pub fn css(&self) -> String {
        write_css(4, self.words(), "")
    }
    pub fn is_finite(&self) -> bool {
        k::ks_timeline_finite(&self.words()).unwrap()
    }
    pub fn lengths(&self) -> Option<[f32; 2]> {
        let v = self.words();
        k::ks_animation_range_lengths(&v)
            .unwrap()
            .then(|| [v[3], v[4]].map(|x| f32::from_bits(x as u32)))
    }
    pub fn place(
        &self,
        whole: [f64; 2],
        named: impl Fn(RangeName) -> Option<[f64; 2]>,
    ) -> [f64; 2] {
        let v = self.words();
        let mut basis = [0; 6];
        let mut flags = 0u32;
        basis[..2].copy_from_slice(&whole.map(f64::to_bits));
        for i in 0..2 {
            let key = k::ks_animation_range_request(&v, i as u32).unwrap();
            if let Some(pair) = name(key.into()).and_then(&named) {
                basis[2 + 2 * i..4 + 2 * i].copy_from_slice(&pair.map(f64::to_bits));
                flags |= 1 << i;
            }
        }
        let mut result = [0; 2];
        assert!(k::ks_animation_range_place(&v, &basis, flags, zero_signs(), &mut result).unwrap());
        result.map(f64::from_bits)
    }
}
