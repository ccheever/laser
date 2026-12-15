fn flex_cases(buf: &mut String) {
    let span = Span::point(2, 4);
    for s in [
        "none",
        "auto",
        " AUTO ",
        "unset",
        "INITIAL",
        "initial",
        "0",
        "1",
        "0 0 0",
        "0 0 -0",
        "0 0px",
        "0 0 0%",
        "0 0 auto",
        "1 2 3",
        "1 0 0 0",
        "1 0 1px 2px",
        "1px 1 2",
        "1 1px 2",
        "1  2\t4rem",
        "1 2 0.0",
        "min-content",
        "content",
        "fit-content",
        "max-content",
        "2 calc(3px + 1em)",
        "()",
        "0%",
        "0 %",
        "-0%",
        "0.0%",
        "-1",
        "1e+4",
        "2.5",
        "1e900",
        "  ",
        "",
        "1 (x",
        "1 ))(",
        "1) (",
        "1\u{a0}2",
        "π",
        "\u{2003}0 1 30%\u{2003}",
    ] {
        let v = Expr::Str(s.into(), span);
        let (a, b, answer, valid) = match flex_longhands(&v) {
            Some((x, y, basis)) => (x.to_bits(), y.to_bits(), basis, true),
            None => (0, 0, flex_component(&v, 0).unwrap_err().message, false),
        };
        writeln!(
            buf,
            "flex\t{}\t{a}\t{b}\t{}\t{valid}\t{}\t{}",
            hex(s),
            hex(answer),
            flex_bounds(&v),
            flex_basis_bounds(s)
        )
        .unwrap();
    }
    for x in [
        -9223372036854775808.0,
        -9223372036854777856.,
        -1.,
        -0.,
        0.,
        0.5,
        3.,
        4.55,
        10000.,
        10001.,
        9223372036854774784.,
        9223372036854775808.,
        f64::INFINITY,
        f64::from_bits(0x7ff8_0000_0000_0000),
    ] {
        let v = Expr::Number(x, span);
        let neg = Expr::Unary(UnOp::Neg, Box::new(v.clone()), span);
        let Expr::Str(width, _) = split_width(&v).unwrap() else {
            unreachable!()
        };
        // NaN payloads and signs can differ across architectures. Use a
        // fixed representative only for captured NaN results.
        let negated = numeric_literal(&neg).unwrap();
        let negated_bits = if negated.is_nan() {
            0xfff8_0000_0000_0000
        } else {
            negated.to_bits()
        };
        let mess = glass_group(&v).err().map(|e| e.message).unwrap_or_default();
        writeln!(
            buf,
            "number\t{}\t{}\t{}\t{}\t{}",
            x.to_bits(),
            whole_i64(x),
            hex(width),
            hex(mess),
            negated_bits
        )
        .unwrap();
    }
    for t in ["auto", "Auto", "0", "", "10px", "é"] {
        let v = Expr::Str(t.into(), span);
        let result = glass_group(&v);
        let (bits, msg) = match result {
            Ok(Expr::Number(n, _)) => (n.to_bits(), String::new()),
            Err(e) => (0, e.message),
            _ => panic!(),
        };
        writeln!(buf, "glass\t{}\t{bits}\t{}", hex(t), hex(msg)).unwrap();
    }
}
