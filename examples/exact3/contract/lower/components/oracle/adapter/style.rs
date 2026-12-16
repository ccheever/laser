fn tree<'a>(
    root: &'a Expr,
    keys: &mut Vec<&'a str>,
    rows: &mut Vec<u32>,
    nodes: &mut Vec<&'a Expr>,
) {
    let mut id = u32::MAX;
    let kind = match root {
        Expr::Ternary(..) | Expr::Match { .. } => 1,
        Expr::Let { .. } => 2,
        Expr::Ident(n, _) => {
            let next = keys.len() as u32;
            keys.push(n);
            id = next;
            3
        }
        Expr::Str(..) | Expr::Template(..) => 4,
        Expr::Member(..) => 5,
        _ => 0,
    };
    let p = rows.len();
    nodes.push(root);
    rows.extend([kind, 0, id]);
    for e in root.operands() {
        tree(e, keys, rows, nodes);
    }
    rows[p + 1] = nodes.len() as u32;
}

pub(crate) fn style_results(value: &Expr) -> impl Iterator<Item = &Expr> {
    let (mut rows, mut nodes) = (Vec::new(), Vec::new());
    tree(value, &mut Vec::new(), &mut rows, &mut nodes);
    let mut ids = vec![0; nodes.len()];
    let n = cl_ffi::ffi::cl_components_results(&rows, &mut ids).unwrap();
    assert_ne!(n, u32::MAX);
    ids.into_iter()
        .take(n as usize)
        .map(move |i| nodes[i as usize])
}
pub(crate) fn style_prop_reads<'a>(
    value: &'a Expr,
    derives: &BTreeMap<&str, &'a Expr>,
) -> BTreeSet<&'a str> {
    let (mut rows, mut nodes, mut keys) = (Vec::new(), Vec::new(), Vec::new());
    tree(value, &mut keys, &mut rows, &mut nodes);
    let mut book = crate::components::Occurrences::default();
    let mut roots = vec![];
    for (&name, &expr) in derives {
        book.add(name.as_bytes());
        roots.push(nodes.len() as u32);
        tree(expr, &mut keys, &mut rows, &mut nodes);
    }
    let mut symbols = crate::components::Occurrences::default();
    for name in &keys {
        symbols.add(name.as_bytes());
    }
    let (ids, reps) = symbols.resolve(false);
    for id in rows.iter_mut().skip(2).step_by(3) {
        if *id != u32::MAX {
            *id = ids[*id as usize];
        }
    }
    for &i in &reps {
        book.add(keys[i as usize].as_bytes());
    }
    let refs: Vec<_> = book
        .link(roots.len(), false)
        .into_iter()
        .map(|key| key.checked_sub(1).map_or(u32::MAX, |j| roots[j as usize]))
        .collect();
    let mut mask = vec![0; reps.len()];
    assert_eq!(
        cl_ffi::ffi::cl_components_style_reads(&rows, &refs, &mut mask).unwrap(),
        0
    );
    reps.into_iter()
        .zip(mask)
        .filter_map(|(i, m)| (m == 1).then_some(keys[i as usize]))
        .collect()
}

pub(crate) fn is_non_literal_symbol_expr(
    value: &Expr,
    props: &BTreeMap<&str, &Ty>,
    derives: &BTreeMap<&str, &Expr>,
) -> bool {
    let base = if let Expr::Member(b, _, _) = value {
        Some(&**b)
    } else {
        None
    };
    let name = if let Some(Expr::Ident(n, _)) = base {
        Some(n.as_str())
    } else {
        None
    };
    cl_ffi::ffi::cl_components_symbol(
        base.is_some(),
        name.is_some(),
        name.is_some_and(|n| props.contains_key(n)),
        name.is_some_and(|n| derives.contains_key(n)),
    )
    .unwrap()
}
pub(crate) fn is_numeric_only_sides_expr(
    value: &Expr,
    props: &BTreeMap<&str, &Ty>,
    read_names: &BTreeSet<&str>,
) -> bool {
    let mut rows = Vec::new();
    tree(value, &mut Vec::new(), &mut rows, &mut Vec::new());
    let types: Vec<_> = read_names
        .iter()
        .map(|n| match props.get(n) {
            Some(Ty::Number) => 1,
            Some(_) => 2,
            None => 0,
        })
        .collect();
    cl_ffi::ffi::cl_components_numeric(&rows, &types).unwrap()
}

