fn kind_rows(){
    let v=reg_vocab();
    let run=|d:&Design|{
        let (x,_,_)=check::registry_probe(d,&v,&[]);
        let (mut answer,errors)=check::kind_probe(d,&v);
        for e in errors{diagnostic(&mut answer,&e)}
        row(7,&check_wire::design(d,&v),&x,&answer)
    };
    let mut d=Design::default();
    for (i,txt) in ["0","1px","1rem","0em","2vw","3.0","#333","red","bad(","unknown","'text'","10px Inter","bold 10px/2 Inter","1s","1ms","linear","steps(4)","cubic-bezier(0,0,0,1)","round(1px)","calc(4)","max(1,min(0px, 3px))","calc(a + b)","calc(2 * HairLine)","space.md","HAIRLINE","x.0","calc(x.0 + x.1)","calc((x.1))","calc(max(0,calc(a + (x.1))))","clamp(0,1,2)","inset","INSET red","0 0 #fff","1px 3em blue","1px calc(2 * x.1) red","rgb(1 2 3)","2, 3","(1)","calc()","3 4","min(0%, 100%)","0 calc('hairline') red","0 calc(1 + 2) red"].into_iter().enumerate(){
        d.tokens.push(reg_token(i as u32+1,&format!("x.z{i}"),None,&txt.replace("x.","x.z")))
    }
    run(&d);
    d.tokens.clear();
    for (i,(name,val,kind)) in [("xx","yy",None),("yy","xx",None),("zz","zz",None),("link","calc(yy + link)",None),("a","b",None),("b","c",None),("c","d",None),("d","4px",None),("e","a",Some("number")),("f","e",None),("Canvas","4px",None),("hairline","3",None),("aa","hairline",None),("bb","calc(2 * hairline)",None),("cc","0 d red",None),("plain","3ms",None),("normal","ease-in",None),("dd","0 calc(unknown + d) red",None),("ee","0 max(1,2) red",None),("ff","space.md",None),("space.md","3",None),("gg","0 calc(1px + 2px) red",None),("hh","0 calc(2 * HairLine) red",None),("bad","3px",Some("other"))].into_iter().enumerate(){
        d.tokens.push(reg_token(i as u32+1,name,kind,val))
    }
    run(&d);
    d.tokens=vec![reg_token(1,"leaf",None,"a"),reg_token(2,"a",None,"b"),reg_token(3,"b",None,"calc(2 * c)"),reg_token(4,"c",None,"d"),reg_token(5,"d",None,"min(n,2px)"),reg_token(6,"u",None,"n"),reg_token(7,"v",None,"len"),reg_token(8,"q",None,"inheritme"),reg_token(9,"m.time",None,"3ms")];
    let hidden=d.tokens[0].value.clone();d.tokens[8].whens.push(When{line:10,col:2,value:hidden,conds:vec![]});
    d.dials=vec![reg_dial(11,"n",DialKind::Number,"1",Some(("0","2"))),reg_dial(12,"len",DialKind::Length,"2px",Some(("0","3px"))),reg_dial(13,"inheritme",DialKind::Length,"inherit",None)];
    run(&d);
    // Function frames share the same bound with token frames.
    for last in [14,15,16]{
        let mut d=Design::default();
        for i in 0..32 {
            let v=format!("{}t{}{}", "calc(".repeat(16),i+1,")".repeat(16));
            d.tokens.push(reg_token(i+1,&format!("t{i}"),None,&v))
        }
        let v=format!("{}t32{}", "calc(".repeat(last),")".repeat(last));
        d.tokens[31].value.value=v;
        d.tokens.push(reg_token(33,"t32",None,"1px"));
        run(&d);
        d.tokens[31].value.value=v_with_number(last);
        run(&d)
    }
    fn v_with_number(n:usize)->String{format!("{}2 * t32{}", "calc(".repeat(n), ")".repeat(n))}
}
