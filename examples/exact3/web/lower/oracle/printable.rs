// Extract the toolchain's Unicode character property. The separate
// writer fixtures compare strings and structured debug output.
fn main() {
    let mut last=false;
    for u in 128..=0x10ffff {
        let Some(c)=char::from_u32(u) else {continue};
        let escaped=c.escape_debug().count()!=1;
        let s=c.to_string();
        assert_eq!(format!("{s:?}").starts_with("\"\\"),escaped,"{u:x}");
        assert_eq!(format!("{:?}",format!("a{s}")).starts_with("\"a\\"),escaped);
        if escaped!=last {
            for b in u.to_le_bytes() {print!("\\x{b:02x}")}
            last=escaped;
        }
    }
}
