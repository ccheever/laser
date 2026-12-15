async fn scripts(flow:&Flow,work:&mut crate::work::Work)->(Vec<Script>,usize){
    const TAGS:&[Script]=&[VALUES];
    let mut cells=crate::work::filled(work,[0u32;4],flow.cells.len()).await;
    let mut q=[0u32;520];
    for (i,c) in flow.cells.iter().enumerate(){
        loop {
            charge!(work);
            match engine_k::te_script_step(&mut q,cells.as_flattened_mut(),c.ch() as u32,flow.byte(i+1).try_into().unwrap()).unwrap(){
                0=>continue,1=>break,_=>panic!("script state")
            }
        }
    }
    for _ in 0..q[6]{charge!(work);}
    assert!(engine_k::te_script_finish(&q,cells.as_flattened_mut()).unwrap());
    (cells.into_iter().map(|c|TAGS[c[0]as usize]).collect(),q[2]as usize)
}
