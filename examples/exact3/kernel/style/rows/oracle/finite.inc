use super::RowValue;
use crate::generated::{StyleId, StyleProps};
use laser_style as k;

impl RowValue<'_> {
    fn k_check(&self, id: u32) -> (k::KsRowValue, bool) {
        use RowValue::*;
        // Project the declaration ordinal and the primitive payload.
        // Every other handle borrows this row's original storage.
        let mut r = k::KsRowValue {
            tag: 0,
            payload: id,
            bits: 0,
        };
        let mut lanes: &[f32] = &[];
        r.tag = match self {
            LineHeight(_) => 0,
            ClipPath(_) => 1,
            ShapeOutside(_) => 2,
            AspectRatio(_) => 3,
            PositionTryFallbacks(_) => 4,
            DragTimeline(_) => 5,
            AnimationTimeline(_) => 6,
            AnimationRange(_) => 7,
            TimelineScope(_) => 8,
            TimelineName(_) => 9,
            ViewTimelineInset(_) => 10,
            Paint(_) => 11,
            DashArray(v) => {
                lanes = &v.0;
                12
            }
            Transform(_) => 13,
            TransformOrigin(_) => 14,
            PaintOrder(_) => 15,
            Marker(_) => 16,
            Filter(_) => 17,
            BackgroundImage(_) => 18,
            BoxShadow(_) => 19,
            BackdropFilter(_) => 20,
            TextShadow(_) => 21,
            FontVariations(_) => 22,
            FontFeatures(_) => 23,
            MaskImage(_) => 24,
            CornerShape(_) => 25,
            RotateAxis(_) => 26,
            SymbolPalette(_) => 27,
            Dimension(_) => 28,
            Number(v) => {
                r.bits = v.to_bits();
                29
            }
            ColorValue(_) => 30,
            Vec2(v) => {
                r.bits = u64::from(v.x.to_bits()) | (u64::from(v.y.to_bits()) << 32);
                31
            }
            Enum(_) => 32,
            Tracks(_) => 33,
            Placement(_) => 34,
            Transitions(_) => 35,
            Animations(_) => 36,
        };
        let request = k::ks_rows_action(r.tag).unwrap();
        let answer = match (request, self) {
            (0..=3, _) => false,
            (4, LineHeight(v)) => {
                let (tag,bits)=v.k_height();
                k::ks_rows_scalar(request,tag,bits,0).unwrap()
            },
            (5, BackdropFilter(v)) => v.is_finite(),
            (6, Dimension(v)) => {
                let (tag,[a,b,_,_],_)=crate::row_json::dim(v);
                k::ks_rows_scalar(request,tag,a as u32,b as u32).unwrap()
            },
            (7, Tracks(v)) => v.is_finite(),
            (8, Transitions(v)) => v.is_finite(),
            (9, Animations(v)) => v.is_finite(),
            (10, Transform(v)) => v.is_finite(),
            (11, TransformOrigin(v)) => v.is_finite(),
            (12, AnimationRange(v)) => v.is_finite(),
            (13, ViewTimelineInset(v)) => v.is_finite(),
            _ => unreachable!(),
        };
        let valid = k::ks_rows_finite(request, r.bits, r.bits >> 32, lanes, answer).unwrap();
        (r, valid)
    }

    pub(crate) fn is_finite(&self) -> bool {
        self.k_check(256).1
    }
}

impl StyleProps {
    pub(crate) fn k_check_finite(&self) -> Result<(), StyleId> {
        let mut ids = [0; 256];
        let n = k::ks_rows_ids(&self.mask.words, &mut ids).unwrap() as usize;
        let mut data = [0; 520];
        let mut table = k::ks_rows_snapshot(&ids[..n], &self.written.words, &mut data).unwrap();
        let mut step =
            k::ks_rows_request(&mut table, &mut data, 256, Default::default(), false).unwrap();
        loop {
            match step {
                1 => return Ok(()),
                256..=511 => return Err(StyleId::from_bit(step - 256).unwrap()),
                512..=767 => {
                    let id = step - 512;
                    let (row, valid) = self.get(StyleId::from_bit(id).unwrap()).k_check(id);
                    step = k::ks_rows_request(&mut table, &mut data, id, row, valid).unwrap();
                }
                _ => unreachable!(),
            }
        }
    }
}
