fn fp_library_input(app: &AppParams, folding: Option<&exact_forma::Folding>) -> Packet {
    let mut b = Packet::new(2);
    let tokens: Vec<_> = folding
        .into_iter()
        .flat_map(|f| &f.tokens)
        .map(|t| {
            let name = b.string(&t.name);
            let names = b.strings(&t.names);
            let bases = b.strings(&t.bases);
            b.tuple(&[name, names, bases])
        })
        .collect();
    let tokens = b.list(&tokens);
    b.put(0, tokens);
    let entries: Vec<_> = app
        .library
        .iter()
        .map(|(id, name, d)| {
            let identity = b.string(id);
            let name = b.string(name);
            let parts: Vec<_> = d
                .parts
                .iter()
                .map(|(key, groups, slot)| {
                    let key = b.string(key);
                    let groups = b.strings(groups);
                    b.tuple(&[key, groups, (*slot).into()])
                })
                .collect();
            let parts = b.list(&parts);
            let variants: Vec<_> = d
                .variants
                .iter()
                .map(|(key, options)| {
                    let key = b.string(key);
                    let options = b.strings(options);
                    b.tuple(&[key, options])
                })
                .collect();
            let variants = b.list(&variants);
            let chain: Vec<_> = d
                .chain
                .iter()
                .map(|(tag, rows)| {
                    let tag = b.string(tag);
                    let rows: Vec<_> = rows
                        .iter()
                        .map(|(key, value)| {
                            let key = b.string(key);
                            let value = b.string(value);
                            b.tuple(&[key, value])
                        })
                        .collect();
                    let rows = b.list(&rows);
                    b.tuple(&[tag, rows])
                })
                .collect();
            let chain = b.list(&chain);
            b.tuple(&[identity, name, parts, variants, d.library.into(), chain])
        })
        .collect();
    let entries = b.list(&entries);
    b.put(1, entries);
    b
}
