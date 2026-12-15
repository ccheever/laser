let (file,at)=(self.file.number,block.offset);
#[cfg(test)]
let (long,trust,unchecked,each,below,past,no_filter)=(
    defect==Defect::LongBlockKept,defect==Defect::ReadAheadTrusted,
    defect==Defect::UncheckedRunBlock,defect==Defect::ComparesEachPass,
    defect==Defect::FirstKeyBelowItsName,defect==Defect::BlockPastTheNext,defect==Defect::UncheckedFilter);
#[cfg(not(test))]
let (long,trust,unchecked,each,below,past,no_filter)=(false,false,false,false,false,false,false);
let (start,held,most)=ahead.as_ref().map_or((0,0,0),|a|(a.0,a.1.len() as u64,a.2 as u64));
let mut plan=[0;2];
let op=k::sw_run_ahead(&mut plan,self.index_at,at,bytes.len() as u64,start,held,most,ahead.is_some(),long).unwrap();
match op {
    0=>{
        #[cfg(feature="observe")]
        let _part=span(Part::File);
        crate::write_span!(Read,bytes.len(),files.read(file,at,bytes)).map_err(file_error)?;
    }
    1|2=>{
        let Ahead(start,held,_)=ahead.unwrap();
        if op==2 {
            held.resize(plan[0] as usize,0);
            crate::write_span!(Read,held.len(),files.read(file,at,held)).map_err(file_error)?;
            *start=at;
        }
        assert!(k::sw_run_copy(held,plan[1],bytes).unwrap());
    }
    _=>return Err(invalid()),
}
let verify=!unchecked && !(trust && plan[1]!=0);
let body=payload(bytes,verify,wide).ok_or_else(||damage("run block checksum failed"))?;
#[cfg(feature="observe")]
let _part=span(Part::Decode);
let mut previous=None;
let mut filter=[0;FILTER];
let mut c=[0;5];
let bounds=||damage("run block entries are out of bounds");
loop {
    match k::sw_run_row(&mut c,body,self.root.level as u32).unwrap(){
        0=>break,
        1=>(),
        _=>return Err(damage("run block has an invalid entry"))
    }
    let at=c[1] as usize;
    let end=at+c[2] as usize;
    let key=&body[at..end];
    let value=(c[3]!=u32::MAX).then(||&body[end..c[0] as usize]);
    if each && next.is_some_and(|next|order(key,next).is_ge()){return Err(bounds())}
    let cmp=order(previous.unwrap_or(block.first),key);
    if !k::sw_run_row_valid(&c,previous.is_none(),below,self.deletes!=0,cmp as i32,self.max_key.try_into().unwrap(),body.len() as u32).unwrap(){return Err(bounds())}
    let hash=hashed(key,wide);
    mark(&mut filter,hash);
    #[cfg(unix)]
    let at=if c[4]!=0 {at|TAG}else{at};
    visit(at,key,value,hash);
    previous=Some(key);
}
if !past && previous.is_some_and(|last|next.is_some_and(|next|order(last,next).is_ge())){return Err(bounds())}
#[cfg(unix)]
let bound=bound(self,block,bytes);
#[cfg(not(unix))]
let bound=true;
if !k::sw_run_row_end(previous.is_some(),!no_filter,bound,&filter,block.filter).unwrap(){
    return Err(damage("run block is empty or its filter is not its keys'"))
}
Ok(())
