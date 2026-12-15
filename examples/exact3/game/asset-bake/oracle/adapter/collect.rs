    let mut all=clips.iter().map(|c|("",c)).collect::<Vec<_>>();
    for (path,_,_,made) in &held{
        all.extend(made.clips.iter().map(|c|(path.as_str(),c)));
    }
    let (mut data,mut rows)=(vec![],vec![]);
    for &(_,clip) in &all{
        let b=simulation(std::slice::from_ref(clip),false);
        rows.extend([clip.id().0,data.len()as u64,b.len()as u64]);
        data.extend(b);
    }
    let mut order=vec![0;all.len()];
    let mut state=[0;2];
    let status=ab_bridge::ab_collect_clips(&data,&rows,clips.len()as u32,&mut order,&mut state).unwrap();
    if status==1{
        let path=all[state[0]as usize].0;
        return Err(vec![crate::gltf_motion::no("A-model-clip-name",path,
            "models give one clip name different simulation content").at(at(path),0)]);
    }
    assert_eq!(status,0);
    let clips=order[..state[0]as usize].iter().map(|i|all[*i as usize].1.clone()).collect();
    let work=Work{hashed:counts[0],decoded:counts[1],made:counts[2]};
    made_now.truncate(work.made as usize);
