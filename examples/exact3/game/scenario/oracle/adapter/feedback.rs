    // K asks for comparisons against stable, one-based bucket numbers.
    fn locate(&self,cause:&Cause)->Result<usize,(u32,u32)> {
        use std::cmp::Ordering::*;
        let (mut node,mut order)=(0,3);
        loop {
            let next=scenario_k::sc_cause(&self.tree,node,order).unwrap();
            match next {
                u32::MAX=>panic!("invalid feedback index"),
                0=>return Err((node,order)),
                0x80000000.. =>return Ok((next-0x80000001) as usize),
                _=>{
                    node=next;
                    order=match cause.cmp(&self.buckets[node as usize-1].0) {
                        Less=>0,Equal=>1,Greater=>2,
                    };
                }
            }
        }
    }
    fn responses(&self,window:u64)->Vec<(usize,u32)> {
        self.events.iter().enumerate().map(|(i,(cause,tick,_))|{
            let (id,log)=match self.locate(cause) {
                Ok(id)=>(id as u64,self.buckets[id].1.as_slice()),
                Err(_)=>(0,&[][..]),
            };
            let mut event=[0;3];
            assert_eq!(scenario_k::sc_record(&mut event,0,id,tick.0,i.try_into().unwrap(),true).unwrap(),1);
            let mut answer=[0;2];
            assert_eq!(scenario_k::sc_feedback(&event,log,(log.len()/3).try_into().unwrap(),window,&mut answer).unwrap(),1);
            (answer[0] as usize,answer[1])
        }).collect()
    }
    pub fn record_event_for(&mut self,cause:Cause,tick:Tick,event:impl Into<String>){
        self.events.push((cause,tick,event.into()));
    }
    pub fn record_response_for(&mut self,cause:Cause,tick:Tick,channel:FeedbackChannel){
        let id=match self.locate(&cause) {
            Ok(id)=>id,
            Err((parent,order))=>{
                self.tree.resize(self.tree.len()+4,0);
                let id=scenario_k::sc_insert(&mut self.tree,parent,order).unwrap();
                assert_eq!(id as usize,self.buckets.len()+1);
                self.buckets.push((cause,Vec::new()));
                id as usize-1
            }
        };
        let rows=&mut self.buckets[id].1;
        let n=u32::try_from(rows.len()/3).unwrap();
        rows.resize(rows.len()+3,0);
        assert_eq!(scenario_k::sc_record(rows,n,id as u64,tick.0,channel as u32,false).unwrap(),n+1);
    }
    pub fn report(&self,window_ticks:u64)->Vec<EventCoverage<Cause>>{
        self.responses(window_ticks).into_iter().map(|(index,mask)|{
            let (cause,tick,event)=self.events[index].clone();
            let mut ids=[0;4];
            let n=scenario_k::sc_channels(mask,&mut ids).unwrap();
            let answered_by=ids[..n as usize].iter().map(|&ch|SC_CHANNELS[ch as usize]).collect();
            EventCoverage{cause,tick,event,answered_by}
        }).collect()
    }
    pub fn check(&self,window_ticks:u64,policy:&BTreeMap<String,Vec<FeedbackChannel>>)
        ->Result<Vec<EventCoverage<Cause>>,Vec<UnansweredEvent<Cause>>>{
        let mut data=Vec::new();
        for (key,list) in policy {
            data.extend((u32::try_from(key.len()).expect("length exceeds field width")).to_le_bytes());
            data.extend(key.as_bytes());
            data.extend((u32::try_from(list.len()).expect("length exceeds field width")).to_le_bytes());
            data.extend(list.iter().map(|&ch|ch as u8));
        }
        let mut out=vec![0;data.len()];
        let mut gaps=Vec::new();
        for (index,mask) in self.responses(window_ticks) {
            let (cause,tick,event)=&self.events[index];
            let n=scenario_k::sc_policy(mask,event.as_bytes(),&data,&mut out).unwrap();
            if n!=0 {
                let missing=out[..n as usize].iter().map(|&ch|SC_CHANNELS[ch as usize]).collect();
                gaps.push(UnansweredEvent{cause:cause.clone(),tick:*tick,event:event.clone(),missing});
            }
        }
        if gaps.is_empty(){Ok(self.report(window_ticks))}else{Err(gaps)}
    }
}
const SC_CHANNELS:[FeedbackChannel;4]=[FeedbackChannel::AudioCue,FeedbackChannel::LookDelta,
                                     FeedbackChannel::HudDelta,FeedbackChannel::CameraDelta];

// Use the caller's Formatter for opaque Debug implementations and nested
// indentation. The K index supplies field names and response traversal.
struct ResponseList<'a>(&'a [u64]);
impl std::fmt::Debug for ResponseList<'_> {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {
        f.debug_list().entries(self.0.chunks_exact(3).map(|r|(Tick(r[1]),SC_CHANNELS[r[2] as usize]))).finish()
    }
}
struct ResponseMap<'a,C>(&'a [(C,Vec<u64>)], &'a [u32]);
impl<C:std::fmt::Debug> std::fmt::Debug for ResponseMap<'_,C> {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {
        f.debug_map().entries(self.1.iter().map(|&id|{
            let (cause,rows)=&self.0[id as usize];
            (cause,ResponseList(rows))
        })).finish()
    }
}
impl<C:std::fmt::Debug> std::fmt::Debug for FeedbackCoverage<C> {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {
        let mut names=[0;31];
        let mut ids=vec![0;self.buckets.len()];
        let n=scenario_k::sc_feedback_debug(&self.tree,&mut ids,&mut names).unwrap();
        assert_eq!(n as usize,ids.len());
        let labels=std::str::from_utf8(&names).unwrap();
        f.debug_struct(&labels[..16]).field(&labels[16..22],&self.events)
            .field(&labels[22..],&ResponseMap(&self.buckets,&ids)).finish()
    }
}
