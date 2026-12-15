// Offline data extraction only. Each transition packs a scalar and its new
// class. Use the same Unicode version as the pinned reference toolchain.
fn main() {
    let mut last = 0;
    let mut ranges: Vec<u32> = Vec::new();
    for n in 128..=0x10ffff {
        let class = match char::from_u32(n) {
            Some(c) if c.is_alphabetic() => 2,
            Some(c) if c.is_numeric() => 1,
            _ => 0,
        };
        if last != class {
            ranges.push(n * 4 + class);
            last = class;
        }
    }
    println!(
        "// Unicode {:?}. Regenerate with oracle/unicode.rs.",
        char::UNICODE_VERSION
    );
    println!(
        "const JA_CLASSES: Slice[u8]=b\"{}\"",
        ranges
            .iter()
            .flat_map(|n| n.to_le_bytes())
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>()
    );
}
