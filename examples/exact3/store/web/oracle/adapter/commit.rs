let flush=durability==Durability::Strict && batch.entries().next().is_none();
let limit=self.commit_slice_limit;
#[cfg(test)]
let (flush,limit,retry)=(flush && self.defect!=checks::Defect::BlockFlushOnly,
    if self.defect==checks::Defect::UnboundedCommit{usize::MAX}else{limit},
    self.defect==checks::Defect::Retry);
#[cfg(not(test))]
let retry=false;
let mut state=[0,limit as u64,0,self.backpressure_count,0];
let mut reply=0;
let mut error=None;
let mut reservation=None;
let mut asked=false;
let mut record=None;
let mut flushed=false;
loop{
    let over=matches!(state[0],1|2|4) && reply==0 && record.is_some_and(|r|self.uncompacted()>self.options.backpressure_bytes||self.replay_over(r));
    let op=k::sw_commit(&mut state,reply,self.stopped.is_some(),flush,flushed,over,retry).unwrap();
    let result=match op{
        1=>self.check_writer(),
        2=>{
            reservation=self.reservation(batch,durability);
            #[cfg(test)]
            if self.defect==checks::Defect::HalfOnFull && self.reserve(reservation,&mut false).is_err(){
                if let Some((key,value))=batch.entries().next(){self.rows.apply(key,value);}
            }
            self.reserve(reservation,&mut asked)
        },
        3=>{
            match self.maintenance_step(true){
                Ok(Slice::Waiting)=>{reply=3;continue},
                Ok(Slice::Full)=>{reply=4;continue},
                Ok(Slice::More|Slice::Idle)=>Ok(()),
                Err(e)=>Err(e)
            }
        },
        4=>{
            let stated=reservation.or_else(||self.reservation(batch,durability));
            #[cfg(test)]
            let stated=if self.defect==checks::Defect::BatchUnheld{reservation}else{stated};
            self.reserve(stated,&mut asked)
        },
        5=>self.append(batch,durability),
        10=>{self.backpressure_count=state[3];return Ok(())},
        11=>return Err(Refusal::Busy),
        12=>return Err(Refusal::Full),
        13=>return Err(error.unwrap()),
        14=>{self.stopped=error.clone();return Err(error.unwrap())},
        15=>{
            let refusal=Refusal::HostFailure("space ran out during maintenance; reopen before retrying the commit".into());
            self.stopped=Some(refusal.clone());
            return Err(refusal)
        },
        16=>{
            #[cfg(test)]
            if self.defect==checks::Defect::ForgetRefusal{
                return Err(Refusal::HostFailure("open the store again after a refused commit".into()));
            }
            return Err(self.stopped.clone().unwrap())
        }
        _=>unreachable!()
    };
    if op==1 && result.is_ok(){
        #[cfg(test)]
        if self.defect==checks::Defect::BelowBoundMaintenance && self.owes_work(){
            self.maintenance_step(false)?;
        }
        flushed=self.log.through==self.log.number;
        #[cfg(test)]
        if self.defect==checks::Defect::RepeatPressureFlush {flushed=false;}
        record=Some(log::measure(batch));
    }
    error=result.err();
    reply=match error{None=>0,Some(Refusal::Full)=>2,Some(_)=>1};
}
