let bound=|b:&Bound<&[u8]>|match b{Bound::Unbounded=>0,Bound::Included(_)=>1,Bound::Excluded(_)=>2};
let (low,high)=(bound(&lo),bound(&hi));
let lo=match lo{Bound::Included(k)|Bound::Excluded(k)=>k,Bound::Unbounded=>&[]};
let hi=match hi{Bound::Included(k)|Bound::Excluded(k)=>k,Bound::Unbounded=>&[]};
let (reverse,cached)=(self.reverse,self.cached);
#[cfg(test)]
let scan=defect==Defect::ScanEveryRun;
#[cfg(not(test))]
let scan=false;
let first=if !self.started && cached && !scan{
    entry(&run.root.entries,0,run.root.level).map(|p|p.0.first)
}else{None};
let mut request=k::sw_cursor_begin(self.started,reverse,cached,scan,first.is_some(),first.unwrap_or_default(),hi,low,high).unwrap();
loop {
    let moved=match request {
        0=>{self.done=true;return Ok(())}
        1..=4=>{
            let seek=match request{1=>Seek::First,2=>Seek::Last,3=>Seek::Key(lo),_=>Seek::Key(hi)};
            run.seek(files,&mut self.path,seek,cached,#[cfg(test)] defect)?
        }
        5=>run.step(files,&mut self.path,reverse,cached,#[cfg(test)] defect)?,
        6..=8=>break,
        _=>unreachable!()
    };
    let block=self.path.block();
    request=k::sw_cursor_moved(request,moved,block.is_some(),reverse,block.map_or(&[][..],|p|p.0.first),lo,hi,low,high).unwrap();
}
#[cfg(feature="observe")]
if !self.started { crate::observe::run(); }
self.started=true;
self.done=matches!(request,7|8);
if request==8 {return Ok(())}
let (block,next)=self.path.block().unwrap();
