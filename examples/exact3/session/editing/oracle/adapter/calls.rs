pub(super) struct Calls<'a> {
    paths: Vec<&'a Path>,
    keys: Vec<u32>,
    order: Vec<u32>,
    rows: Vec<(Span, &'a [Attr])>,
}
impl<'a> Calls<'a> {
    pub(super) fn new(files: &'a SourceFiles<'_>, mut visit: impl FnMut()) -> Self {
        let mut paths = Vec::new();
        let mut keys = Vec::new();
        let mut rows = Vec::new();
        for (rank, (path, (_, file))) in files.iter().enumerate() {
            paths.push(path.as_path());
            for node in nodes(file) {
                if let Node::Use { span, args, .. } = node {
                    visit();
                    keys.extend([rank.try_into().unwrap(), span.line, span.col]);
                    rows.push((*span, args.as_slice()));
                }
            }
        }
        let mut order = vec![0; rows.len()];
        assert!(k::ses_edit_calls(&keys, &mut order).unwrap());
        Self {
            paths,
            keys,
            order,
            rows,
        }
    }
    fn get(&self, path: &Path, head: Span) -> Option<(Span, &'a [Attr])> {
        let file = self.paths.binary_search(&path).ok()?;
        let n = k::ses_edit_get(
            &self.keys,
            &self.order,
            file.try_into().unwrap(),
            head.line,
            head.col,
        )
        .unwrap();
        assert!(n >= 0);
        if n == 0 {
            None
        } else {
            Some(self.rows[n as usize - 1])
        }
    }
}
