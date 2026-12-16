    let mut texts=vec![String::new()];
    let mut lengths=Vec::new();
    for t in &folding.tokens {
        texts.push(t.name.clone());
        texts.extend(t.values.iter().map(forma::Value::css));
        lengths.push(t.values.len());
    }
    let (ids,first)=design_packet::keys(texts.iter().map(|v|(v.as_str(),0)));
    let mut meta=Vec::new();
    let mut css=Vec::new();
    let mut pos=1;
    for (t,n) in folding.tokens.iter().zip(lengths) {
        css.extend_from_slice(&ids[pos+1..pos+1+n]);
        meta.extend([ids[pos],t.kind as u32,u32::try_from(css.len()).unwrap()]);
        pos+=1+n;
    }
    let mut selected=vec![0;2*folding.tokens.len()];
    let mut distinct=vec![0;css.len()];
    let count=crate::ffi::cl_theme_lint_measures(0,&meta,&css,&mut selected,&mut distinct).unwrap();
    assert_ne!(count,u32::MAX);
    let mut start=0;
    cx.measures=selected[..count as usize*2].chunks_exact(2).map(|row|{
        let t=&folding.tokens[row[0] as usize];
        let end=row[1] as usize;
        let values=distinct[start..end].iter().map(|&id|texts[first[id as usize]].clone()).collect();
        start=end;
        (t.name.clone(),t.kind,values)
    }).collect();
