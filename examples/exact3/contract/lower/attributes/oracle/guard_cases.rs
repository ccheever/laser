#[test]
fn guard_document() {
    let file=contract_syntax::parse("source read() -> Item:\n  url \"test\"\ncomponent App:\n  resource z = read()\n  resource p = read()\n  derive a = b\n  derive b = a || z\n  derive result = p && a && p\n  derive other = unknown\n  view:\n    div\n").unwrap();
    let mut replies = Vec::new();
    for d in &file.components[0].derives {
        let (doc, kinds, id) = contract_syntax::attribute_document::borrow(&file, &d.expr);
        let names = routes::attribute_guard_names(&file, &d.expr);
        replies.push((id, names));
        if replies.len() == 4 {
            let ids = replies.iter().map(|(id, _)| *id).collect::<Vec<_>>();
            let args = replies.iter().map(|(_, n)| lit(n)).collect::<Vec<_>>();
            answer(
                "guard_names",
                format!(
                    "cl_attributes_names_case(r:{},c:{},s:{},k:{},e:{},t:{},ids:{},a:{},b:{},both:{},missing:{})",
                    words(&doc.rows),
                    lit(doc
                        .cells
                        .iter()
                        .flat_map(|x| x.to_le_bytes())
                        .collect::<Vec<_>>()),
                    words(&doc.ranges),
                    lit(kinds),
                    words(&doc.edges),
                    lit(doc.bytes),
                    words(&ids),
                    args[0],
                    args[1],
                    args[2],
                    args[3]
                ),
            );
        }
    }
    assert_eq!(replies.len(), 4);
}
