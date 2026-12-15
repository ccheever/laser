include!("original.rs");

fn main() {
    let mut seed = 758465u32;
    let values = [
        "",
        "Lake",
        "City",
        "Collections",
        "Trip",
        "Save",
        "heart",
        "Page",
        "\0:\n",
        "é\u{301}海",
        "123456789",
        "1234567890",
        "🦎",
    ];
    for i in 0..32 {
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            values[seed as usize % values.len()]
        };
        let (a, b, c) = if i == 0 {
            ("", "", "")
        } else {
            (next(), next(), next())
        };
        let s = encode_chrome_spec(a, b, c);
        assert_eq!(s, encode_tab_spec(a, b, c));
        for text in [a, b, c, &s] {
            for byte in text.bytes() {
                print!("{byte:02x}");
            }
            print!(" ");
        }
        println!();
    }
}
