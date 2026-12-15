fn compare_shapes(shape: &data::Shape, i: usize) {
    use data::Shape::*;
    let mut other = shape.clone();
    match &mut other {
        Str(n) | Seq(_, n) => n.0 ^= 1,
        Array(_, n) if i % 2 == 0 => *n ^= 1,
        Option(child) if i % 2 == 1 => **child = F64,
        Record(r) => match i % 7 {
            0 => r.id ^= 1 << 63,
            1 => r.name = "r",
            2 => r.fields[0].tag = 11,
            3 => r.fields[0].name = "€\0",
            4 => r.fields.swap(0, 1),
            5 => r.retired.0.push(1),
            _ => {}
        },
        Enum(e) => match i % 7 {
            0 => e.id ^= 1 << 63,
            1 => e.name = "e",
            2 => e.variants[0].tag ^= 1,
            3 => e.variants[1].name = "v",
            4 => e.variants.swap(0, 1),
            5 => e.variants[1].planned.0 = true,
            _ => {}
        },
        _ if i % 3 == 0 => other = U32,
        _ => {}
    }
    assert_eq!(
        shape == &other,
        same_shape(shape, &other),
        "shape {i} {shape:?} vs {other:?}"
    );
}
