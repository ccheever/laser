pub struct Reader<'a>(pub &'a [u8]);
impl<'a> Reader<'a> {
    pub fn result(b:&'a [u8])->Result<Self,Value>{
        match b[0] {
            0=>Ok(Self(&b[1..])),
            1=>Err(serde_json::json!({"message":std::str::from_utf8(&b[1..]).unwrap()})),
            _=>panic!("invalid K response"),
        }
    }
    pub fn take(&mut self,n:usize)->&'a [u8] {
        let (a,b)=self.0.split_at(n);
        self.0=b;
        a
    }
    pub fn byte(&mut self)->u8{self.take(1)[0]}
    pub fn word(&mut self)->u32{u32::from_le_bytes(self.take(4).try_into().unwrap())}
    pub fn opt(&mut self)->Option<String>{
        let n=self.word();
        (n!=u32::MAX).then(||String::from_utf8(self.take(n as usize).to_vec()).unwrap())
    }
    pub fn string(&mut self)->String{self.opt().unwrap()}
    pub fn pairs(&mut self)->Vec<(String,String)>{(0..self.word()).map(|_|(self.string(),self.string())).collect()}
    pub fn strings(&mut self)->Vec<String>{(0..self.word()).map(|_|self.string()).collect()}
}
pub fn write<E:std::fmt::Debug>(hint:usize,mut f:impl FnMut(&mut [u8])->Result<i64,E>)->Vec<u8>{
    let mut dst=vec![0;hint+64];
    loop {
        let len=f(&mut dst).unwrap();
        if len == -1 { dst.resize(dst.len().checked_mul(2).unwrap(),0);continue; }
        dst.truncate(len.try_into().unwrap());
        return dst
    }
}
