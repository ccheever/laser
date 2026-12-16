pub fn lc_record() {
    record_decimals();
    record_styles();
    record_percent();
    use serde_json::json;
    for (i, n) in names().into_iter().enumerate() {
        println!("{}", json!(["name", i, n]));
    }
    for (a, b) in [
        ("2.015625px", "2.01562px"),
        ("10px 19px 19px", "10px 19px 19px"),
        ("12px repeat(auto-fit, 25px)", "12px repeat(auto-fit, 25px)"),
        ("2.03125px", "2.01562px"),
        ("auto", "none"),
        ("10px 19px", "10px 19px 19px"),
        ("25%", "25px"),
        ("", "(, )"),
        ("1e-9rem", "0rem"),
        ("1.2px", "1.2000061px"),
        ("a\u{2003}b", "a,b"),
        ("1e9%", "1000005000%"),
        ("0", "0.000005"),
        ("-0.0000051", "0"),
        ("1e999", "1e999"),
        ("1.0e+5", "1e+5"),
        ("12.0é", "12é"),
        ("1000000", "999995"),
        ("999995", "1000000"),
        ("1000000", "999994.999999"),
        ("-0", "-2e999"),
        ("-2e999", "-0"),
        ("-1000000px", "-999995px"),
        ("1e400", "-1e400"),
        ("5e-324", "0"),
        ("1", "1.000005"),
        ("1\u{85}2", "1 2"),
        ("1\u{feff}2", "1 2"),
        ("1\u{180e}2", "1 2"),
    ] {
        println!("{}", json!(["agree", a, b, agree(a, b)]));
    }
    for s in [
        "repeat(0, 1px)",
        "repeat(1, )",
        "repeat(4, )",
        "repeat(+02, minmax(15px, 2fr))",
        "repeat(2, repeat(3, x))",
        "a repeat(3, 9px)b repeat(auto-fill, )c",
        "repeat(3,1fr)",
        "repeat(5, (a)",
        "repeat(18446744073709551616, x)",
        "repeat(, x)",
        "10px repeat(2, 19px)",
        "12px repeat(auto-fit, 25px)",
    ] {
        let r = std::panic::catch_unwind(|| expand_repeats(s)).map_err(|p| {
            p.downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap()
        });
        println!(
            "{}",
            json!(["expand", s, r.is_ok(), r.unwrap_or_else(|v| v)])
        );
    }
    for x in [
        None,
        Some("normal"),
        Some("dense"),
        Some("repeat(3, 2px)"),
        Some("none"),
    ] {
        let values = vec![x.map(str::to_owned); names().len()];
        for (i, v) in browser(&values).into_iter().enumerate() {
            println!("{}", json!(["browser", i, x, x, v]));
        }
    }
    for x in [-100001, -64, -1, 0, 1, 32, 65, 32769, i32::MAX, i32::MIN] {
        println!(
            "{}",
            json!(["measure", x, false, border(LayoutUnit::from_raw(x))])
        );
    }
    for x in [0u16, 1, 29, 100, 1000, 65535] {
        let p = f32::from(x) / 100.;
        println!(
            "{}",
            json!([
                "measure",
                p.to_bits() as i32,
                true,
                length(LengthValue::Percent(p))
            ])
        );
    }
}
fn record_decimals() {
    for s in [
        "0",
        "-0.00",
        "1",
        "29",
        "-100",
        "123.45",
        "-0.00009",
        "1e-17",
        "1e-18",
        "1e22",
        "1e23",
        "1e500",
        "9007199254740991",
        "9007199254740993",
        "9223372036854775807",
        "-4294967297",
        "0.00000000000000015",
        "1.0000000000000001",
    ] {
        let p: AuthoredPercentage = s.parse().unwrap();
        println!(
            "{}",
            serde_json::json!([
                "decimal",
                parts(p),
                std::panic::catch_unwind(|| decimal(p)).ok()
            ])
        );
    }
    for i in [0, 1, 10, 19, 100, -15] {
        let p = AuthoredPercentage::from_basis_points(i);
        println!(
            "{}",
            serde_json::json!([
                "decimal",
                parts(p),
                std::panic::catch_unwind(|| decimal(p)).ok()
            ])
        );
    }
}
