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
        println!("{}\t{}", s, normalize(&s).unwrap_or_default());
    }
}
