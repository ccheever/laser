    let mut cells=crate::work::collect(work,seq.iter().map(|&i|
        [types[i] as u32,original[i] as u32,chars[i] as u32,0,0])).await;
    let mut state=[0u32;16];
    state[2]=initial as u32;
    state[3]=eos as u32;
    state[4]=direction(level) as u32;
    let count=u32::try_from(cells.len()).unwrap();
    loop {
        let budget=if work.can_wait_for_shaping {256-u32::from(work.steps)} else {u32::MAX};
        let spent=engine_k::te_seq_run(&mut state,cells.as_flattened_mut(),count,budget).unwrap();
        let spent=u32::try_from(spent).unwrap();
        if work.due_chunk(spent as usize){crate::work::checkpoint().await}
        if spent<budget {break}
    }
    cells.into_iter().map(|v|TE_CLASSES[v[0] as usize]).collect()
}
