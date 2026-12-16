pub fn write(
    input: &[u8],
    call: fn(&[u8], &mut [u8]) -> Result<i64, cli_k::ffi::LaserError>,
) -> Vec<u8> {
    buffer(|dst| call(input,dst))
}

pub fn buffer(mut call: impl FnMut(&mut [u8]) -> Result<i64,cli_k::ffi::LaserError>) -> Vec<u8> {
    let mut bytes = vec![0; 128];
    loop {
        let n = call(&mut bytes).unwrap();
        if n == -1 {
            let limit = u32::MAX as usize;
            assert!(bytes.len() < limit, "admission output exceeds one ABI loan");
            bytes.resize(bytes.len().saturating_mul(2).min(limit), 0);
            continue;
        }
        let length = usize::try_from(n).expect("rejected admission loan");
        assert!(length <= bytes.len());
        bytes.truncate(length);
        return bytes;
    }
}

pub struct Fields<'a>(pub &'a [u8]);

impl Fields<'_> {
    pub fn read(&mut self) -> String {
        let n = u32::from_le_bytes(self.0[..4].try_into().unwrap()) as usize;
        let s = String::from_utf8(self.0[4..4+n].to_vec()).unwrap();
        self.0 = &self.0[4+n..];
        s
    }
}

impl Fields<'_> {
    pub fn word(&mut self) -> usize {
        let n = u32::from_le_bytes(self.0[..4].try_into().unwrap());
        self.0 = &self.0[4..];
        n as usize
    }
}
