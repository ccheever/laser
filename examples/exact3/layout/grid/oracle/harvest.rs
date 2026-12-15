use exact_layout_grid::is_grid_line_name;

fn hex(s: &str) -> String {
    s.bytes().map(|x| format!("{x:02x}")).collect()
}

fn main() {
    fixtures();
    seeded();
    let named = include_str!(concat!(env!("GRID_REF"), "/src/named_lines.rs"));
    let repeats = include_str!(concat!(
        env!("GRID_REF"),
        "/tests/grid_solver/repeated_lines.rs"
    ));
    let mut words = std::collections::BTreeSet::new();
    for fixture in [named.split("#[cfg(test)]").nth(1).unwrap(), repeats] {
        for token in fixture.split('"').skip(1).step_by(2) {
            for chunk in token.split(['[', ']', '(', ')', ',']) {
                words.extend(chunk.split_ascii_whitespace().map(str::to_owned));
            }
        }
    }
    for s in [
        "",
        "é",
        "-",
        "--",
        "_",
        "0",
        "-1",
        "-_1",
        "inHErit",
        "AUTO",
        "Span",
        "unset",
        "revert",
        "DEFAULT",
        "initial",
        "revert-layer",
        "a\0",
        "x-y",
        "a_b",
    ] {
        words.insert(s.to_owned());
    }
    let mut seed = 0x71c91u32;
    for n in 1..=48 {
        let mut s = String::new();
        for _ in 0..n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let bytes = b"XYzaQ123_--!";
            s.push(bytes[(seed >> 16) as usize % bytes.len()] as char);
        }
        words.insert(s);
    }
    for w in words {
        println!("valid\t{}\t{}", hex(&w), is_grid_line_name(&w));
    }
}

include!("trace.rs");
