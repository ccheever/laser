impl Default for Digest {
    fn default() -> Self {
        let mut d=Self(0,0);
        crate::dt_ffi::dt_digest_init(&mut d.0,&mut d.1).unwrap();
        d
    }
}
impl Digest {
    fn add(&mut self,bytes:&[u8]) {
        crate::dt_ffi::dt_digest_add(&mut self.0,&mut self.1,bytes).unwrap();
    }
    fn hex(self)->String {
        let mut dst=[0;32];
        let n=crate::dt_ffi::dt_digest_hex(self.0,self.1,&mut dst).unwrap();
        String::from_utf8(dst[..n as usize].to_vec()).unwrap()
    }
}
