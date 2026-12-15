fn state_projection(style:Option<&contract_syntax::StyleDecl>)->(u32,Vec<u8>,Vec<u32>){
    let mut names=Vec::new();
    let mut attrs=Vec::new();
    if let Some(style)=style{
        for a in &style.attrs{
            let v=a.value.span();
            attrs.extend([a.span.line,a.span.col,v.line,v.col,v.end_col,names.len().try_into().unwrap(),a.name.len().try_into().unwrap()]);
            names.extend(a.name.bytes());
        }
    }
    (style.map_or(0,|s|s.span.line),names,attrs)
}
