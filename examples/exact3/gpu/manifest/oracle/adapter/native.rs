mod k {
    include!(concat!(env!("S"), "/abi/gm.rs"));
}
#[link(name = "gm", kind = "static")]
unsafe extern "C" {}

// No input-dependent work here beyond packing and borrowing Rust values.
pub fn run(op: u32, cfg: u32, s: &[u8]) -> Result<Vec<u8>, String> {
    let mut dst = vec![0u8; s.len() + 512];
    loop {
        let ret = k::gm_call(op, cfg, s, &mut dst).expect("K call trapped");
        let n = ret as u32 as usize;
        match ret >> 32 {
            0 => {
                dst.truncate(n);
                return Ok(dst);
            }
            1 => {
                dst.truncate(n);
                return Err(String::from_utf8(dst).unwrap());
            }
            2 => dst.resize(dst.len().checked_mul(2).unwrap(), 0),
            _ => panic!("invalid K status"),
        }
    }
}
