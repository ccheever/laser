// Private helpers are compiled verbatim from the supplied Rust tree.
include!(env!("REFERENCE"));

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

fn emit(source: &str, input: &str) {
    let mut links = Vec::new();
    record_region_link(&mut links, input);
    assert!(links.len() <= 1);
    println!("{source}\t{}\t{}\t{}", hex(input), hex(&escape(input)), hex(&links.concat()));
}

fn main() {
    for line in include_str!(concat!(env!("RUST_TREE"), "/web/tests/root-head.contract")).lines() {
        if let Some((_, s)) = line.split_once("head title=\"") {
            emit("root-head", s.split('"').next().unwrap());
        }
    }
    for (file, content) in [
        ("root-full", include_str!(concat!(env!("RUST_TREE"), "/web/tests/root-full.rs"))),
        ("journey", include_str!(concat!(env!("RUST_TREE"), "/web/tests/root-journey/mod.rs"))),
        ("scope", include_str!(concat!(env!("RUST_TREE"), "/web/tests/scope_publications.rs"))),
    ] {
        for pair in content.split('"').skip(1).step_by(2) {
            if pair.starts_with('/') && !pair.contains('\n') {
                emit(file, pair);
            }
        }
    }
    for s in ["", "&", "<", ">", "\"", "'", "A&<'\">", "é🦀\0\n", "/","//", "/#", "//x#y",
              "x/", "#/", "/x#y#z", "/x?x=3&y=1#片", "https://site/", "/&", "&#39;"] {
        emit("boundary", s);
    }
    let alphabet = ['/', '#', ' ', '한', '>', '<', '?', '&', '\'', '"', '0', '🦀'];
    let mut seed = 77u32;
    for i in 1..33 {
        let mut s = String::new();
        for _ in 0..i {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(alphabet[(seed >> 16) as usize % alphabet.len()]);
        }
        emit("seed77", &s);
    }
    println!("reset\t\t{}\t", hex(RESET));
}