pub(crate) fn bundled_family(
    file: &contract_syntax::File,
    family_tokens: &BTreeMap<String, Vec<String>>,
    attrs: &[Attr],
) -> bool {
    use cl_ffi::ffi::cl_components_family;
    let family = |rows: &[Attr]| {
        let mut book = crate::components::Occurrences::default();
        for a in rows {
            book.add(a.name.as_bytes());
        }
        book.add(b"font-family");
        match book.link(rows.len(), true)[0].checked_sub(1) {
            None => 0,
            Some(i) if crate::Lowerer::literal_family_arms(&rows[i as usize].value) => 1,
            Some(_) => 2,
        }
    };
    let explicit = family(attrs);
    let mut resolved = 0;
    let mut class = None;
    let mut usage = 0;
    loop {
        match cl_components_family(explicit, resolved, usage).unwrap() {
            0 => return false,
            1 => return true,
            2 => {
                let mut explicit_names = crate::components::Occurrences::default();
                for a in attrs {
                    explicit_names.add(a.name.as_bytes());
                }
                explicit_names.add(b"class");
                let Some(at) = explicit_names.link(attrs.len(), true)[0].checked_sub(1) else {
                    resolved = 1;
                    continue;
                };
                if let Expr::Ident(name, _) = &attrs[at as usize].value {
                    match family_class(file, attrs, name) {
                        Some(rows) => {
                            resolved = 1 + family(&rows);
                            class = Some((name.clone(), rows));
                        }
                        None => resolved = 4,
                    }
                    continue;
                }
                // Conditional choices still require the styles arm merge.
                let style = |name: &str| {
                    let mut book = crate::components::Occurrences::default();
                    let mut spans = crate::components::Occurrences::default();
                    let mut ordinals = Vec::new();
                    for s in &file.styles {
                        book.add(s.name.as_bytes());
                        spans.span(s.span);
                        ordinals.extend(0..s.attrs.len() as u32);
                    }
                    let query = book.add(name.as_bytes());
                    let names = book.resolve(false).0;
                    let spans = spans.resolve(false).0;
                    let mut end = 0;
                    let declarations: Vec<_> = file
                        .styles
                        .iter()
                        .enumerate()
                        .flat_map(|(i, s)| {
                            end += s.attrs.len() as u32;
                            [names[i] + 1, spans[i], end]
                        })
                        .collect();
                    let mut out = vec![0; 1 + ordinals.len()];
                    let n = cl_ffi::ffi::cl_components_class_rows(
                        0,
                        names[query as usize] + 1,
                        &declarations,
                        &ordinals,
                        &mut out,
                    )
                    .unwrap();
                    assert_ne!(n, u32::MAX);
                    if n == 0 {
                        return None;
                    }
                    // The raw file provider keeps the full contiguous list.
                    // Borrow that list for class::rows without cloning Attr.
                    let picked = &out[1..n as usize];
                    assert!(picked.iter().copied().eq(0..picked.len() as u32));
                    Some(&file.styles[out[0] as usize].attrs[..picked.len()])
                };
                match crate::class::rows(attrs, &style, &[]) {
                    Ok(found) => {
                        class = found;
                        resolved = 1 + family(class.as_ref().map_or(attrs, |(_, r)| r.as_slice()));
                    }
                    Err(_) => resolved = 4,
                }
            }
            3 => {
                let rows = class.as_ref().map_or(attrs, |(_, r)| r.as_slice());
                usage = match crate::fonts::font_uses(
                    rows,
                    |n| family_measure(family_tokens, n),
                    |n| family_declared(file, n),
                ) {
                    Ok(items) if items.is_empty() => 1,
                    Ok(_) => 2,
                    Err(_) => 3,
                };
            }
            _ => panic!("unexpected family response"),
        }
    }
}

