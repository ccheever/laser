    use crate::ah_k::ah_jni_clipboard as step;
    let mut op=step(0,handle as u64,stamp as u64,0).unwrap();
    let mut next=None;
    let mut value=ptr::null_mut();
    loop {
        let result=match op {
            0 => return ptr::null_mut(),
            1 => return value,
            2 => {
                let length:extern "C" fn(JNIEnv,JArray)->JSize=std::mem::transmute(env_fn(env,FN_GET_ARRAY_LENGTH));
                length(env,stamp)
            }
            3 => {
                let session=&mut *(handle as *mut Session);
                let header=session.snapshot.header;
                let writes=&mut session.clipboard;
                writes.observe(Mount{session:header.session,generation:header.generation,lifecycle,account});
                session.engine.take_clipboard_writes(|text|writes.push(text));
                next=writes.next();
                0
            }
            4 => {
                let set:extern "C" fn(JNIEnv,JLongArray,JSize,JSize,*const JLong)=std::mem::transmute(env_fn(env,FN_SET_LONG_ARRAY_REGION));
                let ticket=(*(handle as *mut Session)).clipboard.active_ticket();
                set(env,stamp,0,1,&(ticket as JLong));
                next.is_some() as i32
            }
            5 => {
                value=new_jstring(env,&next.as_ref().unwrap().1);
                (!value.is_null()) as i32
            }
            6 => {
                (*(handle as *mut Session)).clipboard.finish(next.take().unwrap().0,false);
                0
            }
            _=>unreachable!()
        };
        op=step(op,handle as u64,stamp as u64,result).unwrap();
    }
