use super::{k, name, packed, read, side, write_css, Words};
use RangeName::*;
pub(super) const NAMES: [RangeName; 6] = [Cover, Contain, Entry, Exit, EntryCrossing, ExitCrossing];
fn zero_probe() -> [u64; 4] {
    let a = std::hint::black_box(0.0_f64);
    let b = std::hint::black_box(-0.0_f64);
    [a.min(b), b.min(a), a.max(b), b.max(a)].map(f64::to_bits)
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
        assert!(k::ks_time_offsets(
            self as u32 + 1,
            &zero_probe(),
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
        let slots = k::ks_animation_range(&v).unwrap();
        Some(Self((slots.start != u32::MAX).then(|| {
            [slots.start, slots.end].map(|slot| {
                let edge = k::ks_range_edge(&v, slot).unwrap();
                RangeEdge {
                    name: (edge.name != u32::MAX).then(|| NAMES[edge.name as usize]),
                    offset: side(&v, edge.offset),
                }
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
        let replies = [0, 1].map(|edge| {
            let key = k::ks_range_request(&v, edge).unwrap();
            name(key.into())
                .and_then(&named)
                .map(|p| p.map(f64::to_bits))
        });
        let [start, end] = replies
            .each_ref()
            .map(|p| p.as_ref().map_or(&[][..], |a| a.as_slice()));
        let mut result = [0; 2];
        assert!(k::ks_time_place(
            &v,
            &whole.map(f64::to_bits),
            start,
            end,
            &zero_probe(),
            &mut result
        )
        .unwrap());
        result.map(f64::from_bits)
    }
}
