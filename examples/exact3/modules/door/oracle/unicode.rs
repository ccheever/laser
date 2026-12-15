// Extract only Unicode printability data for the pinned Debug convention.
fn main() {
    let mut escape=false;
    print!("const MS_ESCAPE: Slice[u8]=b\"");
    for u in 128..=0x10ffff {
        let Some(c)=char::from_u32(u) else { continue };
        let next=c.escape_debug().count()>1;
        if escape!=next {
            for byte in u.to_le_bytes(){print!("\\x{byte:02x}");}
            escape=next;
        }
    }
    println!("\"");
}
