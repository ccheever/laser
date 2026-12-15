fn main() {
    let mut start = None;
    let mut ranges = Vec::new();
    for n in 128..=0x110000u32 {
        let hidden = char::from_u32(n)
            .map(|c| c.escape_debug().count() != 1)
            .unwrap_or(false);
        match (start, hidden) {
            (None, true) => start = Some(n),
            (Some(a), false) => {
                ranges.push((a, n));
                start = None;
            }
            _ => {}
        }
    }
    println!("// Half-open intervals of non-ASCII values escaped in Rust Debug text.");
    print!("const KS_DEBUG_ESCAPES: Slice[u8]=b\"");
    for (lo, hi) in ranges {
        for b in lo.to_le_bytes().into_iter().chain(hi.to_le_bytes()) {
            print!("\\x{b:02x}");
        }
    }
    println!("\"");
}
