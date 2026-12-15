#[allow(unreachable_patterns)]
fn parts(line:&Line)->(u32,u64,u64,String,String,String){
    let blank=String::new;
    match line {
        Line::Step(step)=> {
            let tag=step_tag(step);
            let (a,b,key,detail)=match step {
                Step::Press{player,action}|Step::Release{player,action}=>(player.0 as u64,0,action.clone(),blank()),
                Step::Hold{player,action,ticks}=>(player.0 as u64,*ticks,action.clone(),blank()),
                Step::Pointer{player,view,phase,point}=>(player.0 as u64,*view as u64,format!("{phase:?}"),pair(*point)),
                Step::Message{player,topic,..}=>(player.0 as u64,0,topic.clone(),blank()),
                Step::Axis{player,name,value}=>(player.0 as u64,0,name.clone(),pair(*value)),
                Step::Advance(t)|Step::CheckpointRestore{ticks:t}=>(*t,0,blank(),blank()),
                Step::Wait{condition,at_most}=>(*at_most,0,condition.name().into(),blank()),
                Step::Rollback{ticks,inputs}=>(*ticks,inputs.len() as u64,blank(),blank()),
                Step::SaveLoad|Step::RecordReplay=>(0,0,blank(),blank()),
                _=>unreachable!()
            };
            (tag,a,b,key,detail,blank())
        }
        Line::Expect(expect)=>match expect {
            Expect::World(c)=>(12,0,0,c.name().into(),blank(),blank()),
            Expect::Cue{kind,source,count,range}=>(if source.is_some(){18}else{13},*count as u64,0,kind.clone(),source.map(|e|e.to_string()).unwrap_or_default(),range.to_string()),
            Expect::Message{topic,count,range}=>(14,*count as u64,0,topic.clone(),blank(),range.to_string()),
            Expect::Look(look)=>(15,look.view as u64,0,look.target.to_string(),blank(),blank()),
            Expect::Budget(b)=>(16,b.at_most,0,b.kind.to_string(),blank(),blank()),
            Expect::Pin(_)=>(17,0,0,blank(),blank(),blank()),
            _=>unreachable!()
        },
        _=>unreachable!()
    }
}
