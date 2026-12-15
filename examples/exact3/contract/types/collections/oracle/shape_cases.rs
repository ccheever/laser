#[path = "shape_input.rs"]
mod shape_input;

fn shape_case(f: &File, s: &Shapes) {
    if f.collections().len() != 1 {
        return;
    }
    let d = &f.collections()[0];
    let keys = shape_input::keys(d, s);
    let (code, msg) = match crate::collections::declare(f, s) {
        Ok(_) => (0, String::new()),
        Err(e) => {
            let key = match e.id {
                "type-collection-shape" => 1,
                "type-collection-width" => 2,
                "type-collection-key" => 3,
                "lower-collection-key" => {
                    if d.second_key.as_ref().is_some_and(|(_, at)| *at == e.span) {
                        5
                    } else {
                        4
                    }
                }
                "type-collection-order-field" => 6,
                _ => 0,
            };
            if key == 0 {
                (0, String::new())
            } else {
                assert_eq!(
                    e.span,
                    match key {
                        1 | 2 => d.shape_span,
                        5 => d.second_key.as_ref().unwrap().1,
                        6 => d.order_span,
                        _ => d.key_span,
                    }
                );
                (key, e.message)
            }
        }
    };
    let second = d.second_key.as_ref().map_or("", |(name, _)| name.as_str());
    let extra = format!("{}{}", d.order, second);
    let mut p = keys.to_vec();
    p.push(d.order.len() as u32);
    record(
        "shape",
        &p,
        &d.name,
        &d.shape,
        &d.key,
        &extra,
        code,
        msg.as_bytes(),
    );
    let errors = crate::collections::unheld_fields(f, s);
    let mut seen = 0;
    if let Some(row) = f.shapes.iter().find(|r| r.name == d.shape) {
        for field in &row.fields {
            let Some((_, ty)) = s.field(&d.shape, &field.name) else {
                continue;
            };
            let (p, pool) = shape_input::field(ty, d);
            let (tag, msg) = if let Some(error) = errors.get(seen).filter(|e| e.span == field.span)
            {
                seen += 1;
                (
                    match error.id {
                        "type-collection-field" => 1,
                        "lower-collection-shape" => 2,
                        _ => panic!("{error:?}"),
                    },
                    error.message.as_str(),
                )
            } else {
                (0, "")
            };
            record(
                "field",
                &p,
                &field.name,
                &d.shape,
                &ty.to_string(),
                &pool,
                tag,
                msg.as_bytes(),
            )
        }
    }
    assert_eq!(seen, errors.len())
}
fn shape_cases() {
    let tys = [
        Ty::String,
        Ty::Number,
        Ty::Bool,
        Ty::Enum(vec!["open".into()]),
        Ty::Id("I".into(), contract_syntax::IdCarrier::Number),
        Ty::Option(Box::new(Ty::String)),
        Ty::Option(Box::new(Ty::Number)),
        Ty::Option(Box::new(Ty::Bool)),
        Ty::Option(Box::new(Ty::Unit)),
        Ty::List(Box::new(Ty::Number)),
    ];
    for (source, order) in [
        ("key id origin", "id"),
        ("key id origin", "title"),
        ("key id from feed()", "served"),
        ("key (id, title) from feed()", "(id, title)"),
    ] {
        let order = if order == "id" || order == "title" {
            format!("({order})")
        } else {
            order.to_string()
        };
        let raw=format!("type Note = {{\n  id: string\n  title: string }}\ncollection notes: Note {source}\n  order {order}\ncomponent Notes\n  view\n    text \"ok\"\n");
        let f = contract_syntax::parse(&raw).unwrap_or_else(|e| panic!("{raw} {e:?}"));
        let mut s = Shapes::default();
        shape_case(&f, &s);
        s.declared.insert("Note".into());
        shape_case(&f, &s);
        for (i, ty) in tys.iter().enumerate() {
            for which in [0, 1] {
                let mut row = vec![("id".into(), Ty::String), ("title".into(), Ty::String)];
                row[which].1 = ty.clone();
                s.map.insert("Note".into(), row);
                shape_case(&f, &s);
                if i == 0 {
                    s.map.get_mut("Note").unwrap().pop();
                    shape_case(&f, &s);
                }
            }
        }
    }
    let f = origin();
    let mut s = Shapes::default();
    s.declared.insert("Note".into());
    let mut fields = vec![("id".into(), Ty::String)];
    for n in [65535, 65536, 65537] {
        fields.extend((fields.len()..n).map(|i| (format!("f{i}"), Ty::Bool)));
        s.map.insert("Note".into(), fields.clone());
        shape_case(&f, &s)
    }
}
