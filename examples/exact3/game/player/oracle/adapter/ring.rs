struct PreallocatedRing {
    state: laser_k::PlyRing,
    meta: Vec<u64>,
    payload: Vec<u8>,
}
impl PreallocatedRing {
    fn new(cap:usize)->Self {
        let state=laser_k::ply_queue(cap as u64).unwrap();
        Self{meta:vec![0;state.capacity as usize*3],payload:vec![0;state.capacity as usize*MAX_BATCH_BYTES],state}
    }
    fn clear(&mut self) {self.state=laser_k::ply_clear(&self.state).unwrap();}
    fn push(&mut self,arrived:u64,bytes:&[u8])->Result<(),HandoffError>{
        self.state=if bytes.len()>u32::MAX as usize {
            laser_k::ply_admit(&self.state,bytes.len() as u64,0).unwrap()
        } else {
            laser_k::ply_push(&self.state,&mut self.meta,&mut self.payload,arrived,bytes,true).unwrap()
        };
        super::handoff::status(self.state.status,bytes.len())
    }
    fn drain_into_no_alloc(&mut self,player:&mut Player)->usize{
        let mut applied=0;
        loop {
            let slot=self.state.head as usize;
            self.state=laser_k::ply_pop(&self.state,&self.meta,player.queued() as u64).unwrap();
            if self.state.status!=0 {return applied;}
            let size=self.meta[3*slot+1] as usize;
            if size<=player.input.capacity() {
                player.input.clear();
                let at=slot*MAX_BATCH_BYTES;
                player.input.extend_from_slice(&self.payload[at..at+size]);
                applied+=usize::from(player.push(self.meta[3*slot])==0);
            }
        }
    }
}
