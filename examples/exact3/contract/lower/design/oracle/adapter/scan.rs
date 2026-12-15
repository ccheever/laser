pub(crate) fn words(text: &str) -> impl Iterator<Item = &str> {
    let mut pairs = vec![0; text.len() + 1];
    let n = crate::ffi::cl_theme_scan_words(text.as_bytes(), &mut pairs).unwrap();
    assert_ne!(n, u32::MAX);
    (0..n as usize).map(move |i| {
        let a = pairs[2 * i] as usize;
        &text[a..a + pairs[2 * i + 1] as usize]
    })
}

pub(crate) fn dotted_name(word: &str) -> bool {
    crate::ffi::cl_theme_scan_dotted_name(word.as_bytes()).unwrap()
}

fn number(e: &Expr) -> bool {
    design_lits(e, false).0 & 2 != 0
}

fn literal(e: &Expr) -> bool {
    design_lits(e, false).0 & 1 != 0
}

fn values(e: &Expr, out: &mut Vec<(String, Span, bool)>) {
    for item in design_lits(e, true).1 {
        strings(item, true, out);
    }
}

pub(crate) fn literal_leaves(e: &Expr, out: &mut Vec<(String, Span)>) {
    for item in design_lits(e, false).1 {
        let Expr::Str(s, span) = item else {
            unreachable!()
        };
        out.push((s.clone(), *span));
    }
}
