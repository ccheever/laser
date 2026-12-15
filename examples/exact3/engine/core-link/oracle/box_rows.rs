use exact_kernel_style::{style::relative::Unit, Dimension, RowValue, StyleId, StyleProps};
pub fn box_row(p: u16, k: StyleId, patch: &StyleProps) -> ([u32; 6], &str) {
    let (unit, bits) = match patch.relative.get(k) {
        None => (0, 0),
        Some((u, v)) => (
            match u {
                Unit::Hairline => 1,
                Unit::Em => 2,
                _ => 3,
            },
            v.to_bits(),
        ),
    };
    let (tag, a, b, s) = match patch.get(k) {
        RowValue::Dimension(d) => {
            let [tag, a, b, _, _] = super::dimension_rows::dimension_row(&d);
            (
                tag,
                a,
                b,
                if let Dimension::Intrinsic(i) = d {
                    i.name()
                } else {
                    ""
                },
            )
        }
        RowValue::Number(n) => (10, n.to_bits() as u32, (n.to_bits() >> 32) as u32, ""),
        RowValue::Enum(s) => (11, 0, 0, s),
        _ => (12, 0, 0, ""),
    };
    ([p.into(), tag, a, b, unit, bits], s)
}
