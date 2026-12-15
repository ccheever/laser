use stock::{parse::EASING_FUNCTIONS, word::*};

fn index<T>(table: &[T], matches: impl Fn(&T) -> bool) -> u32 {
    table
        .iter()
        .position(matches)
        .map_or(u32::MAX, |i| i as u32)
}

fn emit(s: &str) {
    let n = number(s);
    let seconds = time(s);
    let kw = keyword(s, &EASING_KEYWORDS);
    let call = easing_call(s);
    let mut data = Vec::new();
    for x in [
        is_number(s),
        n.is_some(),
        seconds.is_some(),
        time_like(s),
        is_easing(s),
    ] {
        data.push(x as u8);
    }
    for x in [n, seconds] {
        data.extend(x.unwrap_or(0.0).to_bits().to_le_bytes());
    }
    data.extend(index(&EASING_KEYWORDS, |&k| Some(k) == kw).to_le_bytes());
    data.extend(index(EASING_FUNCTIONS, |&(k, _)| Some(k) == call).to_le_bytes());
    for unit in ["ms", "s", "µ", ""] {
        data.extend(
            strip_unit(s, unit)
                .map_or(-1, |v| v.len() as i64)
                .to_le_bytes(),
        );
    }
    data.extend((s.len() as u32).to_le_bytes());
    data.extend(s.as_bytes());
    for x in data {
        print!("{x:02x}");
    }
    println!();
}

fn main() {
    let src = include_str!("stock/motion/src/word.rs");
    let tests = src.split_once("#[cfg(test)]").unwrap().1;
    // Every string literal in the pinned tests is unescaped.
    assert!(!tests.contains('\\'));
    for s in tests.split('"').skip(1).step_by(2) {
        emit(s);
    }
    for word in EASING_KEYWORDS {
        emit(word);
        emit(&word.to_ascii_uppercase());
    }
    for (name, _) in EASING_FUNCTIONS {
        emit(&format!("{name}(a)"));
    }
    for s in [
        "", "µ", "1µ", "éS", "a\0b", "-.0", "+.", "1e500", "1e500MS", "-.8e-320", "5e-324",
        "-.1.2s", "s(", "1e+8", "1.0", "1E-300s",
    ] {
        emit(s);
    }
    let mut seed = 1871u32;
    for i in 0..64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let unit = ["", "s", "MS", ".ms"][i % 4];
        emit(&format!("{}.{}e-{}{unit}", seed as i32, i, seed % 22));
    }
}
