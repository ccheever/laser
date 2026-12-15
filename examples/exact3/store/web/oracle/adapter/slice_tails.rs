#[cfg(any(test,feature="observe"))]
let whole=self.seed==super::Seed::Unnarrowed;
#[cfg(not(any(test,feature="observe")))]
let whole=false;
let stop=ending.written.stopped.as_deref();
loop {
    let at=crate::k::sw_slice_pending(stop.is_some(),whole,lists.len().try_into().unwrap(),starts.len().try_into().unwrap(),ending.tails.len().try_into().unwrap()).unwrap();
    if at==u32::MAX{return Ok(true)}
    let i=at as usize;
    let boundary=stop.unwrap();
    let part=straddling(&lists[i][starts[i]..],boundary);
    let rows=if let Some(part)=part{
        let reader=ending.reader.get_or_insert_with(||RowsOfPart::new(part,super::walk::READ_WINDOW));
        reader.read(self,files,Bound::Excluded(boundary))?
    }else{None};
    let tail=match crate::k::sw_slice_read(part.is_some(),rows.is_some()).unwrap(){
        0=>None,
        1=>return Ok(false),
        2=>{ending.reader=None;self.narrow(part.unwrap(),rows.unwrap())?}
        _=>unreachable!()
    };
    ending.tails.push(tail);
}
