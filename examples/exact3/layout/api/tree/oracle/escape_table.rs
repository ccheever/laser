// Run with the pinned rustc when the Unicode version changes. Only the
// non-ASCII escape property is generated. The writer owns UTF-8, numeric
// formatting, punctuation, ASCII special cases and stream boundaries.
fn main(){
    let mut previous=false;
    print!("\tlet data=b\"\\x00\\x00\\x00\\x00");
    for c in (128..=0x10ffff).filter_map(char::from_u32) {
        let escaped=c.escape_debug().count()>1;
        if escaped!=previous {
            for b in (c as u32).to_le_bytes()[..3].iter().copied().chain([escaped as u8]) {
                print!("\\x{b:02x}");
            }
            previous=escaped;
        }
    }
    println!("\"");
}
