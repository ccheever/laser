use crate::timer_k::LaserError;
pub fn output(mut call:impl FnMut(&mut [u8],&mut [u8])->Result<i64,LaserError>) -> Result<String,String> {
    let mut dst=vec![0;256];
    let mut status=[0];
    loop {
        match call(&mut dst,&mut status).expect("timer trap") {
            -1 if dst.len()==u32::MAX as usize=>return Err("timer output exceeds the ABI capacity".into()),
            -1=>dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0),
            n if n>=0=>{
                dst.truncate(n.try_into().unwrap());
                let text=String::from_utf8(dst).unwrap();
                return match status[0] {0=>Ok(text),5=>Err(text),_=>panic!("unknown timer result")};
            }
            n=>panic!("invalid timer arguments {n}"),
        }
    }
}
