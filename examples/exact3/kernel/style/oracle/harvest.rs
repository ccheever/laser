// Link only the unmodified reference. Each hex line is one little-endian case.
use exact_kernel_style::position_try::BlockTactic;

fn emit(group: &str, data: &[u8]) {
    print!("{group} ");
    for b in data {
        print!("{b:02x}");
    }
    println!();
}

fn tactic(input: [u8; 4]) {
    let mut data = input.to_vec();
    let result = BlockTactic::from_sides(input).map_or(u32::MAX, |v| u32::from_le_bytes(v.sides()));
    data.extend(result.to_le_bytes());
    emit("tactic", &data);
}

fn main() {
    fallback_cases();
    tactic(BlockTactic::default().sides());
    for i in 0u32..625 {
        tactic([1, 5, 25, 125].map(|d| ((i / d) % 5) as u8));
    }
    let mut seed = 0xc0de_491du32;
    for _ in 0..64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        tactic(seed.to_le_bytes());
    }
}

fn try_list(css: &str) {
    use exact_kernel_style::position_try::PositionTryFallbacks;
    let expected = PositionTryFallbacks::parse(css).map(|v| v.css());
    let mut data = (css.len() as u32).to_le_bytes().to_vec();
    data.extend((expected.as_ref().map_or(0, String::len) as u32).to_le_bytes());
    data.extend(css.as_bytes());
    data.extend(expected.unwrap_or_default().as_bytes());
    emit("attempts", &data);
}

// Both authored and canonical literals are parser inputs in the round-trip tests.
fn literals(source: &str, sink: fn(&str)) {
    for text in source.split('"').skip(1).step_by(2) {
        if !text.contains('{') {
            sink(text);
        }
    }
}

fn fallback_cases() {
    let source = include_str!("../src/position_try.rs");
    literals(source.split_once("#[cfg(test)]").unwrap().1, try_list);
    for extra in ["\u{1680}nOnE\u{3000}", "\u{85}none\u{a0}", "\u{2003}none\u{202f}",
                  "\u{205f}none\u{2028}", "\x0bnone", "flip-block\x0b", ",", ",flip-start",
                  "flip-inline,,flip-block", "flip-block\x0cflip-start", "界", "flip-start\0"] {
        try_list(extra);
    }
    let mut state = 0xfda1_1050u32;
    for _ in 0..96 {
        let mut text = String::new();
        for i in 0..=state%8 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            if i > 0 {
                text.push_str([" ", ", ", "\t", ","][(state >> 16) as usize % 4]);
            }
            text.push_str(["FLIP-BLOCK", "flip-start", "flip-inline"][(state >> 8) as usize % 3]);
        }
        try_list(&text);
    }
}
