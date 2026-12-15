struct QueueState {
    state: laser_k::PlyRing,
    meta: [u64;3*MAX_HANDOFF_BATCHES],
    data: Vec<u8>,
}
#[derive(Clone)]
pub struct BatchQueue(Arc<Mutex<QueueState>>);
impl BatchQueue {
    pub fn new(capacity:usize)->Self {
        let state=laser_k::ply_queue(capacity as u64).unwrap();
        Self(Arc::new(Mutex::new(QueueState{state,meta:[0;3*MAX_HANDOFF_BATCHES],data:Vec::new()})))
    }
    pub fn try_push(&self,arrived:u64,bytes:&[u8])->Result<(),HandoffError>{
        let mut lock=self.0.lock().unwrap_or_else(|e|e.into_inner());
        let q=&mut *lock;
        let index=q.state.count;
        let next=laser_k::ply_admit(&q.state,bytes.len() as u64,0).unwrap();
        if next.status==0 {
            let start=q.data.len();
            q.data.resize(start+bytes.len(),0);
            laser_k::ply_packet_write(&mut q.meta,&mut q.data,index,start as u32,arrived,bytes).unwrap();
        }
        q.state=next;
        status(next.status,bytes.len())
    }
    pub fn drain_into(&self,player:&mut Player)->usize{
        let (count,meta,data)={
            let mut q=self.0.lock().unwrap_or_else(|e|e.into_inner());
            let old=q.state;
            q.state=laser_k::ply_clear(&old).unwrap();
            (old.count,q.meta,std::mem::take(&mut q.data))
        };
        let mut applied=0;
        for i in 0..count {
            let p=laser_k::ply_packet_read(&meta,i).unwrap();
            player.input.clear();
            player.input.extend_from_slice(&data[p.start as usize..p.end as usize]);
            applied+=usize::from(player.push(p.arrived)==0);
        }
        applied
    }
    pub fn len(&self)->usize{self.0.lock().unwrap_or_else(|e|e.into_inner()).state.count as usize}
    pub fn is_empty(&self)->bool{self.len()==0}
    pub fn dropped(&self)->u64{self.0.lock().unwrap_or_else(|e|e.into_inner()).state.dropped}
}
