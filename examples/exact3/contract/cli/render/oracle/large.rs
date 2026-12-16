// Cross the production dispatch boundary without large machine allocations.
fn large_cases() {
    const PAGE: usize = 1 << 20;
    let mut checked = 0;
    macro_rules! compare {
        ($actual:expr, $original:expr) => {{
            assert_eq!($actual, $original);
            checked += 1;
        }};
    }
    let mut e = paths().remove(0);
    e.file = Some(Path::new("pages.contract").into());
    e.span.line = 1;
    e.span.col = PAGE as u32;
    e.span.end_col = u32::MAX;
    for length in [PAGE - 1, PAGE, PAGE + 1] {
        let source = "a".repeat(length);
        compare!(
            excerpt_adapter::excerpt_with(&e, |_| Some(source.clone())),
            original::excerpt_with(&e, |_| Some(source.clone()))
        );
    }
    let source = "a".repeat(PAGE - 1) + "🦀\t中\nline two\n";
    std::fs::write("pages.contract", &source).unwrap();
    compare!(excerpt_adapter::excerpt(&e), contract::excerpt(&e));
    e.span.line = 2;
    compare!(excerpt_adapter::excerpt(&e), contract::excerpt(&e));
    let mut raw = source.as_bytes().to_owned();
    raw.push(0xff);
    std::fs::write("pages.contract", raw).unwrap();
    compare!(excerpt_adapter::excerpt(&e), contract::excerpt(&e));
    std::fs::remove_file("pages.contract").unwrap();

    let mut duplicate = e.clone();
    let path = "p".repeat(PAGE - 1);
    e.file = Some(Path::new(&format!("{path}/./x")).into());
    duplicate.file = Some(Path::new(&format!("{path}//x/")).into());
    e.message = source.clone().into();
    duplicate.message = e.message.clone();
    duplicate.span.end_col = 1;
    let mut distinct = duplicate.clone();
    distinct.message = (source.clone() + "x").into();
    let rows = vec![e, duplicate, distinct];
    compare!(
        excerpt_adapter::cap_diagnostics(rows.clone()),
        contract::cap_diagnostics(rows)
    );
    let insert = "\n".repeat(PAGE / 3 + 1);
    let long_line = "x".repeat(PAGE / 2);
    for (p, a, b) in [
        ("lines", "", insert.as_str()),
        ("lines", insert.as_str(), ""),
        ("output", long_line.as_str(), &*"y".repeat(PAGE / 2)),
        (&*path, "a", "b"),
        (&*source, "same", "same"),
        ("text", &*source, "other"),
    ] {
        compare!(diff_adapter::unified(p, a, b), diff::unified(p, a, b));
    }
    println!("page boundary comparisons {checked}");
}
