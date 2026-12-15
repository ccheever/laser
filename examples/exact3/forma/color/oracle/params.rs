fn param_rows(p:&params::Params,query:&[&str],calls:&[&str]){
    let data=param_packet(p,None);
    row(5,&data,&[],&(p.is_empty() as u32).to_le_bytes());
    let index=params::Index::new(p);
    for q in &p.list {
        row(4,q.full.as_bytes(),&[],&((q.full.len()-q.short().len()) as u32).to_le_bytes())
    }
    for name in query{
        let a=params::named(p,name);let b=index.named(p,name);
        assert_eq!(a,b);
        let id=match a{Ok(q)=>p.list.iter().position(|v|std::ptr::eq(v,q)).unwrap() as u32,
            Err(params::Unnamed::Unknown)=>u32::MAX,Err(params::Unnamed::Ambiguous)=>u32::MAX-1};
        row(6,&data,name.as_bytes(),&id.to_le_bytes());
    }
    for name in calls {
        let mut answer=vec![];
        for id in params::called(p,name){
            let k=p.list.iter().map(|q|q.full.rsplit_once('.').map(|(s,_)|s))
                .chain(p.components.iter().map(|s|Some(s.as_str()))).position(|s|s==Some(id)).unwrap();
            u(&mut answer,k as u32);u(&mut answer,id.len() as u32)
        }
        row(7,&data,name.as_bytes(),&answer);
    }
}
fn lay_row(p:&params::Params,d:&Design,op:u32){
    let after=if op==8 {params::defaults(d.clone())} else {params::laid(d,p)};
    let mut out=vec![];
    for (flag,items,offset,joined) in [(0u32,&after.tokens,d.tokens.len(),&p.joined),(1,&after.icons,d.icons.len(),&p.joined_icons)]{
        for t in &items[offset..] {
            if let Some(i)=joined.iter().position(|j|j==t){
                u(&mut out,flag);u(&mut out,i as u32);
            }else{
                u(&mut out,flag+2);
                for n in [t.name.line,t.name.col,t.value.line,t.value.col]{u(&mut out,n)}
                let override_id=d.params.iter().position(|e|e.name.line==t.name.line && e.name.col==t.name.col);
                if let Some(i)=override_id{assert_eq!(d.params[i].whens,t.whens)}else{assert!(t.whens.is_empty())}
                u(&mut out,override_id.map_or(0,|k|k as u32+1));
                string(&mut out,&t.name.value);
                string(&mut out,t.kind.as_deref().unwrap_or(""));
                string(&mut out,&t.value.value)
            }
        }
    }
    row(op,&param_packet(p,Some(d)),&[],&out);
}
fn parameters(){
    use params::{Param,Params};
    let param=|full:&str,default:&str|{
        let (file,short)=full.rsplit_once('#').unwrap();
        Param{token:format!("param.f{}.{short}",file.split('.').next().unwrap()),full:full.into(),kind:"length".into(),default:default.into(),from_design:false}
    };
    let mut p=Params{list:vec![param("a.contract#Card.inset","4px"),param("b.contract#Card.inset","6px"),
        param("a.contract#Row.gap","2px"),param("a.contract#Bar.gap","2px")],
        components:vec!["a.contract#Row".into(),"c.contract#Bar".into()],..Default::default()};
    let cases=include!("../inputs/param_designs.rs");
    param_rows(&p,&["Card.inset","b.contract#Card.inset","Row.gap","Row.nope","Bar.gap",""],&["Card","Row","Bar","Missing"]);
    param_rows(&Params::default(),&["","A.missing"],&[""]);
    let mut app=Params{list:vec![param("app.forma#Card.inset","1px"),param("app.forma#Card.edge","2px"),
            param("card.contract#Card.inset","3px"),param("pkg/theme.forma#Card.inset","4px")],..Default::default()};
    for q in &mut app.list[..2]{q.from_design=true}
    let joined=parse("forma t\ntheme\n  a = 2\n  b = 3\nicons\n  i.a = icon(sf \"x\")\n  i.b = icon(svg \"a.svg\")\n").unwrap();
    p.joined=joined.tokens;p.joined_icons=joined.icons;
    let mut icon=param("app.forma#Card.glyph","icon(sf \"default\")");
    icon.kind="icon".into();icon.from_design=true;
    let mut extra=app.clone();extra.list.push(icon);
    for text in cases{
        let d=parse(&text).unwrap();
        lay_row(&Params::default(),&d,8);
        for set in [&p,&app,&extra]{lay_row(set,&d,9)}
    }
    let mut unusual=Params{components:vec!["last#X".into(),"first#X".into(),"z#X".into(),"X".into(),"p#M".into(),"first#X".into()],..Default::default()};
    param_rows(&unusual,&["missing"],&["X","M",""]);
    for name in ["a#Single.a","a#Single.a","b#Foo.x","z#Foo.y","x#p#Mid.t","No.hash","plain","dot.","#",""]{
        unusual.list.push(Param{full:name.to_string(),token:name.to_string(),kind:"number".into(),default:"3".into(),from_design:false});
    }
    param_rows(&unusual,&["Single.a","Foo.x","a#Single.a","Mid.t","No.hash","plain","dot.","#",""],&["Foo","Single","No","Mid","X",""]);
    param_rows(&Params{components:vec!["A".into()],..Default::default()},&[],&["A"]);
    param_rows(&Params{list:vec![param("a#Z","0px")],components:vec![String::new()],..Default::default()},&["Z"],&[""]);
    for i in 0..3 {
        let mut q=Params::default();
        if i==0{q.joined=p.joined.clone()}else if i==1{q.joined_icons=p.joined_icons.clone()}else{q.list=vec![param("a#Z","1px")]}
        param_rows(&q,&["Z"],&["Z"])
    }
}
