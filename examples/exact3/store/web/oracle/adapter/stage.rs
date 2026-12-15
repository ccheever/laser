let files=s.files.get_mut();
required_writer(files,s.state,#[cfg(test)] s.defect)?;
#[cfg(any(test,feature="observe"))]
let one=self.seed==super::Seed::StageOne;
#[cfg(not(any(test,feature="observe")))]
let one=false;
let mut slots=self.streams.map(Stream::words);
let mut plan=[0;10];
if !k::sw_stage_plan(slots.as_flattened(),s.ahead,one,&mut plan).unwrap(){return Err(Refusal::Full)}
let wanted:Vec<_>=plan[2..2+plan[1] as usize].iter().enumerate().map(|(i,&slot)|(s.ahead+i as u32,slot>=6)).collect();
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
#[cfg(any(test,feature="observe"))]
let mut counts=self.counts.get();
for (i,&(number,_)) in wanted.iter().enumerate().take(n as usize){
    self.checked.borrow_mut().insert(number);
    self.lengths.get_mut().insert(number,HEADER);
    #[cfg(any(test,feature="observe"))]
    {counts.created+=1;counts.made[plan[2+i] as usize/2]+=1;}
    let _=i;
}
#[cfg(any(test,feature="observe"))]
{counts.stagings+=1;self.counts.set(counts);}
Ok(())
