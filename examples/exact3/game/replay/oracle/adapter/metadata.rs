    // Project static labels in preorder. Shape::encode omits names.
    fn labels<'a>(s: &'a Shape, rows: &mut Vec<Option<&'a [exact_game_data::Variant]>>) {
        rows.push(None);
        match s {
            Shape::Enum(e) => {
                *rows.last_mut().unwrap() = Some(&e.variants);
                for v in &e.variants {
                    rows.push(None);
                    for f in &v.fields {
                        labels(&f.shape, rows);
                    }
                }
            }
            Shape::Record(r) => {
                for f in &r.fields {
                    labels(&f.shape, rows);
                }
            }
            Shape::Seq(s, _) | Shape::Array(s, _) | Shape::Option(s) => labels(s, rows),
            _ => {}
        }
    }
    let mut wire = Writer::new();
    shape.encode(&mut wire);
    let mut rows = Vec::new();
    labels(shape, &mut rows);
    let mut nodes = vec![0; rows.len() * 8];
    let r = grbindings::ffi::gd_shape_decode(wire.as_bytes(), &mut nodes).unwrap();
    assert_eq!(r.code, 0);
    let mut ids = Vec::new();
    let mut enums = Vec::new();
    let mut start = 0;
    loop {
        let p = grbindings::ffi::gr_enum_next(&nodes, &ids, start).unwrap();
        if p == u32::MAX {
            break;
        }
        let id = nodes[p as usize + 1];
        let variants = rows[p as usize / 8].unwrap();
        let declared = variants.iter().map(|v| Declared {
            tag: v.tag,
            print: print(id, v.tag),
            name: name(v.name).to_owned(),
        });
        enums.push((id, declared.collect()));
        ids.push(id);
        start = p + 8;
    }
