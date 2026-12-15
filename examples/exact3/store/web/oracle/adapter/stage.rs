let files=s.files.get_mut();
required_writer(files,s.state,#[cfg(test)] s.defect)?;
#[cfg(any(test,feature="observe"))]
let one=self.seed==super::Seed::StageOne;
#[cfg(not(any(test,feature="observe")))]
let one=false;
let mut slots=self.streams.map(Stream::words);
let mut plan=[0;10];
if !k::sw_stage_plan(slots.as_flattened(),s.ahead,one,&mut plan).unwrap(){return Err(Refusal::Full)}
let mut request=[[0;2];8];
let count=k::sw_stage_requests(&plan,request.as_flattened_mut()).unwrap();
let wanted:Vec<_>=request[..count as usize].iter().map(|&[number,kind]|(number,kind!=0)).collect();
let result=files.stage_runs(&wanted).map_err(file_error);
let status=match &result{Ok(_)=>0,Err(Refusal::Full)=>6,Err(_)=>7};
let mut latch=[self.unstaged as u32];
let n=k::sw_stage_install(slots.as_flattened_mut(),&plan,result.as_deref().unwrap_or(&[]),status,&mut latch).unwrap();
self.unstaged=latch[0]!=0;
result?;
assert_ne!(n,u32::MAX);
s.ahead=plan[0];
s.requests.needed=vec![plan[0]];
for (stream,words) in self.streams.iter_mut().zip(slots){stream.restore(words);}
let mut counts=self.stage_counts();
let header=k::sw_stage_charges(&plan,n,&mut counts).unwrap();
for &(number,_) in wanted.iter().take(n as usize){
    self.checked.borrow_mut().insert(number);
    self.lengths.get_mut().insert(number,header);
}
self.restore_stage_counts(counts);
Ok(())
