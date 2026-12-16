fn parse_preview_options(p: &PreviewDecl) -> (PreviewOptions, Vec<serde_json::Value>) {
    let mut state=[0;6];
    assert!(kpreview::cli_preview_default(&mut state).unwrap());
    let mut diags=Vec::new();
    for attr in &p.options {
        let (kind,bits,text)=match &attr.value {
            Expr::Number(x,_) => (0,x.to_bits(),""),
            Expr::Str(s,_) => (1,0,s.as_str()),
            Expr::Bool(b,_) => (2,*b as u64,""),
            _ => (3,0,""),
        };
        let key=kpreview::cli_preview_option(attr.name.as_bytes(),kind,bits,text.as_bytes(),&mut state).unwrap();
        if key!=0 {
            let mut dst=vec![0;attr.name.len().saturating_add(128).min(u32::MAX as usize)];
            let len=kpreview::cli_preview_message(key,attr.name.as_bytes(),&mut dst).unwrap();
            let message=std::str::from_utf8(&dst[..usize::try_from(len).unwrap()]).unwrap();
            diags.push(preview_diag(if key==7 {"preview-unknown-option"} else {"preview-invalid-option"},message,attr.span));
        }
    }
    (PreviewOptions {
        width:f32::from_bits(state[0] as u32),
        height:f32::from_bits(state[1] as u32),
        scheme:if state[2]==1 {"dark"} else {"light"}.into(),
        text_scale:f64::from_bits(state[3]),
        reduced_motion:state[4]!=0,
        now:f64::from_bits(state[5]),
    },diags)
}
