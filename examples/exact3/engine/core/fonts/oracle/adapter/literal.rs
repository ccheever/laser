pub fn clears(text: &str) -> bool {
    core_k::core_clears(text.as_bytes()).unwrap()
}

pub fn basis_points(s: &str) -> Option<i32> {
    let n = core_k::core_basis_points(s.as_bytes()).unwrap();
    (n >= 0).then_some(n)
}

pub fn scrollbar_width(s: &str) -> Option<u16> {
    core_k::core_scrollbar_width(s.as_bytes())
        .unwrap()
        .try_into()
        .ok()
}
pub fn scroll_snap_type(s: &str) -> Option<u16> {
    core_k::core_scroll_snap_type(s.as_bytes())
        .unwrap()
        .try_into()
        .ok()
}
pub fn scroll_snap_align(s: &str) -> Option<u16> {
    core_k::core_scroll_snap_align(s.as_bytes())
        .unwrap()
        .try_into()
        .ok()
}
pub fn scroll_snap_type_axes(code: u8) -> (bool, bool, bool) {
    let bits = core_k::core_scroll_snap_type_axes(code).unwrap();
    (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0)
}
pub fn scroll_snap_align_along(code: u8, vertical: bool) -> u8 {
    core_k::core_scroll_snap_align_along(code, vertical).unwrap()
}

pub fn fractional_points(property: P, points: f32) -> Option<V> {
    core_k::core_accepts_fraction(property.0.into(), points.to_bits())
        .unwrap()
        .then_some(V::Points(points.to_bits()))
}

pub fn value(property: P, input: Literal<'_>) -> Option<V> {
    value_in(property, input, Some(super::named::NAMED_STYLES))
}

pub fn value_in(
    property: P,
    input: Literal<'_>,
    names: Option<super::named::NamedStyles>,
) -> Option<V> {
    let (kind, bits, s) = match input {
        Literal::Bool(b) => (0, b as u64, ""),
        Literal::Number(n) => (1, n.to_bits(), ""),
        Literal::Str(s) => (2, 0, s),
    };
    let link = names.map_or(0, |v| v.k_link);
    let mut dst = [0; 2];
    let tag =
        core_k::core_literal_export(property.0.into(), kind, bits, s.as_bytes(), link, &mut dst)
            .unwrap();
    let [a, _] = dst;
    Some(match tag {
        0 => return None,
        1 => V::Length(a as i32),
        2 => V::Percent(a as i32),
        3 => V::Auto,
        4 => V::Color(a),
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
        14 => V::NamedFont(a as u16),
        15 => V::HeadingWeight,
        17 => V::Points(a),
        19 => V::ColorPair(dst),
        23 => V::Ratio(dst),
        24 => V::AutoRatio(dst),
        26 => V::Rem(a),
        32 => V::Hairline,
        _ => panic!("unknown style tag {tag}"),
    })
}
