    let mut store=Vec::new();
    let mut rows=Vec::new();
    for (s,e,text) in replace {
        rows.extend([s as u32,e as u32,store.len() as u32,text.len() as u32]);
        store.extend(text.as_bytes());
    }
    for (s,e) in remove {
        rows.extend([s as u32,e as u32,0,0]);
    }
    let mut dst=vec![0;(source.len()+store.len()).min(u32::MAX as usize)];
    let n=k::web_data_apply_edits(source.as_bytes(),&store,&rows,&mut dst).unwrap();
    finish(dst,n)
}
