    fn responses(&self, window: u64) -> Vec<(usize,u32)> {
        let mut answers=vec![0;self.events.len()*2];
        let count=scenario_k::sc_feedback(&self.rows,self.used,window,&mut answers).unwrap();
        assert_eq!(count as usize,self.events.len());
        answers.chunks_exact(2).map(|x|(x[0] as usize,x[1])).collect()
    }
    fn append(&mut self,cause:Cause,tick:Tick,value:u32,event:bool) {
        let equal=self.causes.iter().map(|x|u8::from(x.cmp(&cause).is_eq())).collect::<Vec<_>>();
        let id=scenario_k::sc_cause(self.causes.len().try_into().unwrap(),&equal).unwrap();
        if id as usize==self.causes.len(){self.causes.push(cause);}
        self.rows.resize(self.rows.len()+3,0);
        let n=scenario_k::sc_record(&mut self.rows,self.used,id as u64,tick.0,value,event).unwrap();
        assert_ne!(n,u32::MAX);
        self.used=n;
    }
    pub fn record_event_for(&mut self,cause:Cause,tick:Tick,event:impl Into<String>){
        let name=event.into();
        self.append(cause.clone(),tick,u32::try_from(self.events.len()).expect("length exceeds field width"),true);
        self.events.push((cause,tick,name));
    }
    pub fn record_response_for(&mut self,cause:Cause,tick:Tick,channel:FeedbackChannel){
        self.append(cause,tick,channel as u32,false);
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
