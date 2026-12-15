// Rust owns the callback and its error. One call marshals one enum value.
// K writes the bytes and marks the chunk boundaries.
impl Refusal {
    pub fn write<E>(&self,mut put:impl FnMut(&[u8])->Result<(),E>)->Result<(),E>{
        self.emit(false,&mut put)
    }
    fn emit<E>(&self,nested:bool,put:&mut dyn FnMut(&[u8])->Result<(),E>)->Result<(),E>{
        fn part<E>(put:&mut dyn FnMut(&[u8])->Result<(),E>,tag:u32,bits:u64,bytes:&[u8])->Result<(),E>{
            let mut small=[0;128];
            let mut large;
            let buf=if bytes.len()+9<=small.len(){&mut small[..]}else{
                large=vec![0;bytes.len()+9];
                &mut large[..]
            };
            let info=crate::rc_native::rc_receipt_part(tag,bits,bytes,buf).unwrap();
            assert_ne!(info,0);
            let n=info as u32 as usize;
            let cut=(info>>32) as usize;
            put(&buf[..1])?;
            if cut==0{put(&buf[1..n])}else{put(&buf[1..cut])?;put(&buf[cut..n])}
        }
        part(put,if nested{5}else{0},0,self.code.as_bytes())?;
        for arg in &self.arguments {
            match arg{
                Argument::Unsigned(n)=>part(put,1,*n,&[]),
                Argument::Float(n)=>part(put,2,(*n).into(),&[]),
                Argument::Text(t)=>part(put,3,0,t.as_bytes()),
                Argument::Owned(t)=>part(put,3,0,t.as_bytes()),
                Argument::Signed(n)=>part(put,4,*n as u64,&[]),
                Argument::Nested(inner)=>inner.emit(true,put),
                Argument::Formats(fs)=>part(put,6,0,fs),
                Argument::Float64(n)=>part(put,7,*n,&[])
            }?;
        }
        Ok(())
    }
}
