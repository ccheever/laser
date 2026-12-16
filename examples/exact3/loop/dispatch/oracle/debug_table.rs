// Offline development tool. The K constant is frozen with the pinned
// toolchain. No host calls are used for formatting or classification.
fn main() {
    let mut bytes=Vec::new();
    let mut first=None;
    for x in 0..=0x110000_u32 {
        let escape=char::from_u32(x).is_some_and(|c|format!("{:?}",c.to_string()).starts_with("\"\\u{"));
        if escape && first.is_none() { first=Some(x); }
        if !escape {
            if let Some(lo)=first.take(){
                bytes.extend(lo.to_le_bytes());
                bytes.extend(x.to_le_bytes());
            }
        }
    }
    print!("const LO_DISPATCH_DEBUG:Slice[u8]=b\"");
    for b in &bytes{
        print!("\\x{b:02x}");
    }
    println!("\"");
}
