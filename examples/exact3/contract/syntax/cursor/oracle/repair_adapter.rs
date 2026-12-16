    pub(super) fn number_spelling(&mut self, span: Span) -> &'src str {
        let mut state = [self.line_count, 0, 0, 0, 0];
        let mut output = Vec::new();
        source_text(self.source, span, None, &mut self.lines, &mut state, &mut output).unwrap();
        #[cfg(test)]
        if self.line_count == 0 && state[0] != 0 {
            self.spelling_work.indexes += 1;
        }
        self.line_count = state[0];
        &self.source[state[1] as usize..state[2] as usize]
    }

    pub(super) fn retired_view(&mut self, span: Span, replacement: &str) {
        let mut bytes = vec![0; 128];
        let mut note = [0];
        let mut change = [0; 3];
        let result = syntax_ffi::cs_p_view_plan(0, 0, replacement.as_bytes(), &mut note,
                                                &mut change, &mut bytes).unwrap();
        assert_eq!(result.status, 0);
        bytes.truncate(result.value as usize);
        let tokens = [span];
        let text = [replacement];
        self.retired.push(SyntaxError {
            id: "syntax-view-keyword",
            message: String::from_utf8(bytes).unwrap(),
            span: tokens[note[0] as usize],
        });
        self.edits.push(Edit::new(tokens[change[0] as usize], tokens[change[1] as usize],
                                  text[change[2] as usize]));
    }

    pub(super) fn method_edits(&self, start: usize, name: &str, count: usize) -> Vec<Edit> {
        let (tokens, text) = self.loan.get_or_init(|| self.token_window(0, self.tokens.len()));
        let mut edits = [0; 9];
        let mut bytes = vec![0; name.len() + 4];
        let result = syntax_ffi::cs_p_method_plan(
            start.try_into().unwrap(), self.pos.try_into().unwrap(), count.try_into().unwrap(),
            tokens, text, name.as_bytes(), &mut edits, &mut bytes,
        ).unwrap();
        assert_eq!(result.status, 0);
        edits.chunks_exact(3).take(result.value as usize).map(|row| {
            let at = self.tokens[row[0] as usize].span;
            let replacement = &bytes[row[1] as usize..row[2] as usize];
            Edit::new(at, at, std::str::from_utf8(replacement).unwrap())
        }).collect()
    }
}

fn source_text(src: &str, start: Span, end: Option<Span>, lines: &mut Vec<u32>,
               state: &mut [u32; 5], bytes: &mut Vec<u8>) -> Option<usize> {
    let last = end.unwrap_or(start);
    loop {
        let r = syntax_ffi::cs_p_source_text(
            u32::from(end.is_some()), src.as_bytes(), start.line, start.col, start.end_col,
            start.source_id, last.line, last.end_col, lines, state, bytes,
        ).unwrap();
        match r.status {
            0 => return (r.value != u32::MAX).then_some(r.value as usize),
            3 => lines.resize(64.max(lines.len() * 2), 0),
            6 => bytes.resize(128.max(2 * bytes.len()), 0),
            _ => panic!("invalid source text request"),
        }
    }
}
