use exact_kernel_style::{
    props::{PropList, PropValue},
    style::{Dimension as D, Env},
    svg::{filter::ks_filter, length::AttributeLength, shape::ks_rectangle, *},
    PropId,
};
fn attribute(list: bool) -> AttributeLength {
    AttributeLength {
        list,
        keywords: &["left", "center", "right"],
    }
}
fn view(s: &str) -> Option<ViewBox> {
    let mut p = PropList::new();
    p.set(PropId::ViewBox, PropValue::Str(s.into()));
    view_box(&p)
}
fn dim(d: &D) -> u64 {
    match d {
        D::Points(v) => (1u64 << 32) | u64::from(v.to_bits()),
        D::Percent(v) => (2u64 << 32) | u64::from(v.to_bits()),
        _ => unreachable!(),
    }
}
fn shape_words(path: Option<Path>) -> Vec<u32> {
    let mut rows = Vec::new();
    if let Some(p) = path {
        for seg in p.0 {
            let (tag, f) = match seg {
                Seg::Move(x, y) => (1, [0., 0., 0., 0., x, y]),
                Seg::Line(x, y) => (2, [0., 0., 0., 0., x, y]),
                Seg::Cubic(a, b, c, d, x, y) => (3, [a, b, c, d, x, y]),
                Seg::Close => (4, [0.; 6]),
            };
            rows.push(tag);
            rows.extend(f.map(|v| {
                if v.is_nan() {
                    f32::NAN.to_bits()
                } else {
                    v.to_bits()
                }
            }));
        }
    }
    rows
}
