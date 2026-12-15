mod k { include!(env!("BINDINGS")); }

pub fn wire(flags: u32, src: &str) -> Result<String,String> {
    let mut bytes = vec![0; src.len()+512];
    let mut n = k::web_number_rows(flags,src.as_bytes(),false,&mut bytes).unwrap();
    let failed = n == -4;
    if failed {
        n = k::web_number_rows(flags,src.as_bytes(),true,&mut bytes).unwrap();
    }
    bytes.truncate(usize::try_from(n).unwrap());
    let text = String::from_utf8(bytes).unwrap();
    if failed { Err(text) } else { Ok(text) }
}
