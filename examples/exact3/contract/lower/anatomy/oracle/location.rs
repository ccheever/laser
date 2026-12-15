// The candidate and previous generation share IDs for these names. The
// source graph is cyclic. Moving one entry into the package band removes
// it from the app even when the Fold still contains it.
fn location_cases() {
    let keys = ["lib.w", "mid", "leaf", "space.md", "other", "radius.md"];
    let id = |s: &str| keys.iter().position(|k| *k == s).unwrap() as u32;
    let mut data = Vec::new();
    let mut names = Vec::new();
    for name in keys {
        names.extend([data.len() as u32, name.len() as u32]);
        data.extend_from_slice(name.as_bytes());
    }
    let make = |mask: u32, old: bool| {
        let mut folding = graph();
        let seed = folding.tokens[0].clone();
        let decl = folding.design.tokens[0].clone();
        folding.design.tokens.clear();
        folding.tokens.clear();
        let mut design = Vec::new();
        let mut tokens = Vec::new();
        let mut edges = Vec::new();
        for (i, name) in keys.iter().enumerate() {
            let i = i as u32;
            let mut d = decl.clone();
            d.name.value = name.to_string();
            d.name.line = if mask & (1 << i) == 0 {
                1 << 28
            } else if old {
                100 + i
            } else {
                10 + i
            };
            d.name.col = i + 2;
            design.extend([i, d.name.line, d.name.col]);
            folding.design.tokens.push(d);
            let mut t = seed.clone();
            t.name = name.to_string();
            t.names.clear();
            t.bases.clear();
            if i == 0 {
                t.names.push("mid".into());
            }
            if i == 1 {
                t.names.extend(["lib.w".to_owned(), "leaf".to_owned()]);
                t.bases
                    .push(if old { "space.md" } else { "radius.md" }.into());
            }
            tokens.extend([
                i,
                edges.len() as u32,
                (t.names.len() + t.bases.len()) as u32,
            ]);
            edges.extend(t.names.iter().chain(&t.bases).map(|key| id(key)));
            folding.tokens.push(t);
        }
        (folding, design, tokens, edges)
    };
    for (mask, old_mask) in [
        (0, 0),
        (1, 0),
        (4, 0),
        (20, 0),
        (12, 0),
        (32, 0),
        (0, 1),
        (1, 6),
        (4, 12),
        (63, 63),
        (16, 56),
        (0, 63),
    ] {
        let (f, current, tokens, edges) = make(mask, false);
        let (before, mut prior, old_t, old_e) = make(old_mask, true);
        if old_mask == 0 {
            prior.clear();
        }
        for value in [
            "lib.w",
            "mid",
            "leaf",
            "none",
            "2px",
            "lib.w + other",
            "calc(lib.w * space.md)",
            "other / radius.md",
            "calc(other + space.md)",
        ] {
            let (line, col) = line(&f, (old_mask != 0).then_some(&before), value);
            println!(
                "location\t{data:?}\t{names:?}\t{value}\t{current:?}\t{prior:?}\t{tokens:?}\t{edges:?}\t{old_t:?}\t{old_e:?}\t{line}\t{col}"
            );
        }
    }
}
