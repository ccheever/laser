impl RawToken {
    /// Query the K trivia classification.
    pub fn is_trivia(self) -> bool {
        syntax_ffi::cs_trivia_query(self.kind as u32).unwrap()
    }
    /// Borrow the source at the byte range returned by K.
    pub fn text(self, src: &str) -> &str {
        let bounds =
            syntax_ffi::cs_text_query(self.kind as u32, self.start, self.end, self.line, self.col)
                .unwrap();
        &src[bounds.start as usize..bounds.end as usize]
    }
}

pub(crate) fn decode(rows: &[u32]) -> Vec<RawToken> {
    use RawKind::*;
    let kinds = [
        Bom, Whitespace, Newline, Comment, Slashdash, Ident, Number, UnitNumber, Str, Template,
        HexColor, Punct, Error,
    ];
    rows.chunks_exact(5)
        .map(|w| RawToken {
            kind: kinds[w[0] as usize],
            start: w[1],
            end: w[2],
            line: w[3],
            col: w[4],
        })
        .collect()
}

/// Loan enough rows for one token per source byte.
pub fn scan_raw(src: &str) -> Vec<RawToken> {
    let mut raw = vec![0; src.len() * 5];
    let mut stack = vec![0; src.len() + 1];
    let r = syntax_ffi::cs_scan_raw(src.as_bytes(), &mut raw, &mut stack).unwrap();
    assert_eq!(r.status, 0);
    decode(&raw[..r.count as usize * 5])
}

/// Borrow the numeric prefix and map K's unit ID.
pub fn split_unit_number(slice: &str) -> Option<(&str, &'static str)> {
    let r = syntax_ffi::cs_split_unit_number(slice.as_bytes()).unwrap();
    crate::grammar_table::KNOWN_UNITS
        .get(r.status as usize)
        .map(|&u| (&slice[..r.value as usize], u))
}

pub(crate) fn vendor_attr_dashes(src: &str, pos: usize) -> Option<usize> {
    let n = syntax_ffi::cs_vendor_query(src.as_bytes(), pos.try_into().unwrap()).unwrap();
    (n != 0).then_some(n as usize)
}
