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
    let mut index = vec![0; rows.len() * 6];
    let mut seen = grbindings::ffi::gd_tree(grbindings::width(rows.len())).unwrap();
    let mut enums = Vec::new();
    let mut start = 0;
    loop {
        seen = grbindings::ffi::gr_enum_next(&nodes, &seen, &mut index, start).unwrap();
        assert_eq!(seen.code, 0);
        if !seen.found {
            break;
        }
        let p = u32::try_from(seen.old).unwrap();
        let id = nodes[p as usize + 1];
        let variants = rows[p as usize / 8].unwrap();
        let declared = variants.iter().map(|v| Declared {
            tag: v.tag,
            print: print(id, v.tag),
            name: name(v.name).to_owned(),
        });
        enums.push((id, declared.collect()));
        start = p + 8;
    }
