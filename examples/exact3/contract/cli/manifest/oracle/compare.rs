include!("abi/entries.rs");

fn word(data: &mut &[u8]) -> u32 {
    u32::from_le_bytes(data.split_off(..4).unwrap().try_into().unwrap())
}

fn main() {
    table_requests();
    let mut b = [0; 2];
    let mut d = [0; 128];
    for (op, a, c) in [
        (0, &b""[..], &b""[..]),
        (1, b"\xff", b""),
        (1, b"", b"\xff"),
    ] {
        assert_eq!(
            cli_manifest_query(op, b"{}", a, c, b"", false, &mut b, &mut d).unwrap(),
            -2
        );
    }
    // Every step of the three-file read protocol, including the absence
    // and refused-read states that look alike to a stale-only query.
    let mut path = [0u8; 32];
    for (step, status, generated, receipt, wanted) in [
        (0, 0, false, "", "app.json"),
        (1, 2, true, "", ""),
        (1, 0, false, "", ".shells/app.json"),
        (2, 1, false, "", ""),
        (2, 0, true, "", ".shells/app-source.sha256"),
        (3, 0, false, "none", ""),
        (3, 0, true, "none", ".shells/app.json"),
        (3, 2, true, "none", ""),
        (3, 1, true, "bad", ""),
        (
            3,
            1,
            true,
            "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a",
            ".shells/app.json",
        ),
    ] {
        let n = cli_read_with_source_in(
            step,
            status,
            generated,
            b"{}",
            receipt.as_bytes(),
            &mut path,
        )
        .unwrap();
        assert_eq!(n, wanted.len() as i64);
        assert_eq!(&path[..n as usize], wanted.as_bytes());
        if n > 0 {
            assert_eq!(
                cli_read_with_source_in(
                    step,
                    status,
                    generated,
                    b"{}",
                    receipt.as_bytes(),
                    &mut path[..n as usize - 1]
                )
                .unwrap(),
                -1
            );
        }
    }
    assert_eq!(
        cli_read_with_source_in(4, 0, false, b"", b"", &mut path).unwrap(),
        -2
    );
    assert_eq!(
        cli_read_with_source_in(0, 3, false, b"", b"", &mut path).unwrap(),
        -2
    );
    let data = std::fs::read("frames").unwrap();
    let mut rest = &data[..];
    let mut cases = 0;
    while !rest.is_empty() {
        let op = word(&mut rest);
        let len = word(&mut rest) as usize;
        let size = word(&mut rest) as usize;
        let an = word(&mut rest) as usize;
        let cn = word(&mut rest) as usize;
        let a = rest.split_off(..an).unwrap();
        let c = rest.split_off(..cn).unwrap();
        let input = rest.split_off(..len).unwrap();
        let wanted = rest.split_off(..size).unwrap();
        let mut b = vec![0; len];
        let mut d = vec![0; size];
        let n = cli_manifest_query(op, input, a, c, b"", false, &mut b, &mut d).unwrap();
        assert_eq!(
            n,
            size as i64,
            "case {cases}, input {}",
            String::from_utf8_lossy(input)
        );
        assert_eq!(&d[..size], wanted, "case {cases}");
        if size > 0 {
            let short = cli_manifest_query(op, input, a, c, b"", false, &mut b, &mut d[..size - 1])
                .unwrap();
            assert_eq!(short, -1, "short output at case {cases}");
        }
        cases += 1;
    }
    println!("{cases} matched");
}

fn table_requests() {
    for (input, expected) in [
        (
            r#"{"files":{"en.json":{"error":"denied"},"fr.json":"{}"},"base":"fr"}"#,
            r#"![["strings-table","en.json","denied"]]"#,
        ),
        ("{}", r#""strings""#),
        (
            r#"{"files":{"bad_1.json":null,"fr.json":null,"en.json":null}}"#,
            r#""en.json""#,
        ),
        (
            r#"{"files":{"EN.json":"{}","en.json":null,"de.txt":null,"fr.json":null}}"#,
            r#""fr.json""#,
        ),
        (r#"{"files":"not found","missing":true}"#, "null"),
        (
            r#"{"base":"en","files":"permission denied"}"#,
            r#"![["strings-unreadable","","permission denied"]]"#,
        ),
        (
            r#"{"files":{"en.json":{"error":"denied"},"fr.json":null}}"#,
            r#""fr.json""#,
        ),
        (
            r#"{"files":{"en.json":{"hex":"7b7d"}}}"#,
            r#"["en",{"en":{}}]"#,
        ),
    ] {
        let mut b = vec![0; input.len()];
        let mut d = vec![0; expected.len()];
        let n =
            cli_manifest_query(31, input.as_bytes(), b"", b"", b"", false, &mut b, &mut d).unwrap();
        assert_eq!(n, expected.len() as i64, "{input}");
        assert_eq!(d, expected.as_bytes(), "{input}");
    }
}
