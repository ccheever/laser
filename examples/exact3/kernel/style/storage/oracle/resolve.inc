// Project only the typed variants a pixel patch can compare inline.
fn storage_resolved_value(id: StyleId, value: &crate::RowValue<'_>) -> laser_style::KsRowValue {
    use crate::{Dimension, LineHeight, RowValue};
    let (tag, bits) = match value {
        RowValue::Number(n) => (29, n.to_bits()),
        RowValue::Dimension(Dimension::Points(px)) => (28, (2u64 << 32) | u64::from(px.to_bits())),
        RowValue::LineHeight(LineHeight::Length(px)) => (0, (2u64 << 32) | u64::from(px.to_bits())),
        _ => (37, 0),
    };
    laser_style::KsRowValue {
        tag,
        payload: id.bit(),
        bits,
    }
}
