pub fn scan_raw(src: &str) -> Vec<RawToken> {
    use RawKind::*;
    let kinds = [
        Bom, Whitespace, Newline, Comment, Slashdash, Ident, Number, UnitNumber, Str, Template,
        HexColor, Punct, Error,
    ];
    let mut words = vec![0; 5 * src.len()];
    let mut stack = vec![0; src.len() + 1];
    let result = vnext_ffi::ffi::cs_scan_raw(src.as_bytes(), &mut words, &mut stack).unwrap();
    assert_eq!(result.status, 0);
    words[..5 * result.count as usize]
        .chunks_exact(5)
        .map(|r| RawToken {
            kind: kinds[r[0] as usize],
            start: r[1],
            end: r[2],
            line: r[3],
            col: r[4],
        })
        .collect()
}
