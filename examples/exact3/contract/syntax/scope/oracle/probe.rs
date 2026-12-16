use contract_syntax::{*,scope::*};
use std::collections::{BTreeSet,HashSet};
use std::sync::Arc;
use std::fmt::Write;
use std::hint::black_box;

fn ordered(a:HashSet<String>)->BTreeSet<String>{a.into_iter().collect()}
const KINDS:[Kind;7]=[Kind::Component,Kind::Call,Kind::Style,Kind::Decoration,Kind::Atom,Kind::Keyframes,Kind::Timeline];
fn scope()->Scope {
    let mut s=Scope::default();
    s.unit=1;
    for kind in KINDS{
        for name in ["App","Card","Item","Chip","helper","fetchItems","saveItem","p","P","spin","ease","linear","A","B","action","path","Data","pending","formatId","T","Home"]{
            s.names.insert((kind,name.into()),format!("z{name}"));
        }
        for name in ["x","z","Missing","unknown","time","Other","X","Here","t"]{
            Arc::make_mut(&mut s.elsewhere).insert((kind,name.into()),Elsewhere{file:"other".into(),unit:if name=="Here"{1}else{0},declared:name.into(),declaring:vec![0]});
        }
    }
    s.shapes=Arc::new(["zItem","zaction","zpath"].map(String::from).into());
    s.modules=Arc::new(["zfetchItems","zsaveItem"].map(String::from).into());
    s.data_bindings=Arc::new(["zData","x"].map(String::from).into());
    s.builtin_types=Arc::new(["X"].map(String::from).into());
    for name in ["helper","Item","T"]{
        Arc::make_mut(&mut s.foreign_shapes).insert(name.into(),vec![(0,"a".into()),(2,"b".into()),(1,"c".into())]);
    }
    s
}
fn probe(f:&File,callback:bool)->String{
    let mut result=String::new();
    let sum=summary(f);
    for set in [sum.bound,sum.members_bound,sum.called,sum.sources,bindings(&mut f.clone()),calls(&mut f.clone()),sources(&mut f.clone()),type_names(&mut f.clone())]{write!(result,"{:?}",ordered(set)).unwrap();}
    for c in f.components.iter().chain(&f.members) {
        let mut cmds=vec![];
        let names=component_sources_with_commands(&mut c.clone(),|name|cmds.push(name.to_string()));
        assert_eq!(names,component_sources(&mut c.clone()));
        write!(result,"{:?} {cmds:?}",ordered(names)).unwrap();
    }
    let mut s=scope();
    if callback{s.roster=Some(|word|word=="Missing");}
    let mut g=f.clone();
    let status=rescope(&mut g,&s);
    write!(result,"{status:?} {:?} {:?} {g:?}",s.missing.borrow(),s.refused.borrow()).unwrap();
    for own in [true,false]{
        let mut g=f.clone();
        let err=if own{resolve_clock_timelines(&mut g)}else{resolve_clock_timelines_in(&mut g,&[("P".to_owned(),"Longer".to_owned()),("time".into(),"m".into())].into())};
        write!(result,"{err:?} {g:?}").unwrap();
    }
    write!(result,"{}",implicit_notfound(f)).unwrap();
    if implicit_notfound(f){write!(result,"{:?}",inline(f)).unwrap();}
    result
}
fn word(data:&mut &[u8])->u32{
    let (a,b)=data.split_at(4);*data=b;u32::from_le_bytes(a.try_into().unwrap())
}
fn corpus(){
    let bytes=std::fs::read("inputs.bin").unwrap();
    let mut data=&bytes[..];
    let mut inputs=0;
    let mut trees=0;
    while !data.is_empty(){
        let len=word(&mut data);
        let (_line,_col,id)=(word(&mut data),word(&mut data),word(&mut data));
        let (src,rest)=data.split_at(len as usize);data=rest;
        inputs+=1;
        let f=match parse_source_partial_raw(std::str::from_utf8(src).unwrap(),id){
            Ok(f)=>f,Err(p)=>{let Some(f)=p.file else {continue};*f}
        };
        println!("{} {}",inputs,probe(&f,false));
        trees+=1;
    }
    eprintln!("inputs {inputs} trees {trees}");
}
const ROUTES:&str="routes nav:\n  home \"/\"\ncomponent App\n  view\n    main navigationKey=\"root\"\n      for e in stack(nav) key=e.id\n        column navigationKey=\"nested\"\n";
const CLOCK:&str="timeline P\ncomponent App\n  view\n    text \"a\" animation-timeline=P\n";
fn bench(){
    let f=parse(CLOCK).unwrap();
    let n=10000;
    let start=std::time::Instant::now();
    for _ in 0..n{
        let mut g=black_box(&f).clone();
        resolve_clock_timelines(&mut g).unwrap();
        black_box(g);
    }
    println!("{}",start.elapsed().as_nanos());
}
fn main(){
    match std::env::args().nth(1).as_deref(){
        Some("generated")=>return generated(std::env::args().nth(2).unwrap().parse().unwrap()),
        Some("corpus")=>return corpus(),Some("bench")=>return bench(),_=>{}
    }
    large_units();
    for (first,tab) in [("/a","/b"),("/a","/b/:id"),("/a/:id","/b"),("/a","/b:")]{
        let src=ROUTES.replace("home \"/\"",&format!("home \"{first}\"\n  tab tabx \"{tab}\""));
        println!("{}",probe(&parse(&src).unwrap(),false));
    }
    for key in ["AUTO","auto","REVERT-LAYER","revert-layer","revert-layerx"] {
        let src=format!("timeline {key}\ncomponent App\n  view\n    text \"a\" animation-timeline=\"{key}\"\n");
        println!("{}",probe(&parse(&src).unwrap(),false));
    }
    for time in ["1.000000000000000000000000000000001s","1s","4.94e-324s","1e309ms"]{
        let src=format!("component App\n  view\n    text \"a\" animation=\"{time} spin\"\n");
        println!("{}",probe(&parse(&src).unwrap(),false));
    }
    let s=scope();
    for kind in KINDS{
        println!("{}",kind.what());
        for name in ["Other","Here","App","Item","helper","absent"]{
            println!("{:?} {:?}",s.elsewhere(kind,name),s.foreign_shape(name));
        }
    }
    for source in [ROUTES,CLOCK,include_str!("summary.contract"),"component App\n  view\n    text \"x\" animation-timeline=\" P \"\n","style s\n  animation-timeline=X\ncomponent App\n  view\n    text \"a\"\n","fn helper(x: T) -> Item = helper(x)\n","component App\n  view\n    text \"a\" animation=\"1s spin\"\n"]{
        let f=parse(source).unwrap();
        if source==ROUTES{assert!(implicit_notfound(&f));assert!(format!("{:?}",inline(&f).unwrap()).contains("Go Home"));}
        println!("{}",probe(&f,true));
    }
    let sp=Span::at(3,5,8,2);
    let mut f=parse(ROUTES).unwrap();
    for input in ["stack(nav)","stack(other)","t.stack","stack(nav,nav)"]{
        for body in ["column navigationKey=\"nested\"","column\n          text \"x\" navigationKey=\"nested\"","if true\n          column navigationKey=\"nested\"","text \"no\""]{
            let src=ROUTES.replace("stack(nav)",input).replace("column navigationKey=\"nested\"",body);
            let mut r=parse(&src).unwrap();
            for pattern in ["/","/:id","/a\"b"]{
                r.routes.as_mut().unwrap().rows[0].pattern=pattern.into();
                println!("{}",probe(&r,false));
            }
        }
    }
    f.routes.as_mut().unwrap().rows[0].notfound=true;
    println!("{}",probe(&f,false));
    let mut sample=parse(CLOCK).unwrap();
    let base=sample.components[0].view[0].clone();
    for (name,values) in [
        ("animation",vec!["spin 1s, 2s 'spin'","\x01 ease","steps(\x01, end) spin","1s \x01 2s spin","ease ease","NONE, 'none', 'NONE'","spin \x01 Missing"]),
        ("animation-name",vec!["spin, ease, Missing"," 'spin' \x01 foo"]),
        ("animationTimeline",vec![" -exact-clock( P ) ","-exact-clock(X)","-exact-clock(no)","\u{3000}P "]),
    ]{
        for text in values{
            let mut node=base.clone();
            let Node::Element{attrs,..}=&mut node else {panic!()};
            let a=&mut attrs[0];
            a.name=name.into();
            let mut parts=vec![];
            for (i,p) in text.split('\x01').enumerate(){
                if i!=0{parts.push(TemplatePart::Expr(Expr::Ident("Data".into(),sp)));}
                parts.push(TemplatePart::Text(p.into()));
            }
            a.value=Expr::Template(parts,sp);
            sample.components[0].view=vec![node];
            println!("{}",probe(&sample,true));
        }
    }
    for word in STATUS_CALLS.iter().copied().chain(["path","t","formatId","helper","Missing","Other","Here","Data"]){
        let mut node=base.clone();
        let Node::Element{attrs,..}=&mut node else {panic!()};
        attrs[0].value=Expr::Call(word.into(),vec![Expr::Ident("x".into(),sp)],sp);
        sample.components[0].view=vec![node];
        println!("{}",probe(&sample,true));
    }
}

