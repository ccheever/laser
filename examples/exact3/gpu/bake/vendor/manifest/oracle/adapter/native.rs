pub(crate) mod k {
    include!(concat!(env!("S"), "/abi/gm.rs"));
}
#[link(name = "gm", kind = "static")]
unsafe extern "C" {}

// No input-dependent work here beyond packing and borrowing Rust values.
pub fn run(op: u32, cfg: u32, s: &[u8]) -> Result<Vec<u8>, String> {
    const MAX: usize = u32::MAX as usize - 1;
    if s.len() > MAX {
        return Err("manifest input exceeds portable slice limit".into());
    }
    let mut dst = vec![0u8; (s.len() + 512).min(MAX)];
    loop {
        let ret = k::gm_call(op, cfg, s, &mut dst).map_err(|e| format!("K call failed: {e:?}"))?;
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
            2 if dst.len() < MAX => dst.resize((dst.len() * 2).min(MAX), 0),
            2 => return Err("manifest output exceeds portable slice limit".into()),
            _ => panic!("invalid K status"),
        }
    }
}
