let (low,lower)=to_mode(lo);
let (high,upper)=to_mode(hi);
let mut op=k::sw_forward_seek(*positioned,self.started,low!=0,run.index_read_bound(),if *positioned{0}else{room()}).unwrap();
if op==u32::MAX{return Ok(false)}
if op!=0 {
    let moved=loop {
        let moved=match op {
            1|3=>run.seek(files,&mut self.path,if op==1{Seek::First}else{Seek::Key(lower)},self.cached,#[cfg(test)] Defect::None)?,
            5=>run.step(files,&mut self.path,false,self.cached,#[cfg(test)] Defect::None)?,
            _=>unreachable!(),
        };
        op=k::sw_cursor_moved(op,moved,moved,false,&[],lower,&[],low,0).unwrap();
        if op!=1 {break op!=8}
    };
    #[cfg(feature="observe")]
    if !self.started {crate::observe::run();}
    self.started=true;
    if !moved {self.done=true;return Ok(true)}
    *positioned=true;
}
let (block,next)=self.path.block().ok_or_else(invalid)?;
if !k::sw_forward_within(block.first,upper,high).unwrap(){
    self.done=true;
    *positioned=false;
    return Ok(true)
}
let Ahead(start,held,most)=&self.ahead;
let allowed=k::sw_forward_budget(block.offset,block.length as u64,*start,held.len() as u64,*most as u64,room()).unwrap();
if allowed==u64::MAX{return Ok(false)}
let most=std::mem::replace(&mut self.ahead.2,allowed.try_into().unwrap());
let ahead=Some(&mut self.ahead).filter(|a|a.2>0);
let read=run.read_block(files,&block,(next,self.wide.as_deref(),ahead),&mut self.data,self.cached,#[cfg(test)] Defect::None);
self.ahead.2=most;
read?;
self.index=Some(0);
*positioned=false;
Ok(true)
