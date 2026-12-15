// One parsed style and one marked element. Give K all style rows
// including ones that the original surviving predicate will remove.
pub fn cases() {
    let src = "style Tone\n  margin-top = \"4px\"\n  border-top-left-radius = \"4px\"\n  accent-color = \"#fff\"\n  width = \"4px\"\n\ncomponent Demo:\n  view\n    column class=Tone\n";
    let base = contract_syntax::parse(src).unwrap();
    let group_names = contract_lower::anatomy::GROUPS;
    for tag in [
        "column", "input", "button", "select", "progress", "textarea",
    ] {
        for mask in [0u32, 1, 4, 8, 12, 16, 17, 31] {
            for appearance in [0u8, 1, 2, 3] {
                let mut file = base.clone();
                let comp = &mut file.components[0];
                let Node::Element {
                    attrs,
                    span,
                    tag: node_tag,
                    ..
                } = &mut comp.view[0]
                else {
                    panic!()
                };
                *node_tag = tag.into();
                let mark = Mark {
                    part: "item".into(),
                    span: Span::default(),
                    node: *span,
                    own: true,
                };
                let groups = group_names
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| mask & (1 << i) != 0)
                    .map(|(_, g)| (g.to_string(), Span::default()))
                    .collect();
                let part = PartDecl {
                    name: "item".into(),
                    groups,
                    span: Span::default(),
                };
                let attr = |name: &str, value: &str, line| Attr {
                    name: name.into(),
                    value: Expr::Str(value.into(), Span::default()),
                    span: Span::at(line, 1, 3, 0),
                    written: true,
                };
                if appearance != 0 {
                    attrs.push(attr("appearance", "auto", 30));
                    attrs.push(attr("margin", "8px", 31));
                }
                if appearance == 2 {
                    attrs.push(attr("appearance", "none", 32));
                }
                if appearance == 3 {
                    let mut a = attr("appearance", "", 33);
                    a.value = Expr::Ident("flag".into(), a.span);
                    attrs.push(a);
                }
                let inherited = &file.styles[0].attrs;
                let own = inherited.len();
                let mut records = vec![];
                let mut appearances = vec![];
                let mut ids = vec![];
                let mut flags = vec![];
                let mut spans = vec![];
                let mut names = Vec::<String>::new();
                for a in inherited.iter().chain(attrs.iter()) {
                    let name = names.iter().position(|x| x == &a.name).unwrap_or_else(|| {
                        names.push(a.name.clone());
                        names.len() - 1
                    });
                    spans.push(a.span);
                    let rows = rows_of(a);
                    records.extend([name as u32, 0, ids.len() as u32, rows.len() as u32]);
                    for id in rows {
                        ids.push(id as u8);
                        flags.push(u8::from(crate::controls::native_row(id)));
                    }
                    appearances.push(if a.name != "appearance" {
                        0
                    } else if matches!(&a.value,Expr::Str(s,_) if s=="auto") {
                        1
                    } else {
                        2
                    });
                }
                let mut want = Vec::new();
                for error in rows(&file.components[0], &file, &part, &mark) {
                    let index = spans
                        .iter()
                        .position(|s| *s == error.span)
                        .map_or(u32::MAX, |i| i as u32);
                    let reason = if error.id == "lower-anatomy-row" {
                        5
                    } else if error.message.contains("no native control") {
                        4
                    } else if error.message.contains("a corner keeps") {
                        3
                    } else if error.message.contains("the `control` group takes") {
                        2
                    } else if error.message.contains("a native control's part takes") {
                        1
                    } else {
                        panic!("{}", error.message)
                    };
                    want.extend([reason, index]);
                }
                println!(
                    "policy\t{tag}\t{mask}\t{own}\t{records:?}\t{ids:?}\t{appearances:?}\t{flags:?}\t{want:?}"
                );
            }
        }
    }
}