fn family_class(file: &contract_syntax::File, attrs: &[Attr], name: &str) -> Option<Vec<Attr>> {
    use crate::components::Occurrences;
    let (mut book, mut spans, mut names) = (
        Occurrences::default(),
        Occurrences::default(),
        Occurrences::default(),
    );
    let mut loans = Vec::new();
    let mut ends = Vec::new();
    for s in &file.styles {
        book.add(s.name.as_bytes());
        spans.span(s.span);
        for a in &s.attrs {
            names.add(a.name.as_bytes());
            loans.push(a);
        }
        ends.push(loans.len() as u32);
    }
    for a in attrs {
        names.add(a.name.as_bytes());
    }
    let query = book.add(name.as_bytes());
    let keys = book.resolve(false).0;
    let attr_keys = names.resolve(false).0;
    let (names, own) = attr_keys.split_at(loans.len());
    let declarations: Vec<_> = ends
        .into_iter()
        .zip(spans.resolve(false).0)
        .enumerate()
        .flat_map(|(i, (end, span))| [keys[i] + 1, span, end])
        .collect();
    let mut dst = vec![0; loans.len()];
    let n = cl_ffi::ffi::cl_components_named(
        1,
        keys[query as usize] + 1,
        &declarations,
        names,
        own,
        &mut dst,
    )
    .unwrap();
    if n == u32::MAX {
        return None;
    }
    Some(
        dst[..n as usize]
            .iter()
            .map(|&at| loans[at as usize].clone())
            .collect(),
    )
}

fn family_measure(
    tokens: &BTreeMap<String, Vec<String>>,
    query: &str,
) -> Option<(exact_forma::Kind, Vec<String>)> {
    use crate::components::Occurrences;
    let (mut book, mut values) = (Occurrences::default(), Occurrences::default());
    let mut ends = vec![];
    let mut loans = vec![];
    for (name, items) in tokens {
        book.add(name.as_bytes());
        for v in items {
            values.add(v.as_bytes());
            loans.push(v);
        }
        ends.push(loans.len() as u32);
    }
    let q = book.add(query.trim().as_bytes());
    let names = book.resolve(false).0;
    let rows: Vec<_> = ends
        .into_iter()
        .enumerate()
        .flat_map(|(i, end)| [names[i], end])
        .collect();
    let (css, reps) = values.resolve(false);
    let mut dst = vec![0; css.len()];
    let n =
        cl_ffi::ffi::cl_components_measures(1, names[q as usize], &rows, &css, &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    let end = n.checked_sub(1)? as usize;
    Some((
        exact_forma::Kind::Family,
        dst[..end]
            .iter()
            .map(|&id| loans[reps[id as usize] as usize].clone())
            .collect(),
    ))
}

fn family_declared(file: &contract_syntax::File, query: &str) -> Option<()> {
    let mut book = crate::components::Occurrences::default();
    let mut pairs = vec![];
    let mut ends = vec![];
    for f in &file.fonts {
        book.add(f.name.as_bytes());
        book.add(f.name.to_ascii_lowercase().as_bytes());
        for face in &f.faces {
            pairs.extend([
                face.weight.map_or(0, |w| u32::from(w[1])),
                u32::from(face.italic),
            ]);
        }
        ends.push(pairs.len() as u32);
    }
    let q = book.add(query.to_ascii_lowercase().as_bytes());
    let keys = book.resolve(false).0;
    let rows: Vec<_> = ends
        .into_iter()
        .enumerate()
        .flat_map(|(i, end)| [keys[2 * i], keys[2 * i + 1], end])
        .collect();
    let found = cl_ffi::ffi::cl_components_fonts(1, keys[q as usize], &rows, &pairs).unwrap();
    assert_ne!(found, u32::MAX);
    found.checked_sub(1).map(|_| ())
}
