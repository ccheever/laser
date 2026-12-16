// The command needs only admission or the full refusal, not StyleId.
fn main() {
    if let Some(count) = std::env::args().nth(1) {
        return generated(count.parse().unwrap());
    }
    for name in [
        "text_color",
        "row_gap",
        "opacity",
        "testId",
        "test-id",
        "TEST_ID",
        "text-color",
        "TextColor",
        "row_ga",
        "",
        "π",
        "padding",
        "gap",
        "color",
        "font_size",
        "bad",
    ] {
        let error = exact_style::style_property(name).err().unwrap_or_default();
        let mut dst = vec![0; error.len()];
        for room in 0..error.len() {
            assert_eq!(
                ffi::ses_inspect_property(name.as_bytes(), &mut dst[..room]).unwrap(),
                -1,
                "{name} capacity {room}"
            );
        }
        let n = ffi::ses_inspect_property(name.as_bytes(), &mut dst).unwrap();
        assert_eq!(n, error.len() as i64);
        assert_eq!(dst, error.as_bytes());
        println!("{}", serde_json::json!([name, error]));
    }
}

include!("inspect.rs");

fn generated(count: usize) {
    let parts = [
        "π", "", "x", "top", "\0", "\r\n", "_", " ", "7", "a", "text", "color", "gap", "-",
    ];
    let mut x = 0x43bfa452u32;
    let mut seen = 0;
    let mut dst = [0; 1024];
    for i in 0..count {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        let mut word = String::new();
        if i % 97 == 0 {
            for j in 0..(x % 9) {
                word.push_str(parts[(x.rotate_right(4 * j) as usize) % parts.len()]);
            }
        } else if x & 1 == 0 {
            for (j, c) in "testId".chars().enumerate() {
                if x & (2 << j) != 0 {
                    word.push(if x & (256 << j) != 0 { '-' } else { '_' });
                }
                word.push(if x & (65536 << j) != 0 {
                    c.to_ascii_uppercase()
                } else {
                    c.to_ascii_lowercase()
                });
            }
        } else {
            word.push_str(
                [
                    "row_gap",
                    "text_color",
                    "opacity",
                    "font_size",
                    "x",
                    "y",
                    "r",
                    "top",
                ][x as usize >> 8 & 7],
            );
        }
        let error = exact_style::style_property(&word).err().unwrap_or_default();
        let n = ffi::ses_inspect_property(word.as_bytes(), &mut dst).unwrap();
        assert!(
            n >= 0 && &dst[..n as usize] == error.as_bytes(),
            "case {i} {word:?} expected {error:?} got {n}"
        );
        seen += 1;
    }
    println!("{seen}");
}
