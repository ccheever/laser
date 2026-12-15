impl ViewFacts {
    pub fn pixels(self) -> Result<[u32; 2], Refusal> {
        use crate::k;
        let [x, y] = self.points;
        let [top, right, bottom, left] = self.safe;
        let v = k::GhView {
            x,
            y,
            scale: self.scale,
            top,
            right,
            bottom,
            left,
        };
        let px = if ROUNDING_BIAS == crate::ROUNDING_BIAS {
            k::gh_pixels(&v)
        } else {
            k::gh_pixels_biased(&v, ROUNDING_BIAS)
        }
        .unwrap();
        crate::dimensions(px)
    }
}
