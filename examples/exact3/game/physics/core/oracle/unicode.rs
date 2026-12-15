// The manifest includes the base text module. Check its full scalar domain.
include!(concat!(env!("S"), "/textabi/text.rs"));
fn main() {
    let mut count = 0;
    let mut wrong = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        for upper in [false, true] {
            let expected: String = if upper {
                c.to_uppercase().collect()
            } else {
                c.to_lowercase().collect()
            };
            let mut buf = [0; 12];
            let n = base_case(c.encode_utf8(&mut [0; 4]).as_bytes(), upper, &mut buf).unwrap();
            if n != expected.len() as i64 || buf[..n as usize] != *expected.as_bytes() {
                if wrong < 4 {
                    eprintln!(
                        "U+{:04X} upper={upper} wanted {expected:?}, got {buf:?}",
                        c as u32
                    );
                }
                wrong += 1;
            }
            count += 1;
        }
    }
    assert_eq!(wrong, 0);
    println!("{count}");
}
