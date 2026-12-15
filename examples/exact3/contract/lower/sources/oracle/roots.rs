#[path = "root_names.rs"]
mod reference;

fn roots() {
    let source =
        "component App:\n  state a = 0\n  mutation m as shape string\n  view:\n    text \"root\"\n";
    let file = contract_syntax::parse(source).unwrap();
    let mut root = file.components[0].clone();
    let state = root.states[0].clone();
    let mutation = root.mutations[0].clone();
    for names in [
        vec![],
        vec![""],
        vec!["a", "a"],
        vec!["zero", "a", "a", "zero", "東", "b", "東"],
        vec!["a", "b", "c", "d", "e", "f", "g"],
    ] {
        for split in 0..=names.len() {
            root.states = names[..split]
                .iter()
                .map(|n| {
                    let mut s = state.clone();
                    s.name = n.to_string();
                    s
                })
                .collect();
            root.mutations = names[split..]
                .iter()
                .map(|n| {
                    let mut m = mutation.clone();
                    m.name = n.to_string();
                    m
                })
                .collect();
            let map = reference::slots(&root);
            let one = reference::first(names.iter().copied());
            let mut end = 0;
            let mut ends = Vec::new();
            let mut indices = Vec::new();
            let mut slots = Vec::new();
            for (i, &name) in names.iter().enumerate() {
                end += crate::pack::count(name.len());
                ends.push(end);
                if one[name] == i {
                    indices.push(crate::pack::count(i));
                    match map[name] {
                        Ok(n) => slots.extend([0, crate::pack::count(n)]),
                        Err(n) => slots.extend([1, crate::pack::count(n)]),
                    }
                }
            }
            indices.extend(slots);
            println!(
                "roots\t{}\t{}\t{}\t{}",
                hex(names.concat().as_bytes()),
                words(&ends),
                split,
                words(&indices)
            );
        }
    }
}
