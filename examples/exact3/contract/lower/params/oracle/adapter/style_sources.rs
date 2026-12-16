struct SourceRows {
    owners: Vec<u32>,
    attrs: Vec<Vec<usize>>,
    matches: Vec<u32>,
}
fn style_sources(file: &File, owners: &[(String, Vec<usize>)], queries: &[Owned]) -> SourceRows {
    fn handle<K: Ord>(map: &mut std::collections::BTreeMap<K, u32>, key: K) -> u32 {
        let next = map.len().try_into().unwrap();
        *map.entry(key).or_insert(next)
    }
    let mut names = std::collections::BTreeMap::new();
    let mut spans = std::collections::BTreeMap::new();
    let (mut decls, mut raw, mut uses) = (Vec::new(), Vec::new(), Vec::new());
    for s in &file.styles {
        raw.extend((0..s.attrs.len()).map(|i| u32::try_from(i).unwrap()));
        decls.extend([
            handle(&mut names, &s.name),
            handle(&mut spans, s.span),
            raw.len().try_into().unwrap(),
        ]);
    }
    for (name, components) in owners {
        let name = handle(&mut names, name);
        for &id in components {
            uses.extend([name, id.try_into().unwrap()]);
        }
    }
    let q = queries
        .iter()
        .map(|o| handle(&mut spans, o.style))
        .collect::<Vec<_>>();
    let (owners, ids, matches) = class_sources(&decls, &raw, &uses, &q);
    let mut ids = ids.into_iter();
    let attrs = file
        .styles
        .iter()
        .map(|s| {
            ids.by_ref()
                .take(s.attrs.len())
                .map(|i| i as usize)
                .collect()
        })
        .collect();
    SourceRows {
        owners,
        attrs,
        matches,
    }
}
