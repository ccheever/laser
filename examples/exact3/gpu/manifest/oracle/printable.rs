fn main() {
    let mut last = false;
    let mut start = 0u32;
    for i in 0..=0x110000 {
        let escape =
            char::from_u32(i).is_some_and(|c| format!("{:?}", c.to_string()).starts_with("\"\\u{"));
        if escape != last {
            if last {
                for b in start.to_le_bytes().into_iter().chain((i - 1).to_le_bytes()) {
                    print!("\\x{b:02x}");
                }
            }
            start = i;
            last = escape;
        }
    }
}
