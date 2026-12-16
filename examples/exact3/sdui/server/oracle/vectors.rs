include!("url.rs");
fn lit(s: &str) -> String {
    bytes(s.as_bytes())
}
fn bytes(s: &[u8]) -> String {
    format!(
        "b\"{}\"",
        s.iter()
            .map(|b| match b {
                32..=126 if *b != 34 && *b != 92 => (*b as char).to_string(),
                _ => format!("\\x{b:02x}"),
            })
            .collect::<String>()
    )
}
fn test(name: &str, i: usize, expr: String) {
    println!("pub fn test_ss_{name}_{i}() -> bool:\n\treturn {expr}");
}
fn urls() {
    let mut cases = first_party();
    assert_eq!(cases.len(), 14);
    for a in [
        "",
        "ftp",
        "ws://",
        "WS://localhost",
        "https://x:+0",
        "https://x:65536",
        "https://x:65535",
        "http://127.0.01.1",
        "http://127.0.0.255",
        "http://127.0.0.256",
        "ws://[0:0:0:0:0:0:0:1]",
        "ws://[0::0001]",
        "ws://[::0.0.0.1]",
        "ws://[:::1]",
        "ws://[::]",
        "ws://[1::1]",
        "ws://[::1]:",
        "ws://[::1]x",
        "https://[]",
        "https://[xyz]",
        "https://é/?あ",
        "https://a\u{2000}b",
        "ws://LocalHost#x",
        "https://x:00",
        "https://x:+",
        "https://a]b",
        "https://x:9:0",
    ] {
        cases.push((a, true))
    }
    let mut seed = 0x12d7u32;
    let mut generated = vec![];
    for _ in 0..48 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        generated.push(format!(
            "http://127.{}.{}.{}:{}",
            seed & 255,
            (seed >> 8) & 255,
            (seed >> 16) % 280,
            seed % 70000
        ))
    }
    cases.extend(generated.iter().map(|s| (s.as_str(), true)));
    cases.extend([
        ("http://[::0:0:0:0:0:0:1]/", true),
        ("http://[::0:0:0:0:0:0:0:1]/", true),
        ("http://[0:0:0:0:0:0:0:1]/", true),
    ]);
    for url in [
        "http://[::001]/",
        "http://[::0001]/",
        "http://[::00001]/",
        "http://[0::00001]:15475#f",
        "ws://[0::00001]:58854#f",
        "https://user@h/",
        "https://userh/",
        "https://[::00001]/",
        "ws://[0000:0000:0000:0000:0000:0000:0000:0001]/",
        "http://[00000:0000:0000:0000:0000:0000:0000:0001]/",
        "http://127.0.0.1.5/",
        "http://127.0.0.1/",
    ] {
        cases.extend([(url, false), (url, true)]);
    }
    for (i, (url, dev)) in cases.into_iter().enumerate() {
        test(
            "url",
            i,
            format!(
                "ss_check_url(url: {}, dev: {dev}, code: {}, message: {})",
                lit(url),
                original(url, dev),
                lit(validate_first_party_url(url, dev).err().unwrap_or_default())
            ),
        )
    }
}
include!("diagram.rs");
include!("diagnostics.rs");
include!("math.rs");
include!("state.rs");
include!("formula.rs");
include!("lines.rs");
include!("widgets.rs");
include!("example.rs");
include!("manifest.rs");
include!("lower.rs");
include!("contract.rs");
include!("screens.rs");
include!("legacy.rs");
fn main() {
    urls();
    diagrams();
    diag();
    math();
    state_cases();
    legacy_overrides();
    formula_cases();
    lines();
    syntax_cases();
    documents();
    demo_payloads();
    batches();
    manifests();
    lower::cases();
    plans();
    demo_cases();
    legacy_cases();
    example::cases();
}