fn large_units(){
    let mut s=Scope::default();
    let top=usize::MAX;
    let low=u32::MAX as usize;
    Arc::make_mut(&mut s.elsewhere).insert((Kind::Call,"Other".into()),Elsewhere{
        file:"large".into(),unit:top,declared:"Other".into(),declaring:vec![top,low]});
    Arc::make_mut(&mut s.foreign_shapes).insert("Other".into(),vec![(low,"low".into()),(top,"high".into())]);
    let owners=Arc::make_mut(&mut s.foreign_shapes).get_mut("Other").unwrap();
    owners.extend((0..2050).map(|_|(top,"newest".into())));
    s.names.insert((Kind::Call,"unrelated".to_owned()),"x".repeat(1<<20));
    for unit in [low-1,low,low+1,top]{
        s.unit=unit;
        let mut f=parse("component App\n  view\n    text Other()\n").unwrap();
        rescope(&mut f,&s).unwrap();
        println!("{unit} {:?} {:?} {:?}",s.elsewhere(Kind::Call,"Other"),s.foreign_shape("Other"),s.missing.borrow());
        s.missing.borrow_mut().clear();
    }
}

fn generated(n:usize){
    use std::io::Write as _;
    let mut out=std::io::BufWriter::new(std::io::stdout().lock());
    let mut f=parse(CLOCK).unwrap();
    let mut s=Scope::default();
    for word in ["spin","ease","none","NONE","pulse","steps","項","linear","infinite"]{
        s.names.insert((Kind::Keyframes,word.into()),format!("new_{word}"));
    }
    for kind in [Kind::Keyframes,Kind::Timeline]{
        Arc::make_mut(&mut s.elsewhere).insert((kind,"other".into()),Elsewhere{
            file:"outside".into(),unit:1,declared:"other".into(),declaring:vec![1]});
    }
    s.names.insert((Kind::Timeline,"P".into()),"Q".into());
    let sp=Span::point(3,5);
    let mut seed=0x9ceb7451u32;
    let pieces=["","spin","pulse","none","NONE","linear","0","1s","-1ms","2.1e-10s","infinite","ease","other","項","'none'","'NONE'","steps(2, end)","(\n",")","\x01","\x01ms","steps(\x01, end)","\t","\u{3000}","\0","\r\n","'spin'","\x01\x01","ease-in-out"];
    let times=["P"," Q ","other","none","\u{2002}P\n","-exact-clock( P )","-exact-clock()","-exact-clock(other)","-exact-clock(P","-exact-clock(\x01)"];
    let mut count=0;
    for _ in 0..n{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let case=seed;
        let key=["animation","animation-name","animation-timeline","animationTimeline"][(seed>>30) as usize];
        let mut text=String::new();
        if key.starts_with("animation-t") || key=="animationTimeline"{
            text.push_str(times[(seed as usize>>5)%times.len()]);
        }else{
            for j in 0..(1+(case>>12)%6){
                seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                if j!=0{text.push_str([" ",","," , ","  "][(seed>>30) as usize]);}
                text.push_str(pieces[(seed as usize>>7)%pieces.len()]);
            }
        }
        let value=if case&3==0 {
            Expr::Str(text.clone(),sp)
        }else if case&3==1 && key!="animation" && key!="animation-name" {
            Expr::Ident(text.clone(),sp)
        }else{
            let mut parts=vec![];
            for (i,p) in text.split('\x01').enumerate(){
                if i!=0{parts.push(TemplatePart::Expr(Expr::Ident("x".into(),sp)));}
                parts.push(TemplatePart::Text(p.into()));
            }
            Expr::Template(parts,sp)
        };
        let Node::Element{attrs,..}=&mut f.components[0].view[0] else {unreachable!()};
        attrs[0].name=key.to_owned();
        attrs[0].value=value;
        let renamed=rescope(&mut f,&s);
        let resolved=resolve_clock_timelines(&mut f);
        let Node::Element{attrs,..}=&f.components[0].view[0] else {unreachable!()};
        writeln!(out,"{case} {key} {text:?} {renamed:?} {resolved:?} {:?} {:?}",attrs[0].value,s.missing.borrow()).unwrap();
        s.missing.borrow_mut().clear();
        count+=1;
    }
    out.flush().unwrap();
    eprintln!("generated {count}");
}
