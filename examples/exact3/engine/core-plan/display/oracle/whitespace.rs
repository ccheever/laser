// The offset proof uses base_whitespace for both edges of a string.
mod k {
    include!(concat!(env!("DISPLAY_ABI"), "/display.rs"));
}

fn main() {
    let mut checked = 0;
    for c in char::MIN..=char::MAX {
        let value = c as u32;
        assert_eq!(
            k::base_whitespace(value).unwrap(),
            c.is_whitespace(),
            "U+{value:04X}"
        );
        checked += 1;
    }
    assert_eq!(checked, 0x110000 - 0x800);
    println!("{checked}/{checked} passed");
}
