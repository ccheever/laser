fn engine_case(input:&[(&str,&str,u8)]){
    use import::engine::{self as e,Fate::*};
    let mut themes=vec!["z".to_string(),"x".to_string(),"other".to_string()];
    if input.iter().any(|d|d.2>=64){themes[2].clear()}
    let decls:Vec<e::Decl>=input.iter().map(|(name,value,mask)|{
        let mut targets=vec![];
        for i in 0..8{
            if mask&(1<<i)!=0{targets.push((if i<2{None}else{Some(themes[i/2-1].clone())},i%2==1))}
        }
        ("root".to_string(),format!("--{name}"),value.to_string(),targets)
    }).collect();
    let candidate=|v:&str|(!v.starts_with("--_")).then(||format!("c.{}",v[2..].to_lowercase()));
    let calls=std::cell::RefCell::new(Vec::new());
    let names=e::name(&decls,|v|{calls.borrow_mut().push(v.to_owned());candidate(v)});
    let index=|v:&str|decls.iter().position(|d|d.1==v).unwrap() as u32;
    let mut proposed=vec![None;decls.len()];
    let mut vars=vec![];let mut taken=vec![];
    let mut order=vec![];
    for (i,d) in decls.iter().enumerate(){
        let j=index(&d.1);
        u(&mut vars,j);
        if i as u32==j{
            order.push(d.1.clone());
            proposed[i]=candidate(&d.1);
            if let Some(first)=names.collided.get(&d.1){u(&mut taken,index(first));continue}
            if names.names.contains_key(&d.1){u(&mut taken,j);continue}
        }
        u(&mut taken,u32::MAX)
    }
    assert_eq!(order,calls.into_inner());
    let s=xwire::declarations(&decls,None,&proposed,&[]);
    row(20,&s,&[],&vars);row(21,&s,&[],&taken);
    let lit=|v:&str|v.starts_with('#').then(||v.to_uppercase());
    let colors:Vec<_>=decls.iter().map(|d|lit(&d.2)).collect();
    let s=xwire::answers(xwire::declarations(&decls,Some(&names),&[],&themes),&colors);
    let (tokens,fates)=e::assemble(&decls,&names,&themes,&lit);
    let mut want=vec![];
    u(&mut want,tokens.len() as u32);
    for t in tokens{
        string(&mut want,&t.name);string(&mut want,&t.value);u(&mut want,t.whens.len() as u32);
        for (w,v) in t.whens{string(&mut want,&w[0].1);string(&mut want,&v)}
    }
    u(&mut want,fates.len() as u32);
    for f in fates{
        match f{
            Mapped=>u(&mut want,0),
            Collided(name)=>{u(&mut want,1);string(&mut want,&name)}
            Superseded=>u(&mut want,2),NotColour=>u(&mut want,3),Aux=>u(&mut want,4),Deep=>u(&mut want,5),
            Unresolved((theme,dark))=>{u(&mut want,6);u(&mut want,dark as u32);opt(&mut want,&theme)}
        }
    }
    row(22,&s,&[],&want)
}
fn engine_cases(){
    engine_case(&[]);
    engine_case(&[("v","#abc",1),("v","#eee",64),("a","var(--v)",128)]);
    engine_case(&[("a","#abc",0),("b","var(--a)",1),("A","#fff",2),("_","?",0)]);
    engine_case(&[("a","#a",1),("a","#b",1),("A","#c",2),("a","#b",4),("a","#d",32),("b","#b",2),("c","#c",8)]);
    engine_case(&[("x","#abc",63),("x","#123",2),("y","#abc",12),("y","#111",48),("z","#eee",2)]);
    engine_case(&[("z","var(--x)",1),("x","var(--y)",1),("y","var(--z)",1),("u","var(--u)",4),("a","var(--b)",2)]);
    engine_case(&[("a"," var( --b ) ",1),("b","#abc",1),("a","#aaa",2),("b","var(--a)",2),("c","var(--a)",3)]);
    engine_case(&[("a","var(--b)",1),("b","#b",1),("b","var(--c)",4),("c","#c",4),("c","var(--a)",16),("a","#f",16)]);
    engine_case(&[("a","var(--_b)",63),("_b","var(--c)",1),("c","#cc",3),("d","var(--a)",1),("D","bad",1),("e","var(--D)",1)]);
    engine_case(&[("a","var(--b)",8),("c","var(--b)",32),("b","#0",1),("b","#d",2),("b","#z",4)]);
    engine_case(&[("a","#a",5),("a","bad",8),("b","var(--a)",1),("c","var(--b)",1),("d","var(--c)",4)]);
    engine_case(&[("a","#a",1),("a","?",2),("z","#z",1),("z","?",4),("q","var(--a)",16),("q","var(--z)",1),("y","var(--q)",1)]);
    engine_case(&[("x","#x",4),("x","?",3),("y","#y",1),("y","?",60),("z","var(--x)",1)]);
    let names=["a","b","c","d","e","A","_f","É"];
    let values=["#00","#ab","var(--a)","var(--b)","var(--c)","var(--d)","var(--_f)","?","var(--A)"];
    let mut seed=321u32;
    let mut pick=|n:usize|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);((seed>>8) as usize)%n};
    for _ in 0..26{
        let sample:Vec<_>=(0..10).map(|_|(names[pick(8)],values[pick(9)],pick(64) as u8)).collect();
        engine_case(&sample)
    }
}
