#[cfg(exact_core_no_std)]
use crate::no_std_prelude::*;
use exact_layout::*;

pub(crate) fn alignment(v: GridAlignment) -> [u32; 3] {
    use GridAlignment::*;
    match v {
        Standard(a) => [0, a as u32, 0],
        Safe(a) => [1, a as u32, 1],
        SelfStart { safe } => [2, 0, safe as u32],
        SelfEnd { safe } => [3, 0, safe as u32],
        Left { safe } => [4, 0, safe as u32],
        Right { safe } => [5, 0, safe as u32],
    }
}
pub(crate) fn align(tag: u32) -> AlignSelf {
    use AlignSelf::*;
    [
        Auto,
        Normal,
        Stretch,
        Start,
        End,
        FlexStart,
        FlexEnd,
        Center,
        Baseline,
        LastBaseline,
    ][tag as usize]
}
#[cfg(gd_capture)]
macro_rules! call {
    ($src:expr,$expected:expr) => {{
        let dst = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| $expected)) {
            Ok(answer) => answer,
            Err(payload) => {
                crate::capture::record($src, &[]);
                std::panic::resume_unwind(payload)
            }
        };
        crate::capture::record($src, &dst);
        dst
    }};
}
#[cfg(not(gd_capture))]
macro_rules! call {
    ($src:expr,$expected:expr) => {{
        let mut dst = [0u32; 48];
        let count = gd_native::gd_geometry_call($src, &mut dst).unwrap();
        assert!(
            count > 0,
            "grid geometry refused an invalid axis, calculation index or overflowing offset"
        );
        dst
    }};
}
pub(crate) use call;

pub(crate) type U = LayoutUnit;

// Every value above one is invalid. Keep a wide invalid index invalid.
pub(crate) fn axis_word(axis: usize) -> u32 {
    u32::try_from(axis).unwrap_or(u32::MAX)
}

