impl Insets {
    pub fn union(self, other: Self) -> Self {
        Self(std::array::from_fn(|i| {
            ash::ash_union(self.0[i], other.0[i]).unwrap()
        }))
    }
}
pub(crate) fn valid_extent([w, h]: [u32; 2]) -> bool {
    ash::ash_extent(w, h).unwrap()
}
impl RawViewFacts {
    pub fn derive(self) -> Option<ViewFacts> {
        let rects = [
            self.status.0,
            self.navigation.0,
            self.caption.0,
            self.cutout.0,
        ];
        let mut dest = [0; 9];
        ash::ash_derive(
            self.width_px,
            self.height_px,
            self.density.to_bits(),
            rects.as_flattened(),
            &mut dest,
        )
        .unwrap()
        .then(|| ViewFacts {
            pixels: [dest[0], dest[1]],
            density: f32::from_bits(dest[2]),
            points: [dest[3], dest[4]].map(f32::from_bits),
            safe_area: [dest[5], dest[6], dest[7], dest[8]].map(f32::from_bits),
        })
    }
}
