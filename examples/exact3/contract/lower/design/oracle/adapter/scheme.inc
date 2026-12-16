    let (keys,rows,values)=super::design_packet::scheme_rows(&folding);
    let n=rows.len()/8;
    let mut texts:Vec<_>=folding.design.tokens.iter().take(n).map(|t|t.name.value.clone()).collect();
    texts.extend(folding.tokens.iter().take(n).flat_map(|t|t.values.iter().map(forma::Value::css)));
    let (spelling,first)=super::design_packet::keys(texts.iter().map(|v|(v.as_str(),0)));
    let mut selected=vec![0;3*n];
    let mut scratch=vec![0;2*keys as usize+selected.len()];
    let count=crate::ffi::cl_theme_scheme_job(0,app.try_into().unwrap(),keys,&rows,&values,&spelling,&mut scratch,&mut selected).unwrap();
    assert_ne!(count,u32::MAX);
    let text=|id:u32|texts[first[id as usize]].clone();
    selected[..count as usize*3].chunks_exact(3).map(|s|(text(s[0]),text(s[1]),s[2]!=0)).collect()
}
