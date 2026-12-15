let before_pages=child.pages_copied();
let mut state=[0,0,0,INITIAL,PRIOR,before_pages,budget.horizon_ticks as u64,SAMPLES,PAGES,PAR];
let mut samples=Vec::new();
let mut ok=true;
let mut failure=None;
let branch_truncated=loop {
    match port_ffi::fs_resume(&mut state,&offsets,&order,child.pages_copied(),ok).unwrap() {
        1=>{
            let event=&sorted[order[state[2] as usize] as usize].event;
            failure=child.input(event.clone()).err();
            ok=failure.is_none();
        }
        2=>{child.step(1);},
        3=>{
            let sample=sample_pos(&child.world());
            ok=sample.is_some();
            if let Some(pos)=sample {samples.push((child.tick(),pos));}
        }
        4=>break false,5=>break true,
        6=>return Err(format!("foresight input refused: {}",failure.unwrap())),
        _=>unreachable!()
    }
};
