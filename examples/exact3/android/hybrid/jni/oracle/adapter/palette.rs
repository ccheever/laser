    use crate::ah_k::ah_jni_palette as step;
    let mut op=step(0,handle as u64,0).unwrap();
    let mut words=None;
    let mut refusal=None;
    loop {
        let result=match op {
            0|1=>return op as u8,
            2=>{
                words=read_int_array::<DYNAMIC_PALETTE_WORDS>(env,roles24,"dynamic-palette");
                words.is_some() as i32
            }
            3=>match (*(handle as *mut Session)).set_dynamic_palette(words.as_ref().unwrap()){
                Ok(changed)=>changed as i32,
                Err(e)=>{refusal=Some(e); -1}
            },
            4=>{throw_refusal(env,refusal.unwrap()); 0}
            _=>unreachable!()
        };
        op=step(op,handle as u64,result).unwrap();
    }
