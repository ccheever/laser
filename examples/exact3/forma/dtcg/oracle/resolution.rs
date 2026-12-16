fn resolve_cases(items:Vec<(&str,&str,Value)>,ops:&[(u32,&str)]){
    use crate::import::dtcg::{sample_resolution,Def};
    let mut defs:Vec<Def>=items.into_iter().map(|(p,t,value)|Def{
        path:p.into(),file:"tokens".into(),value,
        ty:(t!="-").then(||t.to_owned()),refused:(p=="rejected").then(||"explicit refusal".into())
    }).collect();
    defs.sort_by(|a,b|a.path.cmp(&b.path));
    let names:std::collections::BTreeMap<_,_>=defs.iter().filter(|d|d.path!="collision")
        .map(|d|(d.path.clone(),format!("source.{}",d.path))).collect();
    let mut s=vec![];
    u(&mut s,defs.len() as u32);
    s.resize(4+8*defs.len(),0);
    for (i,d) in defs.iter().enumerate(){
        let at=4+i*8;
        let off=s.len() as u32;
        definition(&mut s,d);
        let named=names.get(&d.path).map(|n|field(&mut s,n)).unwrap_or(0);
        s[at..at+4].copy_from_slice(&off.to_le_bytes());
        s[at+4..at+8].copy_from_slice(&named.to_le_bytes());
    }
    let (_,out)=sample_resolution(&defs,&names,ops,100000);
    let cost=u64::from_le_bytes(out[out.len()-8..].try_into().unwrap());
    let mut limits=vec![0,1,2,3,8,14,15,25,32,cost/2,cost.saturating_sub(1),cost,100000];
    limits.sort();
    limits.dedup();
    for limit in limits {
        let (x,reply)=sample_resolution(&defs,&names,ops,limit);
        wire(18,&s,&x,&reply);
    }
}

fn resolve_inputs(){
    use serde_json::json as j;
    let colours=vec![
        ("a","-",j!("{a.b}")),("a.b","-",j!({"$ref":"#/a/c/$value"})),
        ("a.c","color",j!("#343434")),("b","-",j!("{a.c}")),("d","color",j!("{collision}")),
        ("collision","-",j!("red")),("e","-",j!("currentcolor")),("f","color",j!("garbage")),
        ("purple","color",j!({"colorSpace":"srgb","components":[1,0,1],"alpha":0.5,"hex":"#330044"})),
        ("fallback","color",j!({"colorSpace":"lab","components":[],"hex":"#678899"})),
        ("no","-",j!(1)),("noAlias","-",j!("{no}")),("zz","-",j!("{x}")),
        ("reject","-",j!("{rejected}")),("rejected","color",j!("#123456")),
        ("part","-",j!({"$ref":"#/a/c/$value/alpha"})),("","-",j!("#f00")),
    ];
    for ops in [
        vec![(0,"a"),(0,"a.b"),(0,"a.c"),(2,"a"),(2,"a"),(2,"a.c"),(2,"a.b"),(2,"b")],
        vec![(2,"a.c"),(2,"a.b"),(2,"a"),(2,"d"),(2,"collision"),(0,"d"),(2,"d"),(2,"")],
        vec![(2,"f"),(2,"e"),(2,"noAlias"),(2,"no"),(2,"noAlias"),(2,"reject"),(2,"rejected"),(2,"part")],
        vec![(2,"purple"),(2,"fallback"),(2,"purple"),(2,"fallback"),(2,"missing"),(2,"zz"),(2,"zz")],
        vec![(1,"a"),(1,"zz"),(1,"missing"),(1,"reject"),(1,"part"),(1,"collision"),(1,"fallback")],
        vec![(0,"a.c"),(0,"a"),(0,"a.b"),(0,"reject"),(0,"part"),(0,"zz"),(0,""),(0,"f"),(0,"missing")],
    ]{ resolve_cases(colours.clone(),&ops); }
    let cycle=vec![("outer","-",j!("{a}")),("a","-",j!("{b}")),("b","-",j!("{c}")),
        ("c","-",j!("{a}")),("self","-",j!("{self}")),("deep","-",j!({"x":[{"c":"{deep}"}]})),("nested","-",j!("{deep}"))];
    for op in 0..=2{
        resolve_cases(cycle.clone(),&[(op,"outer"),(op,"b"),(op,"c"),(op,"self"),(op,"a"),(op,"outer"),(op,"deep"),(op,"nested")]);
    }
    let composite=vec![
        ("x","dimension",j!({"unit":"px","value":4})),("xx","-",j!("{x}")),("slash/name","-",j!(2)),
        ("list","fontFamilies",j!(" 'Open Sans' , \"Inter\", '' ,serif,")),("single","fontFamily",j!("A, B")),
        ("stack","-",j!("{list}")),("wrapped","fontFamily",j!("{list}")),
        ("obj","shadow",j!({"a":"{x}","b":"{x}","c":[1,true,null,{"$ref":"#/slash~1name"},["{xx}"]]})),
        ("type","typography",j!({"1":"{list}","2":"{single}","3":"{stack}","4":"{wrapped}","5":{},"6":[]})),
        ("bad","-",j!([{"$ref":"#/x/$value/amount"}])),("sibling","-",j!([{"$ref":"#/x","y":"{x}"}])),
        ("gone","-",j!({"x":"{missing}"})),("inner","-",j!(["{obj}","{type}"])),
    ];
    for path in ["x","xx","obj","type","bad","gone","sibling","inner","stack"]{
        resolve_cases(composite.clone(),&[(1,path),(0,path),(1,path)]);
    }
    for count in [511,512] {
        let mut v=Value::Null;
        for _ in 0..count{v=Value::Array(vec![v]);}
        resolve_cases(vec![("depth","-",v)],&[(1,"depth")]);
    }
    let names:Vec<String>=(0..=258).map(|i|format!("x{i:03}")).collect();
    let chain:Vec<_>=names.iter().enumerate().map(|(i,name)|if i==258{
        (name.as_str(),"color",j!("#123"))
    }else{(name.as_str(),"-",j!(format!("{{{}}}",names[i+1]))) }).collect();
    resolve_cases(chain,&[(0,"x000"),(0,"x111"),(1,"x000"),(2,"x000"),(1,"x002"),(1,"x003"),(2,"x002")]);
}
