let mut state=self.words();
#[cfg(any(test,feature="observe"))]
let inline=self.inline.is_some();
#[cfg(not(any(test,feature="observe")))]
let inline=false;
let mut op=crate::k::sw_append_place(&mut state,length,inline).unwrap();
#[cfg(any(test,feature="observe"))]
if op==1{
    let (ahead,made)=self.inline.as_mut().unwrap();
    let number=*ahead;
    *ahead=number.checked_add(1).ok_or(Refusal::Full)?;
    let id=files.stage_runs(&[(number,self.values)]).map_err(crate::format::file_error)?[0];
    made.push((number,id));
    state[2]=u64::from(number)+1;
    state[3]=0;
    op=crate::k::sw_append_place(&mut state,length,false).unwrap();
}
if op==6{return Err(Refusal::Full)}
assert_eq!(op,0);
self.restore(state);
Ok((self.file,self.end))
