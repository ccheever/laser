// Use the original test helpers, including their private filename function.
#[allow(dead_code)]
mod records_fixture {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/support/records.rs"
    ));

    pub(super) fn filename_for(key: &str) -> String {
        filename(key)
    }

    pub(super) fn ceiling(file: &str, brotli: bool, found: bool, value: u64, limit: u64) -> String {
        let row = |n| serde_json::json!({"file":file, "raw":if brotli {0} else {n}, "brotli":if brotli {n} else {0}});
        let limits = if found { vec![row(limit)] } else { vec![] };
        let messages = byte_failures(&[row(value)], &limits);
        if found {
            messages.into_iter().next().unwrap_or_default()
        } else {
            // Missing key first, then raw and brotli, in that order.
            messages[1 + usize::from(brotli)].clone()
        }
    }

    pub(super) fn vectors(cases: &mut Vec<Value>) {
        use serde_json::json;
        for key in ["a/b", "%2F", "/%", "%/x//", "", "é%🎈", "a.b", "a\0\n"] {
            cases.push(json!(["filename", key, filename(key)]));
        }
        for html in [
            "<script>1</script>",
            "",
            "<script></script>",
            "<script>é</script>x<script>🐦</script></script>",
            "<script src='x'>",
            "text</script>",
            "<script>",
            "<script>x<script></script>",
        ] {
            let result = std::panic::catch_unwind(|| inline_scripts(html))
                .map_err(|e| {
                    assert_eq!(
                        e.downcast_ref::<String>()
                            .map(String::as_str)
                            .or_else(|| e.downcast_ref::<&str>().copied()),
                        Some("closed inline script")
                    );
                })
                .ok();
            cases.push(json!(["inline", html, result]));
        }
        for (file, value, limit) in [
            ("a", 2u64, 1u64),
            ("b", 1, 1),
            ("c", 0, 1),
            ("é\n\"", u64::MAX, u64::MAX - 1),
            ("", 0, 0),
        ] {
            for brotli in [false, true] {
                for found in [false, true] {
                    cases.push(json!([
                        "ceiling",
                        file,
                        brotli,
                        found,
                        value,
                        limit,
                        ceiling(file, brotli, found, value, limit)
                    ]));
                }
            }
        }
    }
}
