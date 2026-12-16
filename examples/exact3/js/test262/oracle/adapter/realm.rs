    use exact_plan::Value;
    let shape=|step|match crate::ffi::t262_shape(step).unwrap(){
        0=>Shape::Unit,3=>Shape::String,_=>unreachable!()
    };
    let mut host=Refusing;
    let mut step=0;
    let mut end=End::Completed;
    let mut task=None;
    loop {
        let trapped=matches!(end,End::Trapped(_));
        let retired=crate::ffi::t262_poll(step,trapped).unwrap();
        let retired=retired && realm.is_retired();
        step=crate::ffi::t262_realm(step,retired,images,
            trapped,matches!(end,End::Completed),task.is_some()).unwrap();
        match step {
            0=>return end,
            1=>{
                end=match realm.start_call(&call_text(step,"",""),&[],&[],&shape(step),&mut host) {
                    CallOutcome::Settled(Ok(_))=>End::Completed,
                    CallOutcome::Settled(Err(f))=>failure(engine,Some(realm),f),
                    CallOutcome::Pending(_)=>End::Trapped(call_text(0,"",""))
                };
            }
            2|4=>{
                if let Err(e)=round_trip(realm,limits){
                    return End::Trapped(call_text(step,"",&e));
                }
            }
            3=>task=realm.step_task(&mut host).failed,
            5=>{
                if let CallOutcome::Settled(Ok(v))=realm.start_call(&call_text(step,"",""),&[],&[],&shape(step),&mut host){
                    let tag=match &v{
                        Value::Number(_)=>0,Value::Bool(_)=>1,Value::HeapStr(_)=>2,
                        Value::InlineStr(_)=>3,Value::Unit=>4,Value::Option(_)=>5,
                        Value::List(_)=>6,Value::Record(_)=>7
                    };
                    *printed=Some(if crate::ffi::t262_log_value(tag).unwrap(){
                        v.text().to_string()
                    }else{String::new()});
                }
            }
            7=>step=4,
            6=>return failure(engine,Some(realm),task.take().unwrap()),
            _=>unreachable!()
        }
    }
}

fn call_text(event:u32,code:&str,text:&str)->String{
    let mut buf=vec![0;(code.len()+text.len()+64).min(u32::MAX as usize)];
    let n=crate::ffi::t262_call_text(event,code.as_bytes(),text.as_bytes(),&mut buf).unwrap();
    assert_ne!(n,u32::MAX);
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}
