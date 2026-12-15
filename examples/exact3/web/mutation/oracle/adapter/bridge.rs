include!(env!("BINDINGS"));

pub fn checked(n: i64) -> Result<usize, String> {
    if n >= 0 {
        return Ok(n as usize);
    }
    let mut bytes = vec![0; 512];
    let len = usize::try_from(web_mutation_error(n, &mut bytes).unwrap())
        .unwrap_or_else(|_| panic!("invalid mutation ABI status {n}"));
    bytes.truncate(len);
    Err(String::from_utf8(bytes).unwrap())
}

pub fn write(size: usize, mut call: impl FnMut(&mut [u8]) -> Result<i64,LaserError>)
    -> Result<String,String>
{
    let mut bytes=vec![0; size.max(32)];
    loop {
        let n=call(&mut bytes).unwrap();
        if n != -1 {
            let len=checked(n)?;
            assert!(len<=bytes.len());
            bytes.truncate(len);
            return Ok(String::from_utf8(bytes).unwrap());
        }
        assert!(bytes.len()<u32::MAX as usize);
        bytes.resize(bytes.len().saturating_mul(2).min(u32::MAX as usize),0);
    }
}
