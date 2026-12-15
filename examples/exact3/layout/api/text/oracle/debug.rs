// Reproduce the pinned Rust Debug visibility transitions. This tool is
// independent of the K build. The checked-in table is a data dependency.
fn main() {
    let mut previous = false;
    let mut bytes = String::new();
    for x in 0..=0x10ffff {
        let Some(c) = char::from_u32(x) else { continue };
        let mut buf = [0; 4];
        let s = c.encode_utf8(&mut buf);
        let visible = format!("{s:?}") == format!("\"{s}\"");
        if visible != previous {
            for b in x.to_le_bytes() {
                bytes.push_str(&format!("\\x{b:02x}"));
            }
            previous = visible;
        }
    }
    println!("// Scalar transitions for str Debug from oracle/debug.rs (rustc 1.100.1).");
    println!("const LA_TEXT_VISIBLE: Slice[u8]=b\"{bytes}\"");
}
