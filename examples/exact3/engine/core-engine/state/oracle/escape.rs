// Classify the Debug form of every scalar, including grapheme extenders.
#[cfg(compare)]
include!("state_k.rs");

fn main() {
    let mut prev = false;
    #[cfg(not(compare))]
    print!("const CE_STATE_ESCAPES: Slice[u8]=b\"");
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let s = c.to_string();
        let escaped = format!("{s:?}").starts_with("\"\\u{");
        #[cfg(compare)]
        assert_eq!(ce_state_escape(c as u32).unwrap(), escaped, "{c:?}");
        if escaped != prev {
            #[cfg(not(compare))]
            for byte in &(c as u32).to_le_bytes()[..3] {
                print!("\\x{byte:02x}");
            }
            prev = escaped;
        }
    }
    #[cfg(not(compare))]
    println!("\"");
}
