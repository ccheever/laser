fn network_run(op: u32, mut value: u32, mut ask: Option<impl FnOnce()->bool>) -> u32 {
    let mut phase=0;
    let mut observed=0;
    loop {
        let command=seam_k::seam_local_network_step(op,phase,value,observed).unwrap();
        let arg=command as u8;
        observed=match command>>8 {
            0 => return arg.into(),
            1 => ask.take().unwrap()() as u32,
            2 => { value=arg.into(); PROMPTS.store(arg!=0,Ordering::Release); 0 },
            3 => FACT.swap(arg,Ordering::AcqRel) as u32,
            4 => PROMPTS.load(Ordering::Acquire) as u32,
            5 => FACT.load(Ordering::Acquire) as u32,
            _ => unreachable!(),
        };
        phase+=1;
    }
}
