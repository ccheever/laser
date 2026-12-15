#[cfg(test)]
let seed=match self.defect{
    checks::Defect::FirstPublishedBeforeInitialization=>1,
    checks::Defect::PublishBeforeInitialization=>2,
    checks::Defect::PrematureEpoch=>3,
    checks::Defect::LiveBeforeBatch=>4,
    _=>0,
};
#[cfg(not(test))]
let seed=0;
let mut cursor=[0;5];
let mut short=false;
loop{
    let op=k::sw_open_finish(&mut cursor,state.generation,epoch,state.epoch,batch.is_some(),next_writer,state.destroyed(),repair.is_some(),store.state.frozen.is_some(),short,store.stopped.is_some(),seed).unwrap();
    match op{
        1=>{
            let empty=std::mem::replace(&mut store.log.end,format::UNIT);
            store.reserve(store.reservation(batch.as_ref().unwrap(),Durability::Strict),&mut false)?;
            store.log.end=empty;
        }
        2=>{
            let (extent,keep)=repair.unwrap();
            if let Some(log)=log::repair(store.files.get_mut(),live,extent,keep,store.log,#[cfg(test)] self.defect)?{
                store.log=log;
            }else{short=true;}
        }
        3=>{
            let reservation=advance(state,cursor[4],None)?;
            advance(reservation,cursor[2],Some(live))?;
            store.slot=publish(store.files.get_mut(),slot,reservation,#[cfg(test)] self.defect)?;
            store.state=reservation;
        }
        4=>{advance(state,cursor[2],Some(live))?;}
        5=>store.log=log::initialize(store.files.get_mut(),live,cursor[3],0)?,
        6=>store.publish_epoch(cursor[2],live)?,
        7=>store.share_cache(),
        8=>{
            let job=store.flush_job().unwrap_or(Job::all(store.runs.len()));
            store.begin(first-1,job);
        }
        9=>store.requests.needed=upcoming(next),
        10=>store.requests.needed.clear(),
        11=>store.publish_epoch(epoch,live)?,
        12=>store.commit(batch.as_ref().unwrap(),Durability::Strict)?,
        13=>{
            let live=store.state.log.or((cursor[1]!=0).then_some(live)).ok_or_else(||damage("the open lost its live log"))?;
            store.publish_epoch(epoch,live).map_err(|error|match error{
                Refusal::Full=>Refusal::HostFailure("the manifest naming the open's batch may be published: out of space".into()),
                other=>other
            })?;
        }
        14=>{self.leases.record(dir,store.state.generation,store.state.epoch);return Ok(Some((store,epoch)))}
        15=>{store.stopped=Some(Refusal::Full);store.requests.finished.clear();}
        16=>return Err(Refusal::Full.into()),
        _=>unreachable!()
    }
}
