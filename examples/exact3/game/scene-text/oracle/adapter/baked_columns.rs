// The stock tests check a table's size, but a changed value byte must fail too.
mod common;

#[test]
fn baked_table_matches_authored_values() {
    let desc = common::probe();
    let text = "table of Row\n  first { n: 1, tags: [] }\n  second { n: 2, tags: [] }\n";
    let checked = common::one(&desc, "fixture.scene", text);
    assert!(checked.diagnostics.is_empty(), "{}", checked.report());
    assert!(checked.work.tokens > 0 && checked.work.values > 0);
    let bytes: String = desc.description.export().iter().map(|b| format!("{b:02x}")).collect();
    let spec = format!("bytes:{bytes}");
    let input = format!("describe {} 0 - 13 {}\n{spec}fixture.scene{text}\n.\n", spec.len(), text.len());
    let mut out = Vec::new();
    assert_eq!(exact_game_scene_text::resident(input.as_bytes(), &mut out), 0);
    let reply = String::from_utf8(out).unwrap();
    assert!(reply.contains("\"shape\":{\"kind\":\"u16\"}"), "{reply}");
    let bundle = exact_game_scene_text::bake(&desc, &checked).unwrap();
    let table = &bundle.tables[0];
    assert_eq!(table.order.len(), 2);
    for (i, (name, row)) in checked.parts[0].rows.iter().enumerate() {
        let j = table.order[i] as usize;
        assert_eq!(table.keys[j], exact_game_core::data::fnv1a(name.as_bytes()));
        let at = table.at[j] as usize;
        assert_eq!(&table.rows[at..at + row.bytes.len()], row.bytes.as_slice());
    }
}
