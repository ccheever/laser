// The URL origin check reads the White_Space bit of base snapshot 005.
mod text {
    include!(env!("CT_TEXT_ABI"));
}
fn main() {
    let mut compared = 0;
    let mut spaces = 0;
    for c in char::MIN..=char::MAX {
        let expected = c.is_whitespace();
        let actual = text::ffi::base_whitespace(c as u32).unwrap();
        assert_eq!(actual, expected, "U+{:04X}", c as u32);
        compared += 1;
        spaces += u32::from(expected);
    }
    println!("{compared} {spaces}");
}
