struct EditLiteral {
    sites: Vec<u32>,
    fields: Vec<u32>,
    origins: Vec<u32>,
    names: Vec<u8>,
    written: Vec<u8>,
}
impl EditLiteral {
    fn new(
        compiled: &Compiled<'_>,
        path: &Path,
        head: Span,
        attr: &Attr,
        rows: &[exact_kernel_style::StyleId],
    ) -> Self {
        let sites = edit_sites(compiled, path, head);
        let tag = |expr: &Expr| match expr {
            Expr::Str(..) => 4,
            Expr::Number(..) => 1,
            Expr::Unary(contract_syntax::UnOp::Neg, ..) => 2,
            Expr::Unary(contract_syntax::UnOp::Not, ..) => 3,
            _ => 0,
        };
        let child = match &attr.value {
            Expr::Unary(_, value, _) => tag(value),
            _ => 0,
        };
        let mut fields = vec![attr.span.line, attr.span.col, tag(&attr.value), child];
        fields.extend(rows.iter().map(|row| row.bit()));
        let mut origins = Vec::new();
        let mut names = Vec::new();
        for site in sites.chunks_exact(2) {
            for row in rows {
                if let Some(at) = compiled.map.written_style(site[0] as usize, *row) {
                    origins.extend([
                        at.span.line,
                        at.span.col,
                        names.len().try_into().unwrap(),
                        at.name.len().try_into().unwrap(),
                    ]);
                    names.extend(at.name.as_bytes());
                } else {
                    origins.extend([0, 0, u32::MAX, 0]);
                }
            }
        }
        let written = compiled
            .plan
            .bindings
            .iter()
            .map(|b| u8::from(b.written))
            .collect();
        Self {
            sites,
            fields,
            origins,
            names,
            written,
        }
    }
}
