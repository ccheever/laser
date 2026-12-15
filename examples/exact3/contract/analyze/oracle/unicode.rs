// The first character of a string as rendered by Debug escapes an
// extending grapheme. A string escapes double quotes, not single quotes.
use std::io::{self,Write};
fn main() {
    let mut out=io::BufWriter::new(io::stdout().lock());
    for n in 0..=0x10ffff {
        let byte=char::from_u32(n).map_or(0,|ch|{
            let needs_escape=n>=128 && ch.escape_debug().next()==Some('\\');
            (needs_escape as u8) | (u8::from(ch.is_alphabetic())<<1)
        });
        out.write_all(&[byte]).unwrap();
    }
}
