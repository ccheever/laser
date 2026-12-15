use super::RowValue;
impl RowValue<'_> {
    pub(crate) fn is_finite(&self) -> bool {
        use RowValue::*;
        let mut a = 0;
        let mut b = 0;
        let mut data: &[f32] = &[];
        let (tag, child) = match self {
            Number(v) => {
                a = v.to_bits();
                (1, false)
            }
            Vec2(v) => {
                a = v.x.to_bits() as u64;
                b = v.y.to_bits() as u64;
                (2, false)
            }
            DashArray(v) => {
                data = &v.0;
                (3, false)
            }
            LineHeight(v) => (4, v.is_finite()),
            BackdropFilter(v) => (5, v.is_finite()),
            Dimension(v) => (6, v.is_finite()),
            Tracks(v) => (7, v.is_finite()),
            Transitions(v) => (8, v.is_finite()),
            Animations(v) => (9, v.is_finite()),
            Transform(v) => (10, v.is_finite()),
            TransformOrigin(v) => (11, v.is_finite()),
            AnimationRange(v) => (12, v.is_finite()),
            ViewTimelineInset(v) => (13, v.is_finite()),
            _ => (0, false),
        };
        laser_style::ks_rows_finite(tag, a, b, data, child).unwrap()
    }
}
