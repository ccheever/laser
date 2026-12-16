use super::*;

// The typed APIs accept valid UTF-8. Exercise invalid byte sequences
// separately at the raw transport and use the Rust decoder as the guard.
pub fn run(d: &mut [u64], b: &mut [u8], out: &mut [u8]) -> usize {
    let mut cases = Vec::new();
    for x in 0..=255u8 {
        for (prefix, suffix) in [
            (b"\"".as_slice(), b"\"".as_slice()),
            (b"{\"dependencies\":{\"", b"\":1}}"),
            (b"[", b"]"),
        ] {
            let raw = [prefix, &[x], suffix].concat();
            cases.push(raw);
        }
        let raw = [x];
        if std::str::from_utf8(&raw).is_err() {
            assert!(!json_k::cli_is_json(&raw).unwrap());
            assert!(!json_k::cli_json_holds(&raw).unwrap());
            assert_eq!(
                provider_k::cli_provider_digest(b"implementation", &raw, out).unwrap(),
                -2
            );
            assert_eq!(provider_k::cli_exported_owner(&raw, b".", out).unwrap(), -2);
            assert_eq!(
                provider_k::cli_endorsed(&raw, b"./exact.json", out).unwrap(),
                -2
            );
            let mut rows = [0; 10];
            file_k::cli_capture_begin(&mut rows).unwrap();
            assert_eq!(file_k::cli_capture_read(b"path", &mut rows, b).unwrap(), 4);
            assert_eq!(
                file_k::cli_capture_complete(1, true, &raw, &mut rows, b).unwrap(),
                3
            );
            assert_eq!(rows[0], 0);
        }
    }
    for n in [0, 1, 2, 31, 64, 126, 127, 128, 129, 256] {
        cases.push(format!("{}null{}", "[".repeat(n), "]".repeat(n)).into_bytes());
        cases.push(format!("{}null{}", "{\"x\":".repeat(n), "}".repeat(n)).into_bytes());
        let t = format!("{}string{}", "option<".repeat(n), ">".repeat(n));
        assert_eq!(
            json_k::cli_json_holds(t.as_bytes()).unwrap(),
            json_reference::json_holds(&t)
        );
    }
    for s in [
        "",
        "\n",
        "null\n",
        "[]\t[]",
        "[1,]",
        "\"\\ud800\"",
        "\"\\udc00\"",
        "\"\\ud801\\udc01\"",
        "\"\\x05\"",
        "[true, null, false]",
        "[0,-0,1.5]",
        "[5e-324,-0.0]",
        "1e9999",
        "[1e-9999]",
        "[18446744073709551615]",
        "[18446744073709551616]",
        "[-9223372036854775808]",
        "{\"v\":\"\\r\\n\"}",
    ] {
        cases.push(s.as_bytes().to_owned());
    }
    for input in &cases {
        let original = serde_json::from_slice::<Value>(input);
        let got = shapes::cli_declaration_shapes(input, 0, d, b).unwrap();
        assert_eq!(
            got,
            if original.is_err() { -2 } else { 0 },
            "JSON transport {input:?}"
        );
        let got = cycle_k::cli_acyclic(input, d, b, out).unwrap();
        let wanted = if original.as_ref().is_ok_and(Value::is_array) {
            0
        } else {
            -2
        };
        assert_eq!(got, wanted, "permission transport {input:?}");
        let got = reader_k::cli_package_query(0, input, b"", d, b, out).unwrap();
        if let Ok(value) = original {
            match declaration::agent_words(&value) {
                Ok(result) => {
                    assert_eq!(out[0], 0);
                    assert_eq!(&out[1..got as usize], result.as_bytes(), "agent {input:?}");
                }
                Err(why) => {
                    assert_eq!(out[0], 1);
                    assert_eq!(&out[1..got as usize], why.as_bytes(), "agent {input:?}");
                }
            }
        } else {
            assert_eq!(got, -2, "agent transport {input:?}");
        }
    }
    cases.len()
}
