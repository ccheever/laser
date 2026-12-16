impl Edit {
    pub(crate) fn compile_range(
        &self,
        error: &contract::CompileError,
    ) -> Option<exact_diag::Range> {
        let path = error.file.as_deref();
        let name = path.and_then(|p| self.sources.name_at(p));
        let source = name.and_then(|key| self.sources.text(key));
        let span = error.span;
        let mut position = [0; 4];
        if !k::ses_edit_compile_range(
            edit_path_bytes(&self.path),
            path.map_or(&[], edit_path_bytes),
            self.after.as_bytes(),
            source.unwrap_or_default().as_bytes(),
            name.is_some(),
            source.is_some(),
            span.line,
            span.col,
            span.end_col,
            &mut position,
        )
        .unwrap()
        {
            return None;
        }
        Some(exact_diag::Range {
            file: name.unwrap().to_owned(),
            start: position[0] as usize,
            end: position[1] as usize,
            line: position[2] as usize,
            column: position[3] as usize,
        })
    }
}
