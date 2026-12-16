let tags:Vec<_>=frame.commands.iter().map(crate::tag::tag).collect();
#[cfg(test)]
if self.leak_refused && refusal.is_some(){
    self.table.commit(changes);
    self.reply(ReplyBody::Refused(refusal.unwrap()));
    return;
}
for (cmd,&tag) in frame.commands.iter().zip(&tags){
    match k::wg_settle(tag,refusal.is_some()).unwrap(){
        0=>(),
        1=>{let (kind,index)=create_key(cmd).unwrap(); self.resources.remove(kind,index);}
        2=>{let Command::CreateRenderPipeline(h,_)=cmd else{unreachable!()};self.reply(ReplyBody::PipelineReady(*h));}
        _=>unreachable!()
    }
}
if let Some(r)=refusal{self.reply(ReplyBody::Refused(r));return;}
let timers=self.table.capabilities.has(Capability::TimestampQueries);
#[cfg(debug_assertions)]
let (unbatched,drop_timers)=(self.seed_unbatched_passes,self.seed_drop_timestamps);
#[cfg(not(debug_assertions))]
let (unbatched,drop_timers)=(false,false);
let mut plan=[0u32;8];
plan[3]=k::wg_queries(&tags,crate::execute::MAX_TIMESTAMP_PASSES as u32,timers,drop_timers).unwrap();
let mut timestamps=(plan[3]>0).then(||{
    let oom=self.raw.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    let val=self.raw.push_error_scope(wgpu::ErrorFilter::Validation);
    let ts=crate::execute::FrameTimestamps::new(&self.raw,plan[3],k::wg_queries(&tags,u32::MAX,true,false).unwrap());
    self.errors.push((SubmissionId(self.state[3]),0,Box::pin(val.pop())));
    self.errors.push((SubmissionId(self.state[3]),0,Box::pin(oom.pop())));
    ts
});
let mut encoder:Option<wgpu::CommandEncoder>=None;
let mut picture=None;
loop {
    let op=k::wg_drive(&tags,&mut plan,unbatched).unwrap();
    match op{
        0=>continue,
        6=>break,
        8=>{self.submit_pass_encoder(plan[2],encoder.take().unwrap());continue;}
        _=>()
    }
    let (i,end)=(plan[5] as usize,plan[6] as usize);
    let scope=self.raw.push_error_scope(wgpu::ErrorFilter::Validation);
    match op{
        1|2=>{
            let enc=encoder.get_or_insert_with(||self.raw.create_command_encoder(&Default::default()));
            let id=match &frame.commands[i]{
                Command::BeginRenderPass(p)=>p.pass,Command::BeginComputePass(p)=>p.pass,_=>unreachable!()
            };
            if let Some(ts)=&mut timestamps{
                assert!(k::wg_record_pass(&mut ts.rows,&mut ts.counts,id,plan[7]).unwrap());
            }
            let query=timestamps.as_ref().and_then(|ts|(plan[7]!=u32::MAX).then_some((&ts.set,plan[7])));
            let commands=&frame.commands[i+1..end-1];
            if op==1{
                let Command::BeginRenderPass(p)=&frame.commands[i] else {unreachable!()};
                self.render(enc,p,commands,query,timestamps.is_some());
            }else{
                self.compute(enc,commands,query);
                if k::wg_fallback_time(true,timers,timestamps.is_some()).unwrap(){self.reply(ReplyBody::PassTime{pass:id,nanos:None})}
            }
        }
        3=>{self.command(frame,i);}
        4=>{
            for cmd in &frame.commands[i..end]{
                if let Command::WriteBuffer{buffer,offset,bytes}=cmd{
                    let data=arena(frame,*bytes).expect("validated range");
                    let dst=&self.resources.buffers[&buffer.index];
                    self.uploads.write(&self.queue,buffer.index,dst,*offset,data);
                    #[cfg(debug_assertions)]
                    if self.uploads.counter(8)!=0{self.uploads.flush(&self.raw,&self.queue,&self.resources.buffers);}
                }
            }
            self.uploads.flush(&self.raw,&self.queue,&self.resources.buffers);
        }
        5=>{picture=self.command(frame,i).or(picture);}
        _=>unreachable!("validated command span")
    }
    self.errors.push((SubmissionId(self.state[3]),plan[5],Box::pin(scope.pop())));
}
if let Some(ts)=timestamps{
    let mut enc=encoder.take().unwrap_or_else(||self.raw.create_command_encoder(&Default::default()));
    let start=k::wg_resolve_index(plan[1]!=0,plan[2],tags.len() as u32).unwrap();
    ts.encode_resolve(&mut enc);
    self.submit_pass_encoder(start,enc);
    self.map_timestamps(ts);
}
self.table.commit(changes);
self.reply(ReplyBody::Committed);
if let Some(p)=picture{self.reply(ReplyBody::Presentation(p));}
