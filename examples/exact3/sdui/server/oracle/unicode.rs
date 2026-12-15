include!(env!("BINDINGS"));
fn main() {
    let mut seen = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        assert_eq!(ffi::base_whitespace(c as u32).unwrap(), c.is_whitespace(), "U+{:04X}", c as u32);
        seen += 1;
    }
    println!("{seen}");
}
