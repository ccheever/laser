use exact_static_web::route_embed;
use std::fmt::Write;

fn hex(bytes: &[u8]) -> String {
    let mut s = String::new();
    for byte in bytes {
        write!(s, "{byte:02x}").unwrap();
    }
    s
}

fn shadow(s: &str) {
    let result = route_embed::shadow_css(s);
    println!(
        "shadow\t\t{}\t{}",
        hex(s.as_bytes()),
        hex(result.as_bytes())
    );
}

fn main() {
    let cases = include_str!(concat!(
        env!("RUST_TREE"),
        "/web/tests/multi_window_1212.rs"
    ));
    let mut found = 0;
    for (_, tail) in cases
        .match_indices("shadow_css(\"")
        .map(|(i, m)| (i, &cases[i + m.len()..]))
    {
        shadow(tail.split_once("\")").unwrap().0);
        found += 1;
    }
    assert!(found > 0);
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
    ] {
        shadow(css);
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
        shadow(&css);
    }
}
