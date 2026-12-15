use super::{env, relative::{self, Unit}, Dimension, Env};
use laser_style as k;
pub(super) fn append(out: &mut String, tag: u32, [a, b, c, _]: [u64; 4], d: Option<&Dimension>) {
    let mut buf = [0; 192];
    let len = k::ks_rows_css(tag, a as u32, b as u32, c as u32, &mut buf).unwrap() as usize;
    match (len, d) {
        (256, Some(Dimension::Segment(v, x, y, n))) => env::css(*v, *x, *y, *n, out),
        (257, Some(Dimension::Compare(c))) => env::browser_css(c.clone(), out),
        _ => out.push_str(std::str::from_utf8(&buf[..len]).unwrap()),
    }
}
pub fn number_into(out: &mut String, n: f32) {
    append(out, 32, [n.to_bits() as u64, 0, 0, 0], None)
}
pub fn dimension_into(out: &mut String, d: &Dimension) {
    let (tag, a, _) = crate::row_json::dim(d);
    append(out, tag, a, Some(d))
}
pub fn relative_into(out: &mut String, unit: Unit, value: f32, hairline: Option<&str>) -> bool {
    let mut basis = 0.;
    let (kind, id) = match unit {
        Unit::Rem => (0, 0),
        Unit::Em => (1, 0),
        Unit::Viewport(v) => (2, v as u32),
        Unit::Ramp(_) => {
            if hairline.is_some() {
                basis = unit.basis(16., 16., 1., &Env::default())
            }
            (3, 0)
        }
        Unit::TextStyle(_) => {
            basis = unit.basis(16., 16., 1., &Env::default());
            (4, 0)
        }
        Unit::TextStyleAtMost(_) => (5, 0),
        Unit::Hairline => (6, 0),
        Unit::FontMath(_) => (7, 0),
    };
    let mut buf = [0; 128];
    match k::ks_rows_relative(kind, id, value, basis, hairline.is_some(), &mut buf).unwrap()
        as usize
    {
        0 => return false,
        256 => out.push_str(&unit.capped_css(value)),
        257 => out.push_str(hairline.unwrap()),
        258 => {
            if let Unit::FontMath(expr) = unit {
                expr.css(out)
            } else {
                unreachable!()
            }
        }
        len => out.push_str(std::str::from_utf8(&buf[..len]).unwrap()),
    }
    true
}
pub fn text_box_edge(edge: &str) -> &'static str {
    [
        "auto",
        "text",
        "cap text",
        "ex text",
        "text alphabetic",
        "cap alphabetic",
        "ex alphabetic",
    ][k::ks_rows_edge(edge.as_bytes()).unwrap() as usize]
}
