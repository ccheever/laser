use std::fmt::Write;

fn hex(s: &[u8]) -> String {
    let mut text = String::new();
    for x in s {
        write!(text, "{x:02x}").unwrap();
    }
    text
}
pub(crate) fn record_bytes(
    op: &str,
    p: &[u32],
    a: &[u8],
    b: &str,
    c: &str,
    d: &[u8],
    code: u32,
    output: &[u8],
) {
    let words = p.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>();
    println!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}!",
        op,
        hex(&words),
        hex(a),
        hex(b.as_bytes()),
        hex(c.as_bytes()),
        hex(d),
        code,
        hex(output)
    )
}
fn json(text: &str, path: &str) {
    let (code, v) = crate::static_data::json_cases::answer(text, path);
    record_bytes("json", &[], text.as_bytes(), path, "", &[], code, &v)
}
pub fn run() {
    if std::env::var_os("CT_APP_ONLY").is_some() {
        return crate::static_data::decl_cases::applications();
    }
    crate::static_data::eval_cases::run();
    crate::static_data::decl_cases::run();
    if std::env::var_os("CT_OBSERVE").is_some() {
        crate::static_data::decl_cases::applications()
    }
    for text in [
        "\"\\uFFFF\"",
        "\"\\ud800xuDC00\"",
        "\"\\ud800\\xDC00\"",
        "\"\\ud800u\"",
        "\"\\ud800\\\\DC00\"",
    ] {
        json(text, "surrogates");
    }
    for x in [
        "",
        " ",
        "\n\r\t",
        "true",
        "fALse",
        "none",
        "null",
        "truex",
        "[1 2]",
        "[",
        "[1,]",
        "[1",
        "]",
        "{}",
        "{",
        "{1:1}",
        "{\"x\"}",
        "{\"x\":",
        "{\"x\":0",
        "{\"x\":1,}",
        "{\"x\":1 \"y\":2}",
        "{\"a\":1,\"a\"",
        "{\"a\":1,\"\\u0061\":2}",
        "{\"\":null,\"\":false}",
        "[1, {\"/~~\":[{\"x/~\":1,\"x/~\":2}]}]",
        " \r\n  é\n",
        "🔔",
        "null  \r\n  ?",
        "\u{feff}{}",
        "\"名\\u03c0\\u0000🙂\"",
        "\"a\\",
        "\"a\\é\"",
        "\"a",
        "\"\\u",
        "\"\\u0",
        "\"\\u00",
        "\"\\u000",
        "\"\\u+000\"",
        "\"\\u-0aF\"",
        "\"\\u123😃\"",
        "\"\\u0é1\"",
        "\"\\uZpqx\"",
        "\"\\uD7FF\"",
        "\"\\ud800\"",
        "\"\\udbff\\uDfff\"",
        "\"\\ud800\\udc00\"",
        "\"\\ud800\\udbff\"",
        "\"\\ud800\\uE000\"",
        "\"\\uD800\\u00\"",
        "\"\\uD800\\uzzzz\"",
        "\"\\uDC00\"",
        "\"\\uDFFF\"",
        "\"\\uE000\"",
        "\"\\\"\\\\\\/\\b\\f\\n\\r\\t\"",
        "-",
        "00",
        "-01",
        "0.",
        "-1.e3",
        "0e",
        "1e+",
        "1e-",
        "0e0",
        "1E-000",
        "-0",
        "1e308",
        "1e309",
        "1e-324",
        "1e-323",
        "1.7976931348623157e308",
        "-1.7976931348623159e308",
        "[1,{\"a/~\":-5.67e+999}]",
        "{\"a\":1,\"b\":[false,true,null,4.2,\"c\",{},[]]}",
        "[{\"a\":true},{\"a\":false}]",
    ] {
        json(x, "source/a~.json")
    }
    for i in 0..=127u8 {
        let ch = i as char;
        json(&format!("\"b\\{ch}\""), "");
        json(&format!("\t\n\"x{ch}y\""), "Ω");
        json(&format!("[{ch}]"), "x");
    }
    for n in [1, 2, 9, 10, 63, 64, 65, 66] {
        json(&format!("{}42{}", "[".repeat(n), "]".repeat(n)), "nested");
        json(
            &format!("{}true{}", "{\"~\":".repeat(n), "}".repeat(n)),
            "nested",
        );
    }
    let mut state = 0x6e271a35u32;
    for i in 0..180u32 {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let s = format!(
            "{{\"{i}\": [{state}.{}E{},-0, \"\\u{:04X}\"]}}",
            i % 11,
            (state % 670) as i32 - 340,
            state & 65535
        );
        json(&s, "seed");
        json(&s[..state as usize % s.len()], "cut")
    }
}
