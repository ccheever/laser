use crate::cx::LowerCx;

fn catalog(cx: &LowerCx) -> (String, Vec<u32>) {
    let mut bytes = String::new();
    let mut rows = vec![];
    let mut add = |kind, fields: &[&str]| {
        rows.push(kind);
        for i in 0..5 {
            let field = fields.get(i).copied().unwrap_or_default();
            rows.extend([
                u32::try_from(bytes.len()).expect("graphics offset exceeds u32"),
                u32::try_from(field.len()).expect("graphics offset exceeds u32"),
            ]);
            bytes.push_str(field);
        }
    };
    for icon in &cx.icons {
        add(
            0,
            &[&icon.name, &icon.sf, &icon.view_box, &icon.path, &icon.svg],
        )
    }
    for name in &cx.icons_refused {
        add(1, &[name])
    }
    for t in &cx.targets {
        add(2, &[&t.name]);
        for reason in &t.from {
            add(3, &[reason])
        }
    }
    (bytes, rows)
}
