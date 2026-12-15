fn path(shape: &Shape, a: &[u8], b: &[u8]) {
    fn labels(s: &Shape, label: &str, w: &mut data::Writer) {
        w.str(label);
        match s {
            Shape::Record(r) => {
                for f in &r.fields {
                    labels(&f.shape, f.name, w);
                }
            }
            Shape::Enum(e) => {
                for v in &e.variants {
                    w.str(v.name);
                    for f in &v.fields {
                        labels(&f.shape, f.name, w);
                    }
                }
            }
            Shape::Array(i, _) | Shape::Seq(i, _) | Shape::Option(i) => labels(i, "", w),
            _ => {}
        }
    }
    let mut keys = vec![];
    let (left, right) = shape
        .first_difference(
            &mut data::Reader::new(a),
            &mut data::Reader::new(b),
            &mut keys,
        )
        .unwrap()
        .unwrap();
    let mut wire = data::Writer::new();
    let mut names = data::Writer::new();
    labels(shape, "", &mut names);
    shape.encode(&mut wire);
    let label = shape.path_names(&keys);
    record(format!(
        "path {} {} {} {} {} {} {} {}",
        hex(wire.as_bytes()),
        hex(names.as_bytes()),
        hex(a),
        hex(b),
        hex(left.as_bytes()),
        hex(right.as_bytes()),
        hex(label.as_bytes()),
        keys.len()
    ));
}

fn evolve<T: Data>(old: &Shape, src: &[u8]) {
    let now = T::shape();
    let mut a = data::Writer::new();
    let mut b = data::Writer::new();
    old.encode(&mut a);
    now.encode(&mut b);
    let mut defaults = data::Writer::new();
    defaults.u32(u32::MAX);
    if let Shape::Record(r) = &now {
        for f in &r.fields {
            if let Some(put) = f.default {
                let mut value = data::Writer::new();
                put(&mut value);
                defaults.bytes(value.as_bytes());
            } else {
                defaults.u32(u32::MAX);
            }
        }
    }
    let mut wire = data::Wire::default();
    let result = old
        .evolved(&now, 0, &mut wire)
        .and_then(|_| T::decode(&mut data::Reader::evolving(src, &wire)));
    let answer = match result {
        Err(DecodeError::Reshaped { ty }) => format!("7 {ty} 0 -"),
        Err(DecodeError::UnknownField { ty, tag }) => format!("3 {ty} {tag} -"),
        Ok(value) => format!("0 0 0 {}", hex(&data::encode(&value))),
        Err(e) => panic!("{e}"),
    };
    record(format!(
        "evolve {} {} {} {} {answer}",
        hex(a.as_bytes()),
        hex(b.as_bytes()),
        hex(src),
        hex(defaults.as_bytes())
    ));
}
