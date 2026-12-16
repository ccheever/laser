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
            (5, BackdropFilter(v)) => {
                let op:Vec<u32>=v.0.iter().flat_map(|op|match op{
                    super::BackdropOp::Blur(n)=>[2,n.to_bits()],
                    super::BackdropOp::Saturate(n)=>[10,n.to_bits()]
                }).collect();
                k::ks_rows_nested(r,&op,&[],&[]).unwrap()
            }
            (6, Dimension(v)) => {
                let (tag,[a,b,_,_],_)=crate::row_json::dim(v);
                k::ks_rows_scalar(request,tag,a as u32,b as u32).unwrap()
            }
            (7, Tracks(v)) => {
                let (words,pool)=tracks(v);
                k::ks_rows_nested(r,&[],&words,&pool).unwrap()
            }
            (8, Transitions(v)) => k::ks_rows_nested(r,&[],&v.0.iter().map(transition).collect::<Vec<_>>(),&[]).unwrap(),
            (9, Animations(v)) => k::ks_rows_nested(r,&[],&v.0.iter().map(animation).collect::<Vec<_>>(),&[]).unwrap(),
            (10, Transform(v)) => k::ks_rows_nested(r,&v.matrix().map(f32::to_bits),&[],&[]).unwrap(),
            (11, TransformOrigin(v)) => {
                let project=|d|{let (t,[a,b,_,_],_)=crate::row_json::dim(d);[t,a as u32,b as u32]};
                k::ks_rows_nested(r,&[project(&v.x),project(&v.y)].concat(),&[],&[]).unwrap()
            }
            (12, AnimationRange(v)) => k::ks_rows_nested(r,&[],&v.words(),&[]).unwrap(),
            (13, ViewTimelineInset(v)) => k::ks_rows_nested(r,&[],&v.words(),&[]).unwrap(),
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
                    let id = k::ks_rows_pending(table,&data,step).unwrap().checked_sub(1).unwrap();
                    let (row, valid) = self.get(StyleId::from_bit(id).unwrap()).k_check(id);
                    step = k::ks_rows_request(&mut table, &mut data, id, row, valid).unwrap();
                }
                _ => unreachable!(),
            }
        }
    }
}
