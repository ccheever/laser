    let mut host=Refusing;
    let mut step=0;
    let mut end=End::Completed;
    let mut task=None;
    loop {
        let trapped=matches!(end,End::Trapped(_));
        let retired=matches!(step,3|4) || (step==1 && !trapped);
        let retired=retired && realm.is_retired();
        step=crate::ffi::t262_realm(step,retired,images,
            trapped,matches!(end,End::Completed),task.is_some()).unwrap();
        match step {
            0=>return end,
            1=>{
                end=match realm.start_call("run",&[],&[],&Shape::Unit,&mut host) {
                    CallOutcome::Settled(Ok(_))=>End::Completed,
                    CallOutcome::Settled(Err(f))=>failure(engine,Some(realm),f),
                    CallOutcome::Pending(_)=>End::Trapped("run left pending".into())
                };
            }
            2|4=>{
                if let Err(e)=round_trip(realm,limits){
                    let stage=if step==2 {"run"}else{"task"};
                    return End::Trapped(format!("image after the {stage}: {e}"));
                }
            }
            3=>task=realm.step_task(&mut host).failed,
            5=>{
                if let CallOutcome::Settled(Ok(v))=realm.start_call("printed",&[],&[],&Shape::String,&mut host){
                    *printed=Some(v.as_str().unwrap_or_default().to_string());
                }
            }
            7=>step=4,
            6=>return failure(engine,Some(realm),task.take().unwrap()),
            _=>unreachable!()
        }
    }
}
