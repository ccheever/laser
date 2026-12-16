use contract_syntax::{parse,scope::*,resolve_clock_timelines,implicit_notfound};
fn add(v:&mut Vec<u32>,xs:impl IntoIterator<Item=u32>){
    let start=v.len();v.push(0);v.extend(xs);v[start]=(v.len()-start-1).try_into().unwrap();
}
fn text(v:&mut Vec<u32>,s:&str){add(v,s.bytes().map(u32::from));}
fn vector(mode:u32,mut f:File){
    let mut before=Store::default();
    let root=f.pack(&mut before);
    let mut expected=vec![];
    let mut table=vec![];
    if mode==0 || mode==1{
        let lists=if mode==0 {
            let r=summary(&f);vec![r.bound,r.members_bound,r.called,r.sources]
        }else{
            vec![bindings(&mut f),Default::default(),calls(&mut f),sources(&mut f),type_names(&mut f)]
        };
        for (i,set) in lists.iter().enumerate(){
            for name in set.iter().collect::<std::collections::BTreeSet<_>>() {
                expected.push(i as u32);text(&mut expected,name);
            }
        }
    }else if mode==4 {
        expected.push(implicit_notfound(&f) as u32);
    }else{
        let mut s=Scope::default();
        for (kind,key,to) in [(Kind::Call,"helper","fn_1"),(Kind::Call,"Data","Data_2"),(Kind::Style,"Chip","Chip_2"),(Kind::Component,"App","First"),(Kind::Keyframes,"spin","rotate"),(Kind::Keyframes,"ease","fast"),(Kind::Timeline,"P","clock_1")]{
            table.extend([kind as u32,before.word(key),before.word(to),0]);
            s.names.insert((kind,key.to_string()),to.to_string());
        }
        let d=before.word("Data_2");table.extend([18,d,d,0]);
        std::sync::Arc::make_mut(&mut s.data_bindings).insert("Data_2".into());
        let res=if mode==2 {rescope(&mut f,&s)}else{resolve_clock_timelines(&mut f)};
        match res{
            Err(e)=>{
                expected.push(match e.id {"contract-timeline-quoted"=>1,"contract-timeline-unknown"=>2,"contract-animation-ambiguous"=>3,_=>panic!()});
                text(&mut expected,&e.message);
                expected.extend([e.span.line,e.span.col,e.span.end_col,e.span.source_id]);
            },
            Ok(())=>expected.push(0)
        }
        let mut after=Store::default();
        assert_eq!(f.pack(&mut after),root);
        for (i,r) in after.rows.chunks_exact(4).enumerate(){
            if matches!((r[0],r[1]),(58,1|7|10)|(59,0)|(39|24|29|31,0)){
                expected.extend([i as u32,r[1]]);
                text(&mut expected,after.text(after.field(i as u32,0)));
            }
        }
    }
    let mut v=vec![mode,root];
    add(&mut v,before.rows);
    add(&mut v,before.cells.into_iter().map(|x|x.try_into().unwrap()));
    add(&mut v,before.ranges);
    add(&mut v,before.edges);
    add(&mut v,before.bytes.into_iter().map(u32::from));
    add(&mut v,table);
    add(&mut v,expected);
    println!("{}",v.iter().map(|x|x.to_string()).collect::<Vec<_>>().join(" "));
}
fn main(){
    for src in include!("inputs.rs"){ vector(3,parse(src).unwrap()); vector(2,parse(src).unwrap()); }
    for src in [include_str!("summary.contract"),"component App\n  state a = helper(0)\n  view\n    canvas surface=draw(helper(a))\n","fn helper(x: number) -> number = x + 1\n","component App\n  view\n    text Data\n", "component App\n  view\n    text \"z\" class=Chip\n", "component App\n  view\n    text \"z\" animation-timeline=\" -exact-clock( P ) \"\n"]{
        for mode in 0..3{vector(mode,parse(src).unwrap());}
    }
    vector(3,parse("style s\n  animation-timeline=X\ncomponent App\n  view\n    text \"a\"\n").unwrap());
    for text in ["spin 1s, 2s 'spin'","\x01 ease","steps(\x01, end) spin","1s \x01 2s spin","ease ease","NONE, 'none', 'NONE'","spin \x01 Missing"]{
        let mut file=parse("component App\n  view\n    text \"x\" animation=\"x\"\n").unwrap();
        let Node::Element{attrs,..}=&mut file.components[0].view[0] else {panic!()};
        let mut parts=vec![];
        for (i,p) in text.split('\x01').enumerate(){
            if i!=0{parts.push(TemplatePart::Expr(Expr::Ident("Data".into(),Span::point(2,3))));}
            parts.push(TemplatePart::Text(p.into()));
        }
        attrs[0].value=Expr::Template(parts,Span::point(2,4));
        vector(2,file);
    }
    let src="routes nav:\n  home \"/\"\ncomponent App\n  view\n    main navigationKey=\"root\"\n      for e in stack(nav) key=e.id\n        column navigationKey=\"nested\"\n";
    for source in [src.replace("navigationKey","id"),src.replace("column navigationKey","if true\n          column navigationKey"),src.replace("column navigationKey","column id")]{
        vector(4,parse(&source).unwrap());
    }
    for list in ["stack(nav)","stack(other)","t.stack","stack(nav,nav)"]{
        let mut file=parse(&src.replace("stack(nav)",list)).unwrap();
        for pattern in ["/","/:id","/a\"b"]{
            file.routes.as_mut().unwrap().rows[0].pattern=pattern.into();
            vector(4,file.clone());
        }
        file.routes.as_mut().unwrap().rows[0].notfound=true;
        vector(4,file);
    }
}
