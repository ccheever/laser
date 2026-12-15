// Extract printable/non-printable transitions from the reference toolchain.
// This table is data only. K chooses and emits the escape form.
fn main() {
    let mut last=false;
    print!("const TYPESET_ESCAPES: Slice[u8]=b\"");
    for n in 0..=0x10ffffu32 {
        let Some(c)=char::from_u32(n) else { continue };
        let escaped=c.escape_debug().count()>1 && c!='"';
        if escaped!=last {
            for b in n.to_le_bytes(){print!("\\x{b:02x}");}
            last=escaped;
        }
    }
    println!("\"");
}
