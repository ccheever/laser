struct EditSites {
    nodes: Vec<u32>,
    authored: Vec<u32>,
    expr: Vec<u8>,
}
impl EditSites {
    fn new(compiled: &Compiled<'_>, files: &SourceFiles<'_>) -> Self {
        let mut nodes = Vec::new();
        let mut authored = Vec::new();
        let mut expr = Vec::new();
        let paths = files.keys().map(|p| p.as_path()).collect::<Vec<_>>();
        for i in 0..compiled.plan.nodes.len() {
            if let Some((path, (at, _))) = compiled.map.node(i) {
                let rank = paths
                    .binary_search(&path)
                    .map(|pos| u32::try_from(pos + 1).unwrap())
                    .unwrap_or_default();
                nodes.extend([rank, at.line, at.col]);
            } else {
                nodes.extend([0, 0, 0]);
            }
        }
        for (i, (_, file)) in files.values().enumerate() {
            for (at, attr) in test_ids(file) {
                let start = expr.len();
                name_expr(&attr.value, &mut expr);
                authored.extend([
                    u32::try_from(i + 1).unwrap(),
                    at.line,
                    at.col,
                    start.try_into().unwrap(),
                    (expr.len() - start).try_into().unwrap(),
                ]);
            }
        }
        Self {
            nodes,
            authored,
            expr,
        }
    }
}
fn edit_arguments(args: &[Attr]) -> (Vec<u32>, Vec<u8>) {
    let mut keys = Vec::new();
    let mut data = Vec::new();
    for arg in args {
        let name = data.len();
        data.extend(arg.name.as_bytes());
        let start = data.len();
        name_expr(&arg.value, &mut data);
        keys.extend([
            u32::try_from(name).unwrap(),
            (start - name).try_into().unwrap(),
            start.try_into().unwrap(),
            (data.len() - start).try_into().unwrap(),
        ]);
    }
    (keys, data)
}
