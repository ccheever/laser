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
pub fn try_write<E:std::fmt::Debug>(hint:usize,mut f:impl FnMut(&mut [u8])->Result<i64,E>)->Result<Vec<u8>,String>{
    let mut dst=Vec::new();
    let limit=u32::MAX as usize;
    if hint>limit {return Err("input exceeds the K byte range".into())}
    let mut size=hint.saturating_add(64).min(limit);
    loop {
        dst.try_reserve_exact(size-dst.len()).map_err(|e|e.to_string())?;
        dst.resize(size,0);
        let n=f(&mut dst).map_err(|e|format!("K call failed: {e:?}"))?;
        match n {
            -1 if size<limit=>size=size.saturating_mul(2).min(limit),
            -1=>return Err("output exceeds the K byte range".into()),
            -2=>return Err("invalid K input projection".into()),
            -3=>return Err("K workspace exhausted".into()),
            n if n>=0 && n<=size as i64=>{dst.truncate(n as usize);return Ok(dst)},
            n=>return Err(format!("invalid K output length {n}")),
        }
    }
}
// Infallible callers produce only well-formed private projections and
// require a representable answer. Surface ABI faults as invariant failures.
pub fn write<E:std::fmt::Debug>(hint:usize,f:impl FnMut(&mut [u8])->Result<i64,E>)->Vec<u8>{
    try_write(hint,f).expect("valid K writer projection and sufficient storage")
}
