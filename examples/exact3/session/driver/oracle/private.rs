include!("private.inc");
fn hex(s: &[u8]) -> String {
    if s.is_empty() {
        return "-".into();
    }
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn main() {
    for (target, names) in [
        ("detail-name", vec!["detail-name", "Detail-name"]),
        ("detail-name", vec!["Detail-name", "detail-NAME"]),
        ("nonexistent", vec!["title", "save", "status"]),
        ("hello", vec!["yellow", "hallo", "hell", "hallo"]),
        ("A", vec!["A", "a"]),
        ("a", vec!["a"]),
        ("", vec!["", "x"]),
        ("", vec!["xy"]),
        ("a", vec!["xyz"]),
        ("", vec!["abc"]),
        ("", vec![]),
        ("abé", vec!["a日", "abc", "ab🙂"]),
        ("🙂🙂🙂", vec!["🙂éあ"]),
        ("aBcdefghi", vec!["abcxxxghi"]),
        ("12345678", vec!["12345xxx"]),
        ("zyx", vec!["ZyX", "ZYX", "zyx"]),
        ("AZ", vec!["az"]),
        ("x", vec!["a", "b", "c"]),
        ("missing", vec!["failure", "status"]),
    ] {
        let mut sorted: Vec<_> = names.iter().map(|s| s.to_string()).collect();
        sorted.sort();
        sorted.dedup();
        let hint = did_you_mean(target, &sorted);
        let expected = names
            .iter()
            .position(|id| format!(" (did you mean {id:?}?)") == hint)
            .map_or(0, |n| n + 1);
        println!(
            "hint {} {expected} {}",
            hex(target.as_bytes()),
            names
                .iter()
                .map(|n| hex(n.as_bytes()))
                .collect::<Vec<_>>()
                .join(" ")
        );
    }
    for body in [
        &b""[..],
        b"{}",
        b"a b  \r\n",
        b" \t",
        b"\xc2\xa0",
        b"\xff\x80",
        b"\xe0\x80",
        b"\xf0\x90",
        b"\xf0\x90\x80a",
        b"\xffx\n",
        b"\xc2\x80\xe3\x80\x80",
    ] {
        let expected = format_requests(&[("PATCH".to_string(), "/".to_string(), body.to_vec())]);
        println!("http {} {}", hex(body), hex(expected.as_bytes()));
    }
    for arg in [
        "data",
        "settle",
        "",
        "1",
        "+",
        "+-0",
        "+1",
        "+99",
        "+.25",
        "++1",
        "+-1",
        "+1e309",
        "+inf",
        "+NaN",
        " +1",
        "+1 ",
        "+4e-324",
        "+-0.00000000",
        "+-1e-999",
        "+0",
        "+.0e-1",
    ] {
        let (action, bits) = match arg {
            "data" | "settle" => (9, 0),
            arg => match clock(arg) {
                Ok(n) => (8, n.to_bits()),
                Err(_) => (15, 0),
            },
        };
        println!("clock {} {action} {bits}", hex(arg.as_bytes()));
    }
}
