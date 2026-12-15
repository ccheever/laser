// Direct calls include private cursor states the outer parser cannot reach.
fn main() {
    let mut cases = vec![
        ("view_write_error", "naïve.other".to_owned(), 395459138),
        ("view_write_error", "naïve.other".to_owned(), 0),
        (
            "view_write_error",
            "items.add(x)\ncollection items: X key id origin\n".to_owned(),
            0,
        ),
        ("property_decl", "always \"p\":\n  writes none\n".to_owned(), 0),
        ("property_decl", "after clock \"p\":\n  writes none\n".to_owned(), 0),
    ];
    for status in [
        "-3",
        "0",
        "0.5",
        "1",
        "4294967294",
        "4294967295",
        "4294967296",
        "5000000000",
        "1e300",
    ] {
        cases.push((
            "routes_decl",
            format!("routes App:\n  redirect \"/x\" -> home status={status}\n"),
            0,
        ));
    }
    for (entry, src, mode) in &cases {
        let rust = cs_capture::parser::observe(entry, src, *mode);
        let k = adapted::parser::observe(entry, src, *mode);
        assert_eq!(rust, k, "{entry} {src:?} {mode}");
    }
    println!("Matched {} audit regressions", cases.len());
}
