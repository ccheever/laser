fn parse_preview_options(p: &PreviewDecl) -> (PreviewOptions, Vec<serde_json::Value>) {
    let mut state=[0;6];
    let mut attrs=Vec::new();
    let mut text=Vec::new();
    let mut bits=Vec::new();
    for a in &p.options {
        let (kind,value,s)=match &a.value {
            Expr::Number(x,_) => (0,x.to_bits(),""),
            Expr::Str(s,_) => (1,0,s.as_str()),
            Expr::Bool(b,_) => (2,*b as u64,""),
            _ => (3,0,""),
        };
        text.extend_from_slice(a.name.as_bytes());
        attrs.push(text.len().try_into().unwrap());
        text.extend_from_slice(s.as_bytes());
        attrs.extend([text.len().try_into().unwrap(),kind]);
        bits.push(value);
    }
    let mut issues=vec![0;attrs.len()];
    let mut scratch=vec![0;128];
    let mut messages=vec![0;128];
    let n=loop {
        let n=koptions::cli_preview_parse(&text,&attrs,&bits,&mut state,&mut issues,
                                           &mut scratch,&mut messages).unwrap();
        if n!=-1 { break usize::try_from(n).unwrap(); }
        let next=messages.len().saturating_mul(2).min(u32::MAX as usize);
        assert!(next>messages.len());
        messages.resize(next,0);
        scratch.resize(next,0);
    };
    let mut start=0;
    let diags=issues.chunks_exact(3).take(n).map(|row|{
        let end=row[2] as usize;
        let message=std::str::from_utf8(&messages[start..end]).unwrap();
        start=end;
        let code=["preview-invalid-option","preview-unknown-option"][row[1] as usize];
        preview_diag(code,message,p.options[row[0] as usize].span)
    }).collect();
    (PreviewOptions {
        width:f32::from_bits(state[0] as u32),
        height:f32::from_bits(state[1] as u32),
        scheme:if state[2]==1 {"dark"} else {"light"}.into(),
        text_scale:f64::from_bits(state[3]),
        reduced_motion:state[4]!=0,
        now:f64::from_bits(state[5]),
    },diags)
}
