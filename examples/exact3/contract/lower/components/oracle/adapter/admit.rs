    let style_map:BTreeMap<_,_>=file.styles.iter().map(|s|(s.name.as_str(),s.attrs.as_slice())).collect();
    let (rows,spans,attrs,nodes)=admission_inputs(file,types,expanded,allow_frames,|a,b,c,d|{
        cl_ffi::ffi::cl_components_candidate(a,b,c,d).unwrap()!=0
    });
    let mut selected=vec![0;rows.len()/5];
    let mut metrics=[0;3];
    assert_eq!(cl_ffi::ffi::cl_components_prepare_with_expanded_tier(
        &rows,&spans,&attrs,nodes,&mut selected,&mut metrics).unwrap(),0);
    #[cfg(test)]
    {
        work.walks+=metrics[0] as usize;
        work.nodes+=metrics[1] as usize;
        work.foldings+=metrics[2] as usize;
    }
    let mut keep=BTreeSet::new();
    let mut framed_set=BTreeSet::new();
    for (c,k) in file.components.iter().skip(1).zip(selected) {
        if k!=0 {keep.insert(c.name.clone());}
        if k==2 {framed_set.insert(c.name.clone());}
    }
    if allow_frames {crate::components_frames::prune_nested_dag(file,&mut keep);}
