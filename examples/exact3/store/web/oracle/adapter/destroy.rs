if self.leases.exclusive(dir)||self.host.busy(dir){return Err(Refusal::Busy)}
let mut files=self.host.files(dir)?;
let present=files.present();
if !k::sw_has_slots(&present).unwrap(){return Err(Refusal::Busy)}
let latest=self.latest(&mut files)?;
let mut named=[0;FORMAT_RUNS+2];
let mut count=0;
if let Some((_,state))=latest{
    let logs=[state.frozen,Some(state.log.unwrap_or(state.next-1))];
    for n in state.runs().map(|r|r.number).chain(logs.into_iter().flatten()){
        named[count]=n;
        count+=1;
    }
}
#[cfg(test)]
let skip=self.defect==checks::Defect::DestroyReadsNoNamedFile;
#[cfg(not(test))]
let skip=false;
let mut s=[0;4];
loop{
    let op=k::sw_destroy(&mut s,&present,&named[..count],latest.is_some(),latest.is_some_and(|(_,m)|m.destroyed()),skip,latest.map_or(0,|(_,m)|m.next)).unwrap();
    match op{
        1=>check_empty(&mut files,&present)?,
        2=>readable(&mut files,s[2])?,
        3=>{
            let (slot,state)=latest.unwrap();
            let state=Manifest{first:0,runs:[None;FORMAT_RUNS],frozen:None,next:s[3],..advance(state,0,None)?};
            publish(&mut files,slot,state,#[cfg(test)]self.defect)?;
        }
        4=>return Ok(requests(&present,&[s[2]],s[2])),
        5=>return Ok(requests(&present,&[],s[2])),
        6=>return Err(Refusal::Full),
        _=>unreachable!()
    }
}
