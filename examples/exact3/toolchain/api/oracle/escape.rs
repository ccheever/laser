// Unicode data used by Rust Debug. Emit only the changes of classification.
fn main() {
    let mut previous=false;
    for cp in 128..=0x10ffff {
        if let Some(ch)=char::from_u32(cp) {
            let escape=ch.escape_debug().count()>1;
            if escape!=previous {
                print!("\\x{:02x}\\x{:02x}\\x{:02x}\\x00",cp&255,(cp>>8)&255,cp>>16);
                previous=escape;
            }
        }
    }
}
