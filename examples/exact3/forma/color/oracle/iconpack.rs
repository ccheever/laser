fn iconpack(icons:&[Token],tokens:&[Token])->Vec<u8>{
    let mut d=vec![0;8+32*(icons.len()+tokens.len())];
    d[..4].copy_from_slice(&(icons.len() as u32).to_le_bytes());
    d[4..8].copy_from_slice(&(tokens.len() as u32).to_le_bytes());
    for (i,t) in icons.iter().chain(tokens).enumerate(){
        let mut add=|s:&str|{
            let p=u32::try_from(d.len()).unwrap();
            d.extend((s.len() as u32).to_le_bytes());d.extend(s.as_bytes());p
        };
        for (j,n) in [add(&t.name.value),t.kind.as_deref().map_or(0,&mut add),add(&t.value.value),
                    t.whens.len() as u32,t.name.line,t.name.col,t.value.line,t.value.col].iter().enumerate(){
            let pos=8+i*32+j*4;d[pos..pos+4].copy_from_slice(&n.to_le_bytes())
        }
    }
    d
}
