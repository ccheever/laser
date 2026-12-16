pub fn scan_raw(src: &str) -> Vec<RawToken> {
    use RawKind::*;
    let kinds = [
        Bom, Whitespace, Newline, Comment, Slashdash, Ident, Number, UnitNumber, Str, Template,
        HexColor, Punct, Error,
    ];
    let bytes = src.as_bytes();
    let size = u32::try_from(bytes.len()).expect("source exceeds the raw token offset range");
    let mut words = vec![0; 5 * bytes.len().clamp(1, 4096)];
    let mut stack = vec![0; bytes.len().clamp(1, 64)];
    let mut tokens = Vec::new();
    let (mut pos, mut line, mut col, mut index) = (0, 1, 1, 0);
    loop {
        let page =
            vnext_ffi::ffi::cli_vnext_page(bytes, pos, line, col, index, &mut words, &mut stack)
                .unwrap();
        tokens.extend(
            words[..5 * usize::try_from(page.count).unwrap()]
                .chunks_exact(5)
                .map(|r| RawToken {
                    kind: kinds[usize::try_from(r[0]).unwrap()],
                    start: r[1],
                    end: r[2],
                    line: r[3],
                    col: r[4],
                }),
        );
        match page.status {
            0 => {
                assert_eq!(page.pos, size);
                return tokens;
            }
            2 => assert!(page.pos > pos, "empty token page"),
            3 => {
                let next = stack.len().saturating_mul(2).min(bytes.len());
                assert!(next > stack.len(), "invalid template depth");
                stack.resize(next, 0);
            }
            7 => panic!("raw token position overflow"),
            _ => panic!("invalid raw token source"),
        }
        (pos, line, col, index) = (page.pos, page.line, page.col, page.index);
    }
}
