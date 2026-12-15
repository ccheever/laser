include!("svg.rs");

fn main() {
    let mut count = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let x = u32::from(c);
        assert_eq!(ffi::base_alphanumeric(x).unwrap(), c.is_alphanumeric(), "{x:#x}");
        assert_eq!(ffi::base_whitespace(x).unwrap(), c.is_whitespace(), "{x:#x}");
        count += 1;
    }
    println!("{count}");
}
