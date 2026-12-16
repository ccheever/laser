// Generate only the scalar class transitions. Punctuation, short escapes,
// hex digits and the LocalServerError variants are rendered by K.
#[cfg(verify)]
mod k {
    include!(env!("K_BINDINGS"));
}
fn main() {
    let mut table=String::from("const LS_UNICODE_ESCAPES: Slice[u8]=b\"");
    let mut escaped=false;
    let mut count=0usize;
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        let mut buf=[0;4];
        let s=ch.encode_utf8(&mut buf);
        let expected=format!("{s:?}");
        let class=expected.starts_with("\"\\u{");
        if class != escaped || ch=='\0' {
            for b in &(ch as u32).to_le_bytes()[..3] {
                table.push_str(&format!("\\x{b:02x}"));
            }
            escaped=class;
        }
        #[cfg(verify)] {
            let mut dst=[0;32];
            let end=k::ls_debug(0,s.as_bytes(),true,true,&mut dst).unwrap();
            assert_eq!(&dst[..end as usize],expected.as_bytes(),"{ch:?}");
        }
        count+=1;
    }
    table.push('"');
    println!("{table}");
    println!("{count}");
}
