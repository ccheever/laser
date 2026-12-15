struct History{rows:Vec<u32>,removed:Vec<usize>,hash:u64,count:u32}
fn r_cost(r:&[u32])->usize{(u64::from(r[15])+(u64::from(r[16])<<32)) as usize}
impl History{
    fn new(limit:usize)->Self{
        let [lo,hi]=wide(limit as u64);
        Self{rows:alloc::vec![0,lo,hi],removed:Vec::new(),hash:0,count:0}
    }
    fn add(&mut self,n:usize){self.hash=self.hash.wrapping_mul(0x100000001b3)^n as u64;}
}
impl Drop for History{
    fn drop(&mut self){
        let mut dst=[0;16];
        dst[..2].copy_from_slice(&wide(self.hash));
        dst[2]=self.count;
        lb_native::record_packet(&self.rows,&dst);
    }
}
impl PreparedCoreCache{
    fn trace(&mut self,r:[u32;17],slot:usize,action:usize){
        let h=&mut self.log;
        let n=h.rows.len();
        if n>=21 && h.rows[n-17..]==r{h.rows[n-18]+=1;}else{h.rows.push(1);h.rows.extend(r);}
        h.count+=1;
        for x in [slot,action,h.removed.len()]{h.add(x);}
        for i in core::mem::take(&mut h.removed){h.add(i);}
        for x in [self.slots.len(),self.bytes,self.head.map_or(0,|i|i+1),self.tail.map_or(0,|i|i+1)]{h.add(x);}
    }
}
