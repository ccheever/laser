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

pub use k::{web_lower_definitions,web_dataset_definitions,web_dataset_text,web_expr_arity,web_expr_conditional,web_expr_disposition,
    web_expr_finite_helper,web_expr_page,web_expr_primitive,web_expr_print,web_expr_script};

pub fn write(f: impl Fn(&mut [u8]) -> i64) -> Option<String> {
    let mut buf=vec![0;128];
    loop {
        let n=f(&mut buf);
        match n {
            -1=>buf.resize(buf.len().checked_mul(2).unwrap(),0),
            -4=>return None,
            _=>{
                buf.truncate(usize::try_from(n).unwrap());
                return Some(String::from_utf8(buf).unwrap());
            }
        }
    }
}
