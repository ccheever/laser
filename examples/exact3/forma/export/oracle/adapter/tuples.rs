    let raw=refs::tape(&base);
    let input=refs::receive(|dst|laser_forma::forma_export_context_map(&raw,dst).unwrap());
    let mut table=vec![0;6*contexts.len()+3];
    let mut rows=vec![0;3*contexts.len()];
    let n=laser_forma::forma_export_tuples(&input,&mut table,&mut rows).unwrap();
    let tuples:Vec<(Modes,[String;2])>=rows[..3*n as usize].chunks_exact(3).map(|r|(
        contexts[r[0] as usize].1.clone(),
        [contexts[r[1] as usize].0.clone(),contexts[r[2] as usize].0.clone()]
    )).collect();
