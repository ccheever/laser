struct PreallocatedRing {
    state: laser_k::PlyRing,
    meta: Vec<u64>,
    payload: Vec<u8>,
}
impl PreallocatedRing {
    fn new(cap:usize)->Self {
        let state=laser_k::ply_queue(cap as u64).unwrap();
        let payload=vec![0;laser_k::ply_storage_bytes(&state).unwrap() as usize];
        Self{meta:vec![0;state.capacity as usize*3],payload,state}
    }
    fn clear(&mut self) {self.state=laser_k::ply_clear(&self.state).unwrap();}
    fn push(&mut self,arrived:u64,bytes:&[u8])->Result<(),HandoffError>{
        self.state=if bytes.len()>u32::MAX as usize {
            laser_k::ply_admit(&self.state,bytes.len() as u64,0).unwrap()
        } else {
            laser_k::ply_store(&self.state,&mut self.meta,&mut self.payload,arrived,bytes).unwrap()
        };
        super::handoff::status(self.state.status,bytes.len())
    }
    fn drain_into_no_alloc(&mut self,player:&mut Player)->usize{
        let (mut applied,mut completion)=(0,0);
        loop {
            let next=laser_k::ply_consume(&self.state,&self.meta,player.queued() as u64,
                player.input.capacity() as u64,applied,completion).unwrap();
            self.state=next.queue;
            applied=next.applied;
            completion=match next.action {
                0=>return applied as usize,
                1=>{
                    player.input.resize(next.bytes as usize,0);
                    assert!(laser_k::ply_fetch(&self.payload,next.index,&mut player.input).unwrap());
                    u32::from(player.push(next.arrived)==0)
                }
                _=>0
            };
        }
    }
}
