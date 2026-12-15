    fn choose(&self,bytes:usize,recycle:bool)->(usize,usize) {
        let mut lengths=[0;POOL_SLOTS];
        for (dst,b) in lengths.iter_mut().zip(&self.free){*dst=b.length() as u64;}
        let mut required=[0];
        let slot=gm_resources::gm_resources_pool(&lengths[..self.free.len()],bytes as u64,recycle,&mut required).unwrap();
        (slot as usize, required[0] as usize)
    }
    pub fn acquire(
        &mut self,
        raw:&ProtocolObject<dyn MTLDevice>,
        min_bytes:usize,
        count:&mut MetalCounters,
    )->Result<Obj<dyn MTLBuffer>,String>{
        match self.choose(min_bytes,false) {
            (3,needed)=>{
                let buf=ffi::private_buffer(raw,needed)?;
                count.allocations(1);
                Ok(buf)
            },
            (5,_)=>panic!("attempt to add with overflow"),
            (i,_)=>Ok(self.free.swap_remove(i)),
        }
    }
    pub fn recycle(&mut self,buffers:Vec<Obj<dyn MTLBuffer>>){
        for buf in buffers{
            match self.choose(buf.length(),true).0{
                3=>self.free.push(buf),
                4=>drop(buf),
                i=>self.free[i]=buf,
            }
        }
    }
