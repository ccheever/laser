use exact_core_fetch::normalized_request_url as normalize;
fn main() {
    // Harvest absolute HTTP URLs from the page tests before adding boundaries.
    let tests = include_str!(concat!(
        env!("RUST_TREE"),
        "/engine/core-fetch/src/select/paged_tests.rs"
    ));
    let mut inputs: Vec<_> = tests
        .split('"')
        .filter(|s| s.starts_with("https://"))
        .map(String::from)
        .collect();
    for s in [
        "",
        "/",
        "http://",
        "ftp://example.com",
        "https://a:",
        "https://b@a",
        "HTTP://EXAMPLE.COM:80",
        "https://example.com:443/a",
        "https://%65xample.com:1",
        "http://a:65536",
        "https://a:65535?",
        "http://a:abc",
        "https://a/a/../b",
        "http://127.1",
        "http://0xffffffff",
        "http://0x100000000",
        "http://1.2.3.256",
        "https://[::1]:443/",
        "https://[2001:0db8::1]:8443/a",
        "https://[::zz]",
        "https://bücher.example/über?q=é#ß",
        "https://a/b c{d}?q='a'",
        "https://%C3%BC.example",
        "https://%ff.example",
        "https://a/%2E%2e/end",
        " https://a/a b  ",
        "https://a/b\\c?d\\e",
        "https://a\\b",
        "https://a/x^y",
        "https://a/a//../b",
        "https://a/a/./../b?",
        "https://a:0",
        "https://a:000080",
        "https://a/@b",
        "http://a./",
        "http://a..b",
        "http://./",
        "http://0x7f.01",
        "http://[::ffff:192.0.2.1]",
        "https://%00.example",
        "https://%2f.example",
        "https://%40.example",
        "https://%3a.example",
        "https://ＢÜＣＨＥＲ。example/",
        "https://e\u{301}.example",
        "http://faß.de/",
        "http://xn--/",
        "http://xn--a.de/",
        "http://xn--bcher-kva.example/",
        "http://日本語。jp/",
        "http://１２７。０。０。１/",
        "https://a\u{200d}b.example/",
        "https://aא.example/",
        "https://مثال.إختبار/",
        "http://[1:0:0:2:0:0:3:4]/",
        "https://a:65536/",
        "https://a:000/",
        "https://a/#a b",
        "https://a/%00%2f#<>",
    ] {
        inputs.push(s.into());
    }
    let mut seed = 41_u32;
    for _ in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        inputs.push(format!(
            "https://T{}.test:{}/{}",
            seed,
            seed % 70000,
            seed % 256
        ));
    }
    inputs.sort();
    inputs.dedup();
    for s in inputs {
        println!("{}\t{}", s, normalize(&s).unwrap_or_else(|| "-".into()));
    }
}