pub(crate) fn word_count(n: usize) -> u32 {
    u32::try_from(n).expect("geometry input count exceeds u32")
}
pub(crate) fn raw(v: U) -> u32 {
    v.raw() as u32
}
pub(crate) fn u(x: u32) -> U {
    U::from_raw(x as i32)
}
pub(crate) fn wide(x: u64) -> [u32; 2] {
    [x as u32, (x >> 32) as u32]
}
pub(crate) fn join(x: &[u32]) -> u64 {
    u64::from(x[0]) | (u64::from(x[1]) << 32)
}
pub(crate) fn optional(v: Option<U>) -> [u32; 2] {
    [v.is_some() as u32, raw(v.unwrap_or_default())]
}
pub(crate) fn option(v: &[u32]) -> Option<U> {
    (v[0] != 0).then(|| u(v[1]))
}
pub(crate) fn axes(v: [bool; 2]) -> u32 {
    v[0] as u32 | ((v[1] as u32) << 1)
}
pub(crate) fn flags(x: u32) -> [bool; 2] {
    [x & 1 != 0, x & 2 != 0]
}
pub(crate) fn writing(w: Writing) -> [u32; 2] {
    [w.mode as u32, w.direction as u32]
}
pub(crate) fn read_writing(x: &[u32]) -> Writing {
    use WritingMode::*;
    Writing {
        mode: [HorizontalTb, VerticalRl, VerticalLr, SidewaysRl, SidewaysLr][x[0] as usize],
        direction: [Direction::Ltr, Direction::Rtl][x[1] as usize],
    }
}
pub(crate) fn trbl(s: LayoutSides) -> [u32; 4] {
    [s.top, s.right, s.bottom, s.left].map(raw)
}
pub(crate) fn read_sides(x: &[u32]) -> LayoutSides {
    LayoutSides {
        top: u(x[0]),
        right: u(x[1]),
        bottom: u(x[2]),
        left: u(x[3]),
    }
}
pub(crate) fn rect(r: LayoutRect) -> [u32; 4] {
    [r.x, r.y, r.width, r.height].map(raw)
}
pub(crate) fn read_rect(x: &[u32]) -> LayoutRect {
    LayoutRect {
        x: u(x[0]),
        y: u(x[1]),
        width: u(x[2]),
        height: u(x[3]),
    }
}
pub(crate) fn ratio(r: Option<AspectRatio>) -> [u32; 2] {
    r.map(AspectRatio::gd_geo_bits).unwrap_or_default()
}
pub(crate) fn length(v: LengthValue) -> [u32; 5] {
    use LengthValue::*;
    match v {
        Auto => [0; 5],
        Px(x) => [1, x.to_bits(), 0, 0, 0],
        Percent(x) => [2, x.to_bits(), 0, 0, 0],
        AuthoredPercent(p) => {
            let [a, b, c] = p.gd_geo_words();
            [3, 0, a, b, c]
        }
        Calc(id) => [4, id.0, 0, 0, 0],
        Keyword(k) => [5, k as u32, 0, 0, 0],
    }
}
pub(crate) fn table(x: &mut Vec<u32>, calc: &CalcTable) {
    let (compare, entries) = calc.gd_geo_table();
    let n = entries
        .len()
        .checked_mul(7)
        .and_then(|n| n.checked_add(x.len() + 1));
    word_count(n.expect("geometry input count overflow"));
    x.push(compare as u32);
    for e in entries {
        x.extend(wide(e.px.to_bits()));
        x.extend(wide(e.fraction.to_bits()));
        x.extend(e.percent.gd_geo_words());
    }
}
pub(crate) fn align_style(x: &mut Vec<u32>, s: &BoxStyle, parent: bool) {
    x.extend(writing(s.writing));
    if parent {
        x.extend(alignment(s.grid_container.justify_items));
        x.extend(alignment(s.grid_container.align_items));
        x.push(s.align_items as u32);
    } else {
        x.extend(alignment(s.grid_item.justify_self));
        x.extend(alignment(s.grid_item.align_self));
        x.push(s.align_self as u32);
    }
}
pub(crate) fn style_words(op: u32, s: &BoxStyle) -> Vec<u32> {
    let mut x = vec![op];
    x.extend(writing(s.writing));
    let leaf = match s.leaf_sizing {
        LeafSizing::Intrinsic => 0,
        LeafSizing::Block { .. } => 1,
        LeafSizing::BlockText => 2,
        LeafSizing::Replaced { .. } => 3,
        LeafSizing::Button => 4,
    };
    x.extend([
        s.display as u32,
        leaf,
        s.box_sizing as u32,
        s.aspect_ratio_content_box as u32,
        s.aspect_ratio.is_some() as u32,
    ]);
    x.extend(ratio(s.aspect_ratio));
    x.extend(s.overflow.map(|o| o as u32));
    x.extend(trbl(s.border));
    x.extend(trbl(s.scrollbar_gutter));
    x.push(
        s.trimmed_margins
            .iter()
            .enumerate()
            .fold(0, |bits, (i, &b)| bits | ((b as u32) << i)),
    );
    x.extend([s.justify_content as u32, s.align_content as u32]);
    for values in [&s.size[..], &s.min_size, &s.max_size, &s.margin, &s.padding] {
        for &v in values {
            x.extend(length(v));
        }
    }
    x.extend(alignment(s.grid_item.justify_self));
    x.extend(alignment(s.grid_item.align_self));
    x.extend([s.align_self as u32, s.position as u32]);
    assert_eq!(x.len(), 101);
    x
}
pub(crate) fn offer(v: Available) -> [u32; 2] {
    match v {
        Available::Definite(x) => [0, raw(x)],
        Available::MinContent => [1, 0],
        Available::MaxContent => [2, 0],
    }
}
pub(crate) fn read_offer(x: &[u32]) -> Available {
    match x[0] {
        0 => Available::Definite(u(x[1])),
        1 => Available::MinContent,
        2 => Available::MaxContent,
        _ => unreachable!(),
    }
}
pub(crate) fn fixed(v: Option<(U, Definite)>) -> [u32; 3] {
    v.map(|(x, b)| [1, raw(x), b.0 as u32]).unwrap_or_default()
}
pub(crate) fn read_fixed(x: &[u32]) -> Option<(U, Definite)> {
    (x[0] != 0).then(|| (u(x[1]), Definite(x[2] != 0)))
}
pub(crate) fn space_words(x: &mut Vec<u32>, s: &ConstraintSpace) {
    x.extend(writing(s.writing));
    x.extend(wide(s.env.0));
    for v in s.available {
        x.extend(offer(v))
    }
    for v in s.fixed {
        x.extend(fixed(v))
    }
    for v in s.percent_basis {
        x.extend(optional(v))
    }
}
pub(crate) fn diagnostic(code: u32) -> Result<(), UnitDiagnostic> {
    match code {
        0 => Ok(()),
        1 => Err(UnitDiagnostic::NanInput),
        2 => Err(UnitDiagnostic::Saturated),
        7 => Err(UnitDiagnostic::NeedsIntrinsicSize),
        _ => unreachable!(),
    }
}
#[cfg(gd_capture)]
pub(crate) fn answer<T>(
    r: Result<T, UnitDiagnostic>,
    encode: impl FnOnce(T) -> Vec<u32>,
) -> Vec<u32> {
    match r {
        Ok(v) => {
            let mut result = vec![0];
            result.extend(encode(v));
            result
        }
        Err(e) => vec![match e {
            UnitDiagnostic::NanInput => 1,
            UnitDiagnostic::Saturated => 2,
            UnitDiagnostic::NeedsIntrinsicSize => 7,
            _ => unreachable!(),
        }],
    }
}
