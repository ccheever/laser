fn stage_rows(){
    let v=reg_vocab();
    let run=|d:&Design,extra:&[Diagnostic]|{
        let (mut x,_,_)=check::registry_probe(d,&v,&[]);
        for e in extra{diagnostic(&mut x,e)}
        let (mut out,errors)=check::stage_probe(d,&v,extra);
        for e in errors{diagnostic(&mut out,&e)}
        row(15,&check_wire::design(d,&v),&x,&out)
    };
    let mut d=Design::default();
    let mut diag=vec![];
    run(&d,&[]);
    for (line,col,id,msg) in [(2,3,"forma-a","a"),(2,3,"forma-a","a"),(2,3,"forma-a","b"),(2,3,"forma-a","a"),(2,3,"forma","c"),(3,1,"forma","a"),(2,2,"forma-z","x"),(0,1,"z","a"),(0,0,"a","b"),(u32::MAX,u32::MAX,"xx","u"),(2,3,"forma-a","a")]{
        diag.push(Diagnostic::new(id,msg,line,col));run(&d,&diag)
    }
    d.tokens=vec![reg_token(2,"foo",None,"red"),reg_token(3,"canvas",None,"blue"),reg_token(4,"-exact-fg",Some("color"),"Canvas")];
    d.icons.push(reg_token(10,"gear",Some("icon"),"icon(q)"));
    let exports=|words:&[&str]|words.iter().enumerate().map(|(j,k)|At{line:7,col:j as u32,value:k.to_string()}).collect();
    d.exports=Some(exports(&["foo","Canvas","CANVAS","-exact-fg","fg","Fg","gear"]));
    run(&d,&[]);
    d.dials=vec![reg_dial(11,"volume",DialKind::Number,"1",Some(("0","2")))];
    run(&d,&[]);
    d.exports=Some(exports(&["unknown","volume","Foo","linktext","fg","secondary-label","gear","blue","foo"]));
    run(&d,&[]);
    d.tokens[1].whens.push(When{line:23,col:6,conds:vec![("m".into(),"a".into())],value:At{value:"red".into(),line:23,col:14}});
    run(&d,&[]);
    d.axes.push(Axis{name:At{line:1,col:2,value:"m".into()},under_dark:false,values:vec!["a".into(),"b".into()]});
    run(&d,&[]);
    d.tokens.insert(0,reg_token(5,"reserved",Some("other"),"1"));
    d.tokens.push(reg_token(17,"blue",None,"blue"));
    run(&d,&diag);
    d.axes[0].values=(0..65).map(|i|i.to_string()).collect();
    run(&d,&diag);
}
