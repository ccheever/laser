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
        status(0,bytes.len())?;
        let mut lock=self.0.lock().unwrap_or_else(|e|e.into_inner());
        let q=&mut *lock;
        let plan=laser_k::ply_plan(&q.state,u32::try_from(q.data.len()).expect("K packet offset exceeds u32"),bytes.len() as u64).unwrap();
        let next=laser_k::ply_admit(&q.state,bytes.len() as u64,0).unwrap();
        if plan.status!=0 && next.status==0 {return status(plan.status,bytes.len());}
        if next.status==0 {
            let start=q.data.len();
            q.data.resize(plan.need as usize,0);
            laser_k::ply_packet_write(&mut q.meta,&mut q.data,plan.index,u32::try_from(start).expect("K packet offset exceeds u32"),arrived,bytes).unwrap();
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
        let mut d=laser_k::ply_drain(&meta,count,0,0,0).unwrap();
        while d.request!=0 {
            let p=d.packet;
            player.input.clear();
            player.input.extend_from_slice(&data[p.start as usize..p.end as usize]);
            let result=player.push(p.arrived);
            d=laser_k::ply_drain(&meta,d.count,d.index,d.applied,result).unwrap();
        }
        d.applied as usize
    }
    pub fn len(&self)->usize{self.0.lock().unwrap_or_else(|e|e.into_inner()).state.count as usize}
    pub fn is_empty(&self)->bool{laser_k::ply_empty(u32::try_from(self.len()).expect("K queue count exceeds u32")).unwrap()}
    pub fn dropped(&self)->u64{self.0.lock().unwrap_or_else(|e|e.into_inner()).state.dropped}
}

pub(crate) fn status(tag:u32,bytes:usize)->Result<(),HandoffError>{
    let e=laser_k::ply_envelope(bytes as u64,tag).unwrap();
    match e.status {
        0=>Ok(()),1=>Err(HandoffError::Empty),
        2=>Err(HandoffError::Oversized{bytes:e.bytes as usize,max:e.maximum as usize}),
        3=>Err(HandoffError::Full),_=>unreachable!()
    }
}
