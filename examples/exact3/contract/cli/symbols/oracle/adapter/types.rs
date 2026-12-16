fn alias_packet(shapes: &contract_types::Shapes, editor: bool) -> super::Pack {
    let mut p = super::Pack::default();
    p.word(editor as u32);
    p.count(shapes.map.len());
    for key in shapes.map.keys() {
        p.string(key);
    }
    p
}

fn signature_packet(names: &Option<Vec<String>>, types: &[String], result: &str) -> super::Pack {
    let mut p = super::Pack::default();
    p.word(names.is_some() as u32);
    p.count(types.len());
    p.string(result);
    for (i, t) in types.iter().enumerate() {
        p.opt(names.as_ref().map(|ns| ns[i].as_str()));
        p.string(t);
    }
    p
}
