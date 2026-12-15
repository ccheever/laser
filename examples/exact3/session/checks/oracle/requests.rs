use crate::pack::pack;
use exact_session::request_json::{matches_request, parse_expected, Body, Error};
use serde_json::json;

fn parse(input: &str) {
    let (tag, bytes) = match Body::parse(input) {
        Ok(v) => {
            let mut data = vec![];
            pack(&v, &mut data);
            (0, data)
        }
        Err(e) => (
            if matches!(e, Error::Invalid(_)) { 1 } else { 2 },
            e.to_string().into_bytes(),
        ),
    };
    let mut expected = vec![];
    match parse_expected(Some(input)) {
        Ok(Some(v)) => pack(&v, &mut expected),
        Err(e) => expected = e.into_bytes(),
        _ => unreachable!(),
    }
    println!("{}", json!(["parse", input, tag, bytes, expected]));
}

fn check(
    method: &str,
    url: &str,
    body: Option<&str>,
    n: usize,
    actual: &str,
    target: &str,
    payload: &[u8],
) {
    let expected = parse_expected(body).unwrap();
    let mut packet = vec![];
    if let Some(v) = &expected {
        pack(v, &mut packet);
    }
    let requests = vec![(actual.to_owned(), target.to_owned(), payload.to_vec()); n];
    let (answer, err) = match matches_request(method, url, expected.as_ref(), &requests) {
        Ok(result) => (u32::from(result), String::new()),
        Err(e) => (2, e),
    };
    println!(
        "{}",
        json!(["match", method, url, body, packet, n, actual, target, payload, answer, err])
    );
}

pub fn emit() {
    let tests = include_str!("../src/test_driver_tests.rs");
    let notes = include_str!("../../apps/notes/app.test.contract");
    for line in tests.lines().chain(notes.lines()) {
        let Some(rest) = line.trim().strip_prefix("expect request ") else {
            continue;
        };
        let (verb, rest) = rest.split_once(' ').unwrap();
        let (url, body) = rest.strip_prefix('"').unwrap().split_once('"').unwrap();
        let b = body.trim();
        let input = (!b.is_empty()).then_some(b);
        if !b.is_empty() {
            parse(b)
        }
        let issued = if url.contains("43210") {
            br#"{"id":"1"}"#.as_slice()
        } else {
            b.as_bytes()
        };
        check(verb, url, input, 1, verb, url, issued);
    }
    for value in [
        "",
        " \r\n\t",
        "null",
        "true",
        " false ",
        "nullx",
        "n",
        "tru",
        "f",
        "no",
        "x",
        "'",
        "\\",
        "é",
        "🎨",
        "\0",
        "[",
        "[]",
        "{}",
        "[1 2]",
        "[0,]",
        "[1",
        "{",
        r#"{"x" 2}"#,
        r#"{"a":1,}"#,
        r#"{"z":true "x":1}"#,
        r#"{"b":2,"c":{},"a":[-1,2,null],"d":false}"#,
        r#"{"z":1,"a":2,"y":3,"b":"é","x":false}"#,
        r#"{"a":1,"a"}"#,
        r#"{"title":"wrong","\u0074itle":""}"#,
        r#"{"a":0,"A":0,"a":7}"#,
        r#"{"\u0000\t\n":1,"\u0000\t\n":2}"#,
        r#"{"\u0301":true,"́":false}"#,
        r#""a\n\t\uD83C\uDFA8""#,
        r#""a\"#,
        r#""x"#,
        r#""a\q""#,
        r#""\u+012""#,
        r#""\uD800""#,
        r#""\uD800\n""#,
        r#""\uDC00""#,
        r#""\ud800\u0000""#,
        r#""\u1""#,
        "\"\n\"",
        "\"\t\"",
        "\"\0\"",
        "-",
        "-0",
        "0e999999999999999999999",
        "-0.00e-123456789012345678901",
        "1.",
        "1e",
        "1E+",
        "2.0e-",
        "00",
        "1E2",
        "-10.002300E+02",
        "9007199254740993",
        "1.00000000000000000001",
        "1e9223372036854775807",
        "1e9223372036854775808",
        "1e-9223372036854775808",
        "1e-9223372036854775809",
        "10e9223372036854775807",
        "0.1e-9223372036854775808",
        "1.1e9223372036854775807",
        "10e-9223372036854775808",
    ] {
        parse(value);
    }
    for n in [127, 128, 129, 130] {
        for center in ["", "1"] {
            let input = format!("{}{center}{}", "[".repeat(n), "]".repeat(n));
            parse(&input);
            check("GET", "/", Some("null"), 1, "GET", "/", input.as_bytes());
        }
    }
    for (n, method, url) in [
        (0, "PATCH", "/1"),
        (2, "PATCH", "/1"),
        (1, "POST", "/1"),
        (1, "PATCH", "/2"),
    ] {
        check("PATCH", "/1", Some("1"), n, method, url, b"1");
    }
    for (a, b) in [
        ("null", ""),
        ("true", ""),
        ("null", "null"),
        ("1", "1.0"),
        ("10", "1e1"),
        ("[1,2]", "[2,1]"),
        ("1", "invalid JSON"),
        ("1", "1e9223372036854775808"),
        (r#"{"id":1,"title":""}"#, r#"{ "title":"", "id": 1 }"#),
        (r#"{"id":1,"title":""}"#, r#"{"id":"1","title":""}"#),
        (r#"{"id":1,"title":""}"#, r#"{"id":1,"title":"","extra":0}"#),
        (
            r#"{"id":1,"title":""}"#,
            r#"{"id":1,"title":"wrong","\u0074itle":""}"#,
        ),
        (
            r#"{"n":9007199254740993,"d":1.00000000000000000001,"s":"quoted \"value\""}"#,
            r#"{"s":"quoted \"value\"","n":9007199254740993.0,"d":100000000000000000001e-20}"#,
        ),
    ] {
        check("PATCH", "/1", Some(a), 1, "PATCH", "/1", b.as_bytes());
    }
    check("GET", "/", Some("true"), 1, "GET", "/", &[255]);
    check("GET", "/", None, 1, "GET", "/", b"{}");
}
