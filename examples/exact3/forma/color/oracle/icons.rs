fn icons(){
    let cases=include!("../inputs/icons.rs");
    for s in cases {
        let mut out=vec![];
        match icon::source_probe(&s) {
            Err(m)=>{u(&mut out,1);out.extend(m.as_bytes())}
            Ok(parts)=>{u(&mut out,0);for p in parts {string(&mut out,p.as_deref().unwrap_or(""))}}
        }
        row(0,s.as_bytes(),&[],&out);
    }
    let mut designs=include!("../inputs/icon_designs.rs");
    for f in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"),"/tests/corpus")).unwrap(){
        let p=f.unwrap().path();
        if p.extension().is_some_and(|x|x=="forma"){
            let s=std::fs::read_to_string(p).unwrap();
            if s.contains("icons") || s.contains("icon("){designs.insert(s);}
        }
    }
    for s in designs {
        if let Ok(d)=parse(&s){ icon_rows(d.icons,d.tokens); }
    }
    let mut t=parse("forma x\nicons\n  x.y = icon(sf \"a\")\n").unwrap().icons.pop().unwrap();
    for name in ["icon.x","x","x.",".","a..b"]{
        t.name.value=name.into();
        for kind in [None,Some(""),Some("icon"),Some("color")] {
            t.kind=kind.map(String::from);
            for value in ["\u{2003}icon(","icon","icon(sf \"a\")"," ICON(","a"] {
                t.value.value=value.into();
                row(1,&iconpack(std::slice::from_ref(&t),&[]),&[],&(icon::misplaced(&t) as u32).to_le_bytes());
            }
        }
    }
    let mut seed=907u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>8) as usize};
    for _ in 0..42 {
        let mut icons=vec![];
        for j in 0..1+next()%17 {
            t.name.value=format!("i.{}",next()%9);
            t.name.line=j as u32+2;t.value.line=t.name.line+400;
            t.kind=[None,Some("icon".into()),Some("".into()),Some("bad".into())][next()%4].clone();
            t.value.value=match next()%5 {
                0=>"icon(sf \"abc\")".into(),1=>"icon(svg \"a.svg\")".into(),2=>"icon(sf \"!\")".into(),
                _=>format!(" i.{} ",next()%9)
            };
            icons.push(t.clone())
        }
        icon_rows(icons,vec![]);
    }
}
fn icon_rows(mut icons:Vec<Token>,tokens:Vec<Token>){
    let input=iconpack(&icons,&[]);
    let original=icons.clone();
    icon::aliased(&mut icons);
    let mut out=vec![];
    for (i,t) in icons.iter().enumerate(){
        let n=if original[i].value==t.value{i}else{original.iter().position(|p|p.value==t.value).unwrap()};
        u(&mut out,n as u32);
    }
    row(2,&input,&[],&out);
    let packet=iconpack(&icons,&tokens);
    let (list,errors)=icon::check(&icons,&tokens);
    let mut out=vec![];
    for item in list {
        let mut data=vec![];
        u(&mut data,item.written);string(&mut data,&item.name);
        for part in [item.sf,item.material,item.svg]{string(&mut data,part.as_deref().unwrap_or(""))}
        for n in [data.len() as u32+16,0,item.line,item.col] {u(&mut out,n)}
        out.extend(data);
    }
    for e in errors {
        let id=match e.id{"forma-duplicate"=>1,"forma-icon-name"=>2,"forma-kind"=>3,"forma-icon-axis"=>4,_=>panic!()};
        for n in [e.message.len() as u32+16,id,e.line,e.col] {u(&mut out,n)}
        out.extend(e.message.as_bytes());
    }
    row(3,&packet,&[],&out);
}
