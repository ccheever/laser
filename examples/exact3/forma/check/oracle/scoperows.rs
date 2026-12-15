fn scope_rows(){
    let mut v=reg_vocab();v.bases.extend(["second".into(),"third".into(),"px1".into(),"refused".into()]);
    let mut d=Design::default();
    d.axes.push(Axis{name:At{line:1,col:1,value:"m".into()},values:vec!["a".into(),"b".into(),"c".into()],under_dark:false});
    for (j,(key,kind,value)) in [("root","color","red"),("Canvas","color","black"),("px1","length","1px"),("-exact-fg","color","white"),("refused","other","red"),("num","number","1"),("red","color","white")].into_iter().enumerate(){
        d.tokens.push(reg_token(3+j as u32,key,Some(kind),value));
    }
    d.icons.push(reg_token(13,"sym",Some("icon"),"icon(q)"));
    d.dials=vec![reg_dial(17,"n",DialKind::Number,"1",Some(("0","2"))),reg_dial(18,"other",DialKind::Length,"inherit",None),reg_dial(19,"heat",DialKind::Color,"inherit",None)];
    let run=|events:&[(u32,u32,&str)],traced|{
        let (mut x,_,_)=check::registry_probe(&d,&v,&[]);
        let (t,answer)=check::scope_probe(&d,&v,traced,events);
        x.extend(t);row(9,&check_wire::design(&d,&v),&x,&answer)
    };
    let keys=["num","other","heat","n","space.md","px1","unknown","sym","RED","red","refused","Canvas","CANVAS","-Exact-Fg","fg","linktext","secondary-label","-exact-secondary-label","hairline","HairLine","second","third"];
    for mode in 0..=4{
        let events=keys.iter().map(|&k|(0,mode,k)).collect::<Vec<_>>();
        run(&events,true);run(&events,false);
    }
    run(&[],true);
    run(&[(4,0,"num"),(4,0,"other"),(4,1,"space.md"),(4,3,"second")],true);
    run(&[(0,2,"n"),(1,2,"other"),(2,2,"heat")],true);
    run(&[(3,0,"num"),(3,0,"space.md"),(3,0,"other")],true);
    let mut events=vec![];
    for i in 0..=2{
        for key in ["num","px1","num","fg","second","third","second","heat","n","n","Canvas"]{events.push((i,0,key))}
    }
    run(&events,true);
    events.push((2,1,"space.md"));run(&events,true);
    events.push((1,3,"px1"));run(&events,true);
    run(&[(0,0,"num"),(0,0,"fg"),(1,0,"num"),(2,0,"fg"),(2,0,"num")],true);
}
