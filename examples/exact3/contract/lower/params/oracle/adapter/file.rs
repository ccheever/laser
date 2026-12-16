fn file_items<'a>(
    file: &'a File,
) -> (
    Vec<String>,
    Vec<u32>,
    Vec<&'a contract_syntax::DesignSource>,
) {
    let mut doc = cl_ffi::Syntax::new();
    let mut components = Vec::new();
    let mut count = 0;
    let mut pairs = Vec::new();
    for c in &file.components {
        let name = doc.string(&c.name);
        let identity = doc.optional(c.params.identity.as_deref());
        pairs.push((c.name.as_str(), c.params.identity.as_deref().unwrap_or("")));
        let mut list = Vec::new();
        for p in &c.params.list {
            let key = doc.string(&p.name);
            let kind = doc.string(&p.kind);
            let default = doc.string(&p.default);
            let span = |s: contract_syntax::Span| [s.line, s.col, s.end_col, s.source_id, 0];
            let at = doc.row(2, 0, &span(p.span));
            let init = doc.row(2, 0, &span(p.default_span));
            list.push(doc.row(142, 0, &[key, kind, default, init, 0, at]));
        }
        count += list.len();
        let params = doc.list(&list);
        let package = doc.optional(c.params.package.as_deref());
        let root = doc.optional(c.params.root.as_deref());
        let group = doc.row(141, 0, &[identity, package, root, params]);
        components.push(doc.component(name, group, 0, 0));
    }
    let mut inputs = std::collections::BTreeMap::new();
    let mut design = |d: &'a contract_syntax::DesignSource| {
        let path = doc.string(&d.path);
        let home = doc.string(&d.home);
        let text = doc.string(&d.text);
        let package = doc.optional(d.package.as_deref());
        let root = doc.optional(d.root.as_deref());
        let node = doc.row(
            109,
            0,
            &[
                path,
                home,
                text,
                d.source_id,
                d.bindable as u32,
                package,
                root,
            ],
        );
        inputs.insert(node, d);
        node
    };
    let app = file.design.as_ref().map_or(u32::MAX, &mut design);
    let packages: Vec<_> = file.package_designs.iter().map(design).collect();
    doc.file(&components, app, &packages, &[]);
    let mut present = vec![0; components.len()];
    let mut params = vec![0; 2 * count];
    let mut designs = vec![0; inputs.len()];
    assert_eq!(
        cl_ffi::cl_params_file(
            &doc.rows,
            &doc.cells,
            &doc.ranges,
            &doc.kinds,
            &doc.edges,
            &doc.text,
            &mut present,
            &mut params,
            &mut designs
        )
        .unwrap(),
        1
    );
    let data = cl_ffi::pairs(pairs.into_iter());
    let mut ids = vec![0; 2 * present.len()];
    assert_eq!(
        cl_ffi::cl_params_identities(&data, &present, &mut ids).unwrap(),
        0
    );
    let names = ids
        .chunks_exact(2)
        .map(|p| String::from_utf8(data[p[0] as usize..p[1] as usize].to_vec()).unwrap())
        .collect();
    (
        names,
        params,
        designs.into_iter().map(|id| inputs[&id]).collect(),
    )
}
