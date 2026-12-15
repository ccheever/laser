use crate::bridge::ffi;
use exact_core::style_ir::{
    Align, CalcExpr, Direction, Display, FlexDirection, InsetLength, StylePropId as P,
    StyleValue as V,
};
use exact_kernel_style::{RowValue, StyleId, StyleProps};
pub(super) fn supports(p: P) -> bool {
    ffi::cl_box_supports(p.0.into()).unwrap()
}
pub(super) fn lower(
    p: P,
    k: StyleId,
    patch: &StyleProps,
    original: &exact_plan::Value,
) -> Option<V> {
    let (row, word) = box_rows::box_row(p.0, k, patch);
    let mut dst = [0; 2];
    let tag = ffi::cl_box_lower(
        &row,
        word.as_bytes(),
        original.as_str().unwrap_or("").as_bytes(),
        &mut dst,
    )
    .unwrap();
    let [a, b] = dst;
    Some(match tag {
        0 => return None,
        1 => V::Length(a as i32),
        2 => V::Percent(a as i32),
        3 => V::Auto,
        5 => V::Display([Display::Block, Display::Flex, Display::None, Display::Grid][a as usize]),
        6 => V::FlexDirection([FlexDirection::Row, FlexDirection::Column][a as usize]),
        7 => V::Align(
            [
                Align::Start,
                Align::Center,
                Align::End,
                Align::Stretch,
                Align::FlexStart,
                Align::FlexEnd,
                Align::Baseline,
            ][a as usize],
        ),
        8 => V::Direction([Direction::Ltr, Direction::Rtl][a as usize]),
        12 => V::Keyword(a as u16),
        13 => V::Factor(a),
        17 => V::Points(a),
        26 => V::Rem(a),
        32 => V::Hairline,
        40 => match patch.get(k) {
            RowValue::Dimension(d) => V::Math(super::math::intern(d)),
            _ => unreachable!(),
        },
        41 => V::Em(a),
        42 => V::Calc(CalcExpr {
            length: a as i32,
            basis_points: b as i32,
        }),
        43 => V::Inset(InsetLength {
            adjustment: a as i32,
            edge: b as u8,
        }),
        _ => panic!("unexpected box result {tag}"),
    })
}
