// Project declaration metadata omitted from the wire shape. Payload bytes
// never enter this conversion. K enforces the limits while visiting fields.
fn capacities(shape: &data::Shape, dst: &mut Vec<u8>) {
    use data::Shape;
    match shape {
        Shape::Str(cap) => dst.extend(cap.0.to_le_bytes()),
        Shape::Seq(item, cap) => {
            dst.extend(cap.0.to_le_bytes());
            capacities(item, dst);
        }
        Shape::Array(item, _) | Shape::Option(item) => capacities(item, dst),
        Shape::Record(record) => {
            for field in &record.fields {
                capacities(&field.shape, dst);
            }
        }
        Shape::Enum(sum) => {
            for variant in &sum.variants {
                for field in &variant.fields {
                    capacities(&field.shape, dst);
                }
            }
        }
        _ => {}
    }
}
