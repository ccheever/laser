    let tier=cfg!(all(feature="tier2-text",exact_tier2_text));
    let mut flags=0;
    let mut op=crate::ah_k::ah_jni_launch(0,true,tier,flags).unwrap();
    let (mut url,mut nav,mut kept,mut ibc,mut measure,mut wake)=(None,None,None,None,None,None);
    loop {
        let ok=match op {
            0=>return 0,
            1=>{url=try_read_jstring(env,initial_url);url.is_some()}
            2=>{nav=read_byte_array(env,saved_nav);nav.is_some()}
            3=>{kept=read_byte_array(env,kept_bytes);kept.is_some()}
            4=>{
                ibc=read_byte_array(env,ibc_bytes);
                if let Some(bytes)=ibc.as_ref() {
                    flags=crate::ah_k::ah_jni_boot(require_ibc,kept.as_ref().unwrap().len() as u64,bytes.len() as u64,nav.as_ref().unwrap().len() as u64).unwrap();
                }
                ibc.is_some()
            }
            5=>{measure=JniMeasure::new(env,measurer);measure.is_some()}
            6=>{wake=JniWakeBox::new(env,wake_obj);wake.is_some()}
            #[cfg(not(all(feature="tier2-text",exact_tier2_text)))]
            7=>break,
            #[cfg(all(feature="tier2-text",exact_tier2_text))]
            8=>break,
            9=>{throw_refusal(env,"empty app.ibc bytecode");return 0}
            _=>unreachable!(),
        };
        op=crate::ah_k::ah_jni_launch(op,ok,tier,flags).unwrap();
    }
    let url=url.unwrap();
    let nav=nav.unwrap();
    let kept=(flags&1!=0).then_some(kept.unwrap());
    let ibc=(flags&2!=0).then_some(ibc.unwrap());
    let measure=measure.unwrap();
    let wake_box=wake;
