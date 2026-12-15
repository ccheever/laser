    let (keys,rows,values)=super::design_packet::scheme_rows(&folding);
    let mut selected=vec![0;3*folding.tokens.len()];
    let mut scratch=vec![0;2*keys as usize+selected.len()];
    let n=crate::ffi::cl_theme_one_scheme_tokens(app.try_into().unwrap(),keys,&rows,&values,&mut scratch,&mut selected).unwrap();
    assert_ne!(n,u32::MAX);
    let flat:Vec<_>=folding.tokens.iter().flat_map(|t|&t.values).collect();
    selected[..n as usize*3].chunks_exact(3).map(|s|{
        let name=folding.design.tokens[s[0] as usize].name.value.clone();
        (name,flat[s[1] as usize].css(),s[2]!=0)
    }).collect()
}
