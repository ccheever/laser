fn compare((url,work): &Reached,(new_url,new_work): &Reached) -> Result<(), Box<Diagnostic>> {
    match k::ios_compare(url.as_bytes(),new_url.as_bytes(),work.len().try_into().unwrap(),
                         new_work.len().try_into().unwrap()).unwrap() {
        1=>return Err(refused(format!("the edit changes the final URL from {url:?} to {new_url:?}"))),
        0 if work.iter().zip(new_work).all(|(a,b)|matches_request(a,b,false))=>Ok(()),
        _=>Err(refused("the edit changes the final outstanding work"))
    }
}

fn remember_calls(available:&mut PendingCalls,batch:AppCallExchange){
    let mut released=batch.released.into_iter();
    let mut cancelled=batch.cancelled.into_iter();
    loop {
        match k::ios_next_call(true,released.len().try_into().unwrap(),cancelled.len().try_into().unwrap()).unwrap(){
            0=>break,
            1=>{
                let call=released.next().unwrap();
                available.insert(call.capability.ticket,call)
            }
            2=>{available.remove(&cancelled.next().unwrap());}
            _=>unreachable!()
        }
    }
}

fn read(record:&Record, answer:&Answered)->Option<Self>{
    let kind=match answer {
        Answered::Opened(_)=>0,Answered::Replied(_)=>1,Answered::ReplyCommitRefused{..}=>2,
        Answered::ReplyRefused{..}=>3,Answered::Input{..}=>4,Answered::Scrolled{..}=>5,
        Answered::Clocked{..}=>6,Answered::Cancelled(_)=>7,_=>8
    };
    let variant=k::ios_outcome(record_tag(record),kind,answer.reply_verdict().map_or(0,|v|v as u32),
                                matches!(answer,Answered::Opened(Ok(_)))).unwrap();
    match (variant,answer) {
        (0,_)=>None,
        (1,Answered::Opened(Ok(url)))=>Some(Self::Open(url.clone())),
        (2,Answered::Input{verdict,through})=>Some(Self::Input(*verdict,through.clone())),
        (3,Answered::Scrolled{position,through})=>Some(Self::Scroll(*position,through.clone())),
        (4,Answered::Clocked{now_ms})=>Some(Self::Clock(*now_ms)),
        (5,Answered::Cancelled(t))=>Some(Self::Cancelled(t.clone())),
        (6,a)=>Some(Self::Reply(a.reply_verdict().unwrap())),
        _=>unreachable!()
    }
}

fn play_events<'a>(
    &mut self,
    journal: &[Entry],
    publications: impl Iterator<Item=&'a KeptPublication>,
    mut after: impl FnMut(&mut Self,&Record,&Answered)->Result<(),Box<Diagnostic>>,
)->Result<PendingCalls,Box<Diagnostic>> {
    let mut point=0;
    let mut calls=PendingCalls::default();
    let mut publications=publications.peekable();
    loop {
        let entry=journal.get(point);
        let kind=match entry{Some(Entry::Record(_))=>0,Some(Entry::SecureType)=>1,
                             Some(Entry::AppCall(..))=>2,None=>3};
        let at=publications.peek().map(|p|p.point);
        let action=k::ios_play(point.try_into().unwrap(),journal.len().try_into().unwrap(),kind,
                              at.is_some(),at.unwrap_or(0).try_into().unwrap(),self.carrier.is_some()).unwrap();
        #[cfg(test)]
        if matches!(action,1..=3) {
            if let Some(probe)=self.checkpoint_probe() {probe.entries.fetch_add(1,Relaxed);}
        }
        match (action,entry) {
            (0,_)=>break,
            (1,Some(Entry::Record(r)))=>self.play_record(point,r,&mut after)?,
            (2,_)=>return Err(refused(format!(
                "replay event {point} is secure field input and cannot be replayed; reopen a checkpoint before it"
            ))),
            (3,Some(Entry::AppCall(c,r,v)))=>self.play_call(c,r,*v,&mut calls)?,
            (4,_)=>{
                let answer=self.exchange_wire(&publications.next().unwrap().wire)?;
                if !matches!(answer,Answered::TokenSet(Applied::Kept)){
                    return Err(refused("replay did not restore the accepted token publication"))
                }
                continue
            }
            (5,_)=>{ remember_calls(&mut calls,self.call_exchange(AppCallRequest::Take)?); break }
            _=>unreachable!()
        }
        point+=1;
    }
    Ok(calls)
}
