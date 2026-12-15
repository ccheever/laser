// Generate the pinned Rust Unicode debug-print transitions, never used by a K build.
fn main() {
    let mut prev = 0;
    print!("const WG_ESCAPE: Slice[u8]=b\"");
    for c in (128..=0x10ffff).filter_map(char::from_u32) {
        let class = if c.escape_debug().count() == 1 {
            0
        } else if format!("x{c}").escape_debug().count() == 2 {
            1
        } else {
            2
        };
        if class != prev {
            let [a, b, d, _] = (c as u32).to_le_bytes();
            print!("\\x{a:02x}\\x{b:02x}\\x{d:02x}\\x{class:02x}");
            prev = class;
        }
    }
    println!("\"");
}
