use ses_bindings::ffi as k;

fn project(result: Option<&Answered>) -> (u32, u32, bool) {
    match result {
        None => (u32::MAX,0,false),
        Some(Answered::Opened(result)) => (3,0,result.is_ok()),
        Some(Answered::Input{verdict,..}) => (4,*verdict as u32,false),
        Some(Answered::Replied(v)) => (11,*v as u32,false),
        Some(Answered::ReplyCommitRefused{..}) => (12,0,false),
        Some(Answered::ReplyRefused{..}) => (13,0,false),
        Some(Answered::TokenSet(_)) => (20,0,false),
        Some(Answered::StyleSet(_)) => (21,0,false),
        Some(_) => (0,0,false),
    }
}

fn index_error(kind:u32,position:usize)->String {
    let mut buf=[0;160];
    let n=k::ses_host_index_error(kind,position as u64,&mut buf).unwrap();
    String::from_utf8(buf[..usize::try_from(n).unwrap()].to_vec()).unwrap()
}

impl Sent {
    pub(super) fn projection(&self) -> (u32,u32) {
        let (tag,record)=match self {
            Self::Record(r)=>(0,r),
            Self::SecureType=>return (1,0),
            #[cfg(test)]
            Self::SeededSecureType(_)=>return (8,0),
            Self::Styled(r,..)=>(2,r),
            Self::ReopenedToken(r,..)=>(3,r),
            Self::Inverse(r,..)=>(4,r),
            Self::Reply(..)=>return (5,13),
            Self::Carrier=>return (6,0),
            Self::Selection(_)=>return (7,0),
        };
        (tag,super::record_tag(record))
    }
    pub(super) fn digest_input(&self) -> String {
        let tag=self.projection().0;
        let debug=match self {
            #[cfg(test)]
            Self::SeededSecureType(_)=>return Self::SecureType.digest_input(),
            Self::SecureType=>String::new(),
            Self::Selection(change)=>format!("{change:?}"),
            Self::ReopenedToken(record,_)=>format!("{record:?}"),
            other=>format!("{other:?}"),
        };
        let mut bytes=Vec::with_capacity(debug.len()+16);
        let mut tail=debug.as_bytes();
        let mut mode=tag;
        loop {
            let (page,rest)=tail.split_at(tail.len().min(u32::MAX as usize-16));
            let at=bytes.len();
            bytes.resize(at+page.len()+16,0);
            let n=k::ses_host_digest_input(mode,page,&mut bytes[at..]).unwrap();
            bytes.truncate(at+n as usize);
            if rest.is_empty(){break}
            tail=rest;
            mode=0;
        }
        String::from_utf8(bytes).unwrap()
    }
    pub(super) fn is_edit(&self) -> bool {
        let (tag,verb)=self.projection();
        k::ses_host_is_edit(tag,verb).unwrap()
    }
    pub(super) fn admits(&self,answer:&Answered)->bool {
        let (tag,verb)=self.projection();
        let (answer,v,opened)=project(Some(answer));
        k::ses_host_admits(tag,verb,answer,v,opened).unwrap()
    }
    pub(super) fn replayed(&self,index:usize,receipt:JournalReceipt)->Result<Answer,String> {
        let (tag,_)=self.projection();
        let expected=if let Self::Reply(_,_,v)=self {*v as u32} else {0};
        let (answer,v,_)=project(receipt.answer.result.as_ref().ok());
        let d=receipt.disposition as u32;
        let status=k::ses_host_replayed(tag,expected,d,answer,v).unwrap();
        if status==0 {return Ok(receipt.answer)}
        let detail=if status==2 {format!("{:?}",receipt.answer.result.unwrap())} else {String::new()};
        let cut=detail.floor_char_boundary(u32::MAX as usize-160);
        let mut dst=vec![0;cut+160];
        let n=k::ses_host_reason(index as u64,status,tag,expected,d,answer,v,
                                 &detail.as_bytes()[..cut],&mut dst).unwrap();
        dst.truncate(usize::try_from(n).unwrap());
        dst.extend_from_slice(&detail.as_bytes()[cut..]);
        Err(String::from_utf8(dst).unwrap())
    }
}

impl Held {
    pub(super) fn ensure_replayable(&self,n:usize)->Result<(),String> {
        let first=self.k_points.points.last().unwrap().first_secure.checked_sub(1).map(|i|i as usize);
        if k::ses_host_barrier(first.unwrap_or(0) as u64,n as u64,first.is_some()).unwrap() {
            return Err(index_error(0,first.unwrap()));
        }
        Ok(())
    }
    pub(super) fn replay_record(sent:&Sent,released:&[k::SesCapability])->Result<Record,String> {
        let (tag,_)=sent.projection();
        #[cfg(test)]
        if tag==8 {return Self::replay_record(&Sent::SecureType,released)}
        let position=if let Sent::Reply(p,..)=sent {*p} else {0};
        match k::ses_host_replay_record(tag,position as u64,released.len() as u64).unwrap() {
            0=>match sent {
                Sent::Record(r)|Sent::Styled(r,..)|Sent::Inverse(r,_)=>Ok(r.clone()),
                _=>unreachable!(),
            },
            1=>match sent {
                Sent::Reply(_,reply,_)=>Ok(Record::Reply{capability:super::restored(released[position]),reply:reply.clone()}),
                _=>unreachable!(),
            },
            2=>Err(index_error(1,position)),
            3=>Err("secure field input cannot be replayed".into()),
            4=>Err("recorded carrier answers need scoped replay".into()),
            _=>unreachable!("this event has no carrier replay record"),
        }
    }
    pub(super) fn reply(&mut self,position:usize,reply:Completion)->Result<Answer,String> {
        let record=Self::replay_record(&Sent::Reply(position,reply.clone(),Verdict::Accepted),&self.released)?;
        let JournalReceipt{answer,disposition}=self.send_journaled(record);
        let (tag,v,_)=project(answer.result.as_ref().ok());
        let verdict=k::ses_hosting_reply(disposition as u32,tag,v).unwrap();
        if verdict!=u32::MAX {
            let reached=self.reached()?;
            self.publish(Sent::Reply(position,reply,Verdict::ALL[verdict as usize]),reached);
        }
        Ok(answer)
    }
    pub(super) fn event(&mut self,sent:Sent)->Result<Answer,String> {
        let record=Self::replay_record(&sent,&self.released)?;
        let JournalReceipt{answer,disposition}=self.send_journaled(record);
        let (tag,verb)=sent.projection();
        let (a,v,opened)=project(answer.result.as_ref().ok());
        let action=k::ses_host_event(tag,verb,disposition as u32,a,v,opened).unwrap();
        match action {
            0=>(),
            1=>{let reached=self.reached()?; self.publish(sent,reached);}
            2|3=>{
                let prior=self.reached_at(self.journal.len());
                if action==3 {
                    self.publish(Sent::SecureType,PointReached::Prior(prior));
                } else {
                    match self.reached() {
                        Ok(point)=>self.publish(Sent::SecureType,point),
                        Err(e)=>{
                            self.publish(Sent::SecureType,PointReached::Prior(prior));
                            return Err(e)
                        }
                    }
                }
            }
            _=>unreachable!(),
        }
        Ok(answer)
    }
}
