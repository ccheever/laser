fn sweep_rows(){
    use DialKind::*;
    let v=reg_vocab();
    let run=|d:&Design|{
        let (mut x,_,_)=check::registry_probe(d,&v,&[]);
        let (input,mut out,errors)=check::sweep_probe(d,&v);
        x.extend(input);
        for e in errors{diagnostic(&mut out,&e)}
        row(14,&check_wire::design(d,&v),&x,&out)
    };
    run(&Design::default());
    let mut d=Design::default();
    for (k,val,range) in [(Color,"black",None),(Color,"white",None),(Color,"light-dark(red,blue)",None),(Color,"inherit",None),(Length,"inherit",None),(Length,"inherit",Some(("3px","7px"))),(Number,"inherit",None),(Number,"inherit",Some(("-2","0"))),(Length,"0",Some(("0","2px"))),(Number,"1",Some(("0","2"))),(Number,"0",Some(("-0","0"))),(Number,"1",Some(("1","1")))]{
        d.dials=vec![reg_dial(1,"d1",k,val,range)];
        d.tokens=vec![reg_token(2,"t0",Some(k.name()),"d1")];
        run(&d)
    }
    d.dials=vec![reg_dial(1,"defined",Number,"1",Some(("0","5"))),reg_dial(2,"idle",Color,"blue",None),reg_dial(3,"d2",Number,"5",Some(("1","9")))];
    d.tokens=["t4","t4","t5","t1","defined","calc(t1 + t0 + d2)","t5","d2","6"].iter().enumerate().map(|(i,txt)|reg_token(i as u32+4,&format!("t{i}"),Some("number"),txt)).collect();
    run(&d);
    d.axes.push(Axis{name:At{line:1,col:2,value:"m".into()},under_dark:false,values:vec!["a".into(),"b".into()]});
    d.tokens.truncate(6);
    d.tokens[0].whens.push(When{line:23,col:6,conds:vec![("m".into(),"a".into())],value:At{value:"d2".into(),line:23,col:14}});
    run(&d);
    d=Design::default();
    d.dials=vec![reg_dial(1,"amount",Number,"2",Some(("0","4")))];
    for value in ["calc(amount * 0)","calc(1 / amount)","calc(0 - amount)","min(amount, 0)"]{
        d.tokens=vec![reg_token(2,"t0",Some("number"),value)];
        run(&d)
    }
}
