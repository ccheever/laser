    pub(crate) fn token(self) -> Self {
        let s = syntax_ffi::cs_token_position(
            self.line,
            self.col,
            self.end_col,
            self.source_id,
            self.expression.map_or(0, |v| v.get()),
        )
        .unwrap();
        Self {
            line: s.line,
            col: s.col,
            end_col: s.end_col,
            source_id: s.source_id,
            expression: std::num::NonZeroU32::new(s.expression),
        }
    }

    fn coordinates(self) -> [u32; 4] {
        let mut words = [0; 4];
        assert!(
            syntax_ffi::cs_coordinate_words(
                self.line,
                self.col,
                self.end_col,
                self.source_id,
                &mut words
            )
            .unwrap()
        );
        words
    }

    fn write_coordinates(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut bytes = [0; 128];
        let n = syntax_ffi::cs_coordinate_text(
            self.line,
            self.col,
            self.end_col,
            self.source_id,
            &mut bytes,
        )
        .unwrap();
        f.write_str(std::str::from_utf8(&bytes[..n as usize]).unwrap())
    }
}

impl std::fmt::Debug for Span {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Rust propagates debug radix and pretty printing to these fields.
        let [line, col, end_col, source_id] = self.coordinates();
        f.debug_struct("Span")
            .field("line", &line)
            .field("col", &col)
            .field("end_col", &end_col)
            .field("source_id", &source_id)
            .finish()
    }
}
impl PartialEq for Span {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}
impl Eq for Span {}
impl PartialOrd for Span {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Span {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        syntax_ffi::cs_coordinate_order(&self.coordinates(), &other.coordinates())
            .unwrap()
            .cmp(&0)
    }
}
impl std::hash::Hash for Span {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        let [a, b, c, d] = self.coordinates();
        (a, b, c, d).hash(state);
    }
}
impl std::fmt::Display for Span {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.write_coordinates(f)
    }
}
