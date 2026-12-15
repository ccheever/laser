use contract_syntax::grammar_table as gt;
mod k {
    include!(concat!(env!("K_ABI"), "/syntax.rs"));
}

fn units() {
    let mut cases: Vec<String> = gt::KNOWN_UNITS.iter().map(|s| s.to_string()).collect();
    for word in ["", "c", "x", "%", "px-", "Px", "🙂", "\0", "ms\0", "s "] {
        cases.push(word.to_string());
    }
    let mut state = 0x1223u32;
    for _ in 0..1000 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push((0..state % 6).map(|i| (b'a' + ((state >> (i * 4)) % 26) as u8) as char).collect());
    }
    for word in &cases {
        let expected = gt::known_unit_static(word)
            .map(|w| gt::KNOWN_UNITS.iter().position(|u| *u == w).unwrap() as u32)
            .unwrap_or(u32::MAX);
        assert_eq!(k::cs_known_unit_static(word.as_bytes()).unwrap(), expected, "{word:?}");
    }
    println!("{} matched unit queries", cases.len());
}

fn main() {
    units();
}
