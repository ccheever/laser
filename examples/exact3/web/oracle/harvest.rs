use exact_static_web::route_embed::{self, EmbedBuild, HistoryMode};
use std::fmt::Write;

fn hex(bytes: &[u8]) -> String {
    let mut s = String::new();
    for byte in bytes {
        write!(s, "{byte:02x}").unwrap();
    }
    s
}

fn vector(op: &str, a: &str, s: &str, answer: String) {
    println!(
        "{op}\t{a}\t{}\t{}",
        hex(s.as_bytes()),
        hex(answer.as_bytes())
    );
}

fn styles(hash: &str, s: &str) {
    vector("shadow", "", s, route_embed::shadow_css(s));
    vector(
        "light",
        &hex(hash.as_bytes()),
        s,
        route_embed::light_scope_css(hash, s),
    );
}

fn script(mode: HistoryMode, url: &str) {
    vector(
        "history",
        &(mode as u32).to_string(),
        url,
        route_embed::embed_adapter(mode, url),
    );
}

fn decode(text: &str) -> String {
    String::from_utf8(
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
            .collect(),
    )
    .unwrap()
}

fn main() {
    // All direct calls in the two suites use literal UTF-8. Fail if that changes.
    for file in [
        include_str!(concat!(
            env!("RUST_TREE"),
            "/web/tests/multi_window_1212.rs"
        )),
        include_str!(concat!(
            env!("RUST_TREE"),
            "/web/tests/route_conformance.rs"
        )),
    ] {
        for tail in file.split("shadow_css(").skip(1) {
            let raw = tail.strip_prefix('"').unwrap().split_once("\")").unwrap().0;
            styles("fixture", raw);
        }
        let mut count = 0;
        for tail in file.split("embed_adapter(").skip(1) {
            let (mode, rest) = tail.split_once(", \"").unwrap();
            let url = rest.split_once("\")").unwrap().0;
            script(
                match mode.rsplit("::").next().unwrap() {
                    "Document" => HistoryMode::Document,
                    "Memory" => HistoryMode::Memory,
                    "Hash" => HistoryMode::Hash,
                    _ => panic!("unhandled mode: {mode}"),
                },
                url,
            );
            count += 1;
        }
        assert!(count > 0);
    }
    // Distinct hash and root stylesheet pairs passed through build_embed in
    // the original tests. Recompute both answers from the stock Rust crate.
    for row in include_str!("indirect.tsv").lines() {
        let (hash, css) = row.split_once('\t').unwrap();
        styles(&decode(hash), &decode(css));
    }
    let defaults = EmbedBuild::default();
    vector(
        "defaults",
        "",
        "",
        String::from_utf8(vec![
            HistoryMode::default() as u8,
            defaults.history as u8,
            defaults.custom_element.is_some() as u8,
        ])
        .unwrap(),
    );
    for css in [
        "",
        "a",
        "html,bod",
        "html,body",
        ":roo",
        ":root",
        "@media (min-width",
        "@media (min-width:",
        "@media (min-widthhtml,body",
        "@media (min-width:root",
        ":root:roothtml,body",
        "🪴{é:値}\0",
        "@media (min-widthx",
        "HTML,BODY",
        "@media (min-widthhtml,bod",
        "@media (min-widthhtml,bodz",
        "xroot",
        "html,bodx",
    ] {
        styles("", css);
    }
    let mut state = 0x1212_u32;
    for _ in 0..16 {
        let mut css = String::new();
        for _ in 0..6 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            css.push_str(
                [
                    "@media (min-width",
                    ":",
                    ":root",
                    "html,body",
                    "é",
                    "x",
                    ";",
                    "",
                ][(state >> 29) as usize],
            );
        }
        styles("α\"😀", &css);
    }
    let controls = (0..=31).map(char::from).collect::<String>();
    for url in [
        "",
        "/",
        "/你好/🪴?q=\\\"#x",
        &controls,
        "\u{2028}</script>\u{2029}",
    ] {
        for mode in [
            HistoryMode::Document,
            HistoryMode::Memory,
            HistoryMode::Hash,
        ] {
            script(mode, url);
        }
    }
}
