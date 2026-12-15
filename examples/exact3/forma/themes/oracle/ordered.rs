pub(crate) fn ordered(entries:&[twire::Entry],first:usize,kept:&[usize],gone:&[(usize,String)],shadow:&std::collections::HashSet<String>,typed:&[usize],redefined:&[(String,String)],errors:&[import::Unmapped],decls:&[import::engine::Decl],keys:&std::collections::HashSet<String>){
    let data=twire::sheet(entries,first);
    let mut b=vec![];
    for (i,why) in gone{u(&mut b,*i as u32+1);string(&mut b,why)}
    u(&mut b,0);for &i in kept{u(&mut b,i as u32)}
    row(34,&data,&[],&b);
    let mut b=vec![];
    u(&mut b,shadow.len() as u32);
    let mut seen=std::collections::HashSet::new();
    for (i,e) in entries.iter().enumerate(){
        if shadow.contains(&e.2)&&seen.insert(&e.2){u(&mut b,i as u32)}
    }
    let mut later=errors.iter();
    for i in kept.iter().copied().chain((0..entries.len()).filter(|&i|entries[i].4&8==0)){
        let e=&entries[i];
        if typed.contains(&i){u(&mut b,i as u32+1);u(&mut b,0)}
        else if let Some(err)=errors.iter().find(|x|x.block==e.1){
            assert_eq!(&later.next().unwrap().block,&err.block);
            u(&mut b,i as u32+1);
            u(&mut b,if redefined.iter().any(|(_,label)|label==&e.1){2}else{1});
            string(&mut b,&err.why)
        }
    }
    assert!(later.next().is_none());u(&mut b,0);
    for (label,_,_,targets) in decls{
        u(&mut b,label.parse().unwrap());
        u(&mut b,targets.iter().map(|(_,dark)|if *dark{2}else{1}).sum())
    }
    row(35,&data,&[],&b);
    let mut ids=vec![];
    for e in entries{
        let pos=if keys.contains(&e.2)&&e.5=="colour"{*kept.iter().find(|&&j|entries[j].2==e.2).unwrap() as u32+1}else{0};
        u(&mut ids,pos)
    }
    row(36,&data,&[],&ids);
}

fn cascade_cases(){
    use import::tailwind as t;
    let emit=|cases:&[(&str,&str,u32)],first:Option<usize>|{
        let entries=cases.iter().enumerate().map(|(i,&(n,value,bits))|{
            let name=|v:Vec<String>|import::forma_name("a",&v.iter().map(String::as_str).collect::<Vec<_>>());
            let (k,mapped)=match t::kind(n){
                t::Kind::Colour(v)=>("colour",name(v)),
                t::Kind::Other(k,v)=>(k,name(v)),
                t::Kind::Reported(r)=>(if r.starts_with("a namespace"){"unnamed"}else{"reported"},r.to_string())
            };
            (i,i.to_string(),n.into(),value.into(),bits,k.into(),mapped)
        }).collect::<Vec<_>>();
        t::order(&entries,first)
    };
    let reset=[("--x","red",8),("--color-a","blue",9),("--color-a","red",9),("--x","blue",9),
        ("--x","initial",9),("--x","black",8),("--x","initial",8),("--x","initial",8),
        ("--font-weight-a","2",8),("--font-size-a","3px",8),("--font-a","A",8),("--font-*","initial",9),
        ("--color-*"," INITIAL ",8),("--color-a","orange",8),("--color-a","blue",8),
        ("--y","red",8),("--*","initial",8),("--color-a","a",8),("--*","initial",9),
        ("--text-a","a",8),("--text-color-x","red",8),("--text-*","initial",8),("--text-a","red",8),
        ("--text-*","initial",8),("--*","initial",8),("--*","initial",8)];
    let own=[("--color-a","green",0),("--color-b","blue",4),("--color-a","blue",10),("--color-b","var(--color-a)",8),
        ("--color-c","var(--color-b)",8),("--color-b","red",0),("--color-d","var(--color-b)",0),
        ("--color-d","blue",4),("--color-a","red",4),("--color-z","var(--missing)",8),
        ("--color-c","white",8),("--color-none","var(--color-a)",0),("--color-none","red",8),
        ("--color-*","initial",0),("--font-size-x","2rem",8),("--font-size-x","3rem",0),
        ("--other","2px",8),("--blur-x","x",8),("--color-z","red",0),("--color-u","white",8),
        ("--color-u","black",4),("--color-v","teal",0),("--color-a","var(--color-b)",0),
        ("--color-f","var(--color-g)",8),("--color-g","var(--color-f)",8),("--color-f","var(--color-a)",4)];
    for i in 0..=reset.len(){emit(&reset[..i],Some(0))}
    for i in 0..=own.len(){emit(&own[..i],if i>2{Some(2)}else{None})}
    emit(&own,Some(0));emit(&own,Some(1));
}
