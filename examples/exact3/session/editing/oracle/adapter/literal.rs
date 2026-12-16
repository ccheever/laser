impl Compiled<'_> {
    pub(super) fn literal(
        &self,
        path: &Path,
        head: Span,
        attr: &Attr,
        rows: &[exact_kernel_style::StyleId],
    ) -> bool {
        let (p, bytes) = edit_views(self.plan);
        let derives = edit_derives(self.plan);
        let theme = edit_theme(self.plan);
        let input = EditLiteral::new(self, path, head, attr, rows);
        let mut views = vec![0; 64];
        loop {
            let code = k::ses_edit_literal(
                &p,
                &derives,
                &input.sites,
                &input.fields,
                &input.origins,
                &bytes,
                &theme,
                &input.names,
                attr.name.as_bytes(),
                &input.written,
                &mut views,
            )
            .unwrap();
            match code {
                -2 => {
                    assert!(views.len() < u32::MAX as usize);
                    views.resize(views.len().saturating_mul(2).min(u32::MAX as usize), 0);
                }
                0 => return false,
                1 => return true,
                _ => unreachable!(),
            }
        }
    }
}
