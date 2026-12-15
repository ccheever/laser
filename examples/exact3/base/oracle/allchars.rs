// Compare independent Rust char and str answers before compressing runs.
// Only the surrogate block (one group) is absent.
fn allchars() {
    assert_eq!(char::UNICODE_VERSION, (18, 0, 0));
    for lo in (0..0x110000).step_by(2048).filter(|&x| x!=0xd800) {
        let mut out = Vec::new();
        let mut prev = None;
        let mut head = 0;
        for x in lo..lo+2048 {
            let c = char::from_u32(x).unwrap();
            let lower = c.to_lowercase().collect::<String>();
            let upper = c.to_uppercase().collect::<String>();
            let s = c.to_string();
            assert_eq!(s.to_lowercase(),lower);
            assert_eq!(s.to_uppercase(),upper);
            let changed = lower!=s || upper!=s;
            let mask = [c.is_alphabetic(),c.is_numeric(),c.is_alphanumeric(),
                c.is_whitespace(),c.is_control(),c.is_uppercase(),c.is_lowercase(),changed]
                .iter().enumerate().fold(0u32,|m,(i,&yes)| m | (u32::from(yes)<<i));
            if prev != Some(mask) {
                head = out.len();
                out.extend([0;4]);
                prev = Some(mask);
            }
            out[head..head+4].copy_from_slice(&((mask<<24)|(x+1)).to_le_bytes());
            if changed {
                for seq in [lower,upper] {
                    out.push(seq.chars().count() as u8);
                    for ch in seq.chars() { out.extend((ch as u32).to_le_bytes()); }
                }
            }
        }
        println!("pub fn test_base_replay_{lo}() -> bool:\n\treturn base_check_chars(lo: {lo}, answers: {})",lit(&out));
    }
}
