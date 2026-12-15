impl Packet {
    pub fn call(&mut self,op:u32)->Result<Vec<u8>,LowerError>{
        self.close(0);
        let mut dst=vec![0;self.data.len()*3+2048];
        let n=cl_ffi::ffi::cl_controls_run(op,&self.data,&mut dst).unwrap();
        assert!(n as usize<=dst.len(),"control packet {op} refused");
        dst.truncate(n as usize);
        if dst.first()==Some(&255) {
            let at=u(&dst[1..]);
            let (id,msg)=dst[5..].split_at(dst[5..].iter().position(|&b|b==0).unwrap());
            return Err(LowerError{
                id:static_word(id),
                message:text(&msg[1..]),
                span:self.spans.iter().find(|(i,_)|*i==at).unwrap().1
            })
        }
        Ok(dst)
    }
}
