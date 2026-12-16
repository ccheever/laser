// Physical loans for one sorted handle. K owns both generation lengths,
// all offsets, promotion, output capacity and the two encodings.
struct SceneLoan {
    state:k::ShHistory,
    tape:Vec<u64>,
    data:Vec<u8>,
}
impl SceneLoan {
    fn empty()->Self {
        Self{state:k::ShHistory{words:0,bytes:0,capacity:2},tape:vec![],data:vec![]}
    }
    fn publish(&mut self,scene:&ProjectedScene)->Result<(),WireError>{
        let mut src=vec![];
        let cur=pack(scene,&mut src)?;
        let (w,b)=(self.state.words as usize,self.state.bytes as usize);
        crate::bridge::extent(w,cur.len())?;
        crate::bridge::extent(b,src.len())?;
        self.tape.resize(w+cur.len(),0);
        self.data.resize(b+src.len(),0);
        crate::bridge::error(k::sh_publish(&mut self.state,&cur,&src,&mut self.tape,&mut self.data).unwrap())
    }
    fn export(&self,binary:bool,since:u32)->Result<Vec<u8>,WireError>{
        let mut out=vec![0;self.state.capacity as usize];
        let result=k::sh_export(self.state,&self.tape,&self.data,binary,since,&mut out).unwrap();
        crate::bridge::finish(out,result)
    }
}
