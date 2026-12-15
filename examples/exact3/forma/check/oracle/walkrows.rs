fn walk_rows(){
    let v=reg_vocab();
    let run=|d:&Design,op:u32,traced:bool|{
        let (mut x,_,_)=check::registry_probe(d,&v,&[]);
        let (mut out,errors)=check::walk_probe(d,&v,op,traced);
        for e in errors{diagnostic(&mut out,&e)}
        u(&mut x,traced as u32);
        row(op,&check_wire::design(d,&v),&x,&out)
    };
    let mut d=Design::default();
    for (i,(key,k,val)) in [
        ("x","length","1px"),("y","number","1"),("z","color","red"),("a","length","x"),("b","number","y"),("c","color","z"),
        ("d","number","x"),("e","color"," z"),("f","number","y "),("g","color","-exact-fg"),("h","length","hairline"),
        ("hairline","length","2px"),("i","length","space.md"),("space.md","length","3px"),("motion.k","duration","motion.v"),
        ("motion.v","duration","1s"),("zero","number","1"),("1","number","1"),("eq","color","z()"),("z()","color","red"),
        ("nnn","number","1234"),("1234","number","3"),("again","color","x 12345678901"),("x 12345678901","color","blue"),("hh","color","#aaa"),("#aaa","color","blue"),("multi","color","z z"),("z z","color","blue")
    ].into_iter().enumerate(){
        d.tokens.push(reg_token(i as u32+1,key,Some(k),val))
    }
    run(&d,10,true);
    d.tokens.clear();
    for (i,(kind,txt)) in [("color","red"),("color","p"),("color"," q "),("number","q"),("length","b"),("length","q"),("number","p"),("color","b"),("duration","p"),("color","unknown"),("color","p()"),("length","calc(b)"),("number","nn"),("number","3"),("length","bad("),("length","  b  "),("color","p q"),("color","'p'"),("type","q")].into_iter().enumerate(){
        d.tokens.push(reg_token(1+i as u32,&format!("x.t{i}"),Some(kind),txt))
    }
    run(&d,11,false);
    d.dials=vec![reg_dial(40,"p",DialKind::Color,"inherit",None),reg_dial(41,"q",DialKind::Number,"inherit",None),reg_dial(42,"b",DialKind::Length,"inherit",None),reg_dial(43,"nn",DialKind::Number,"2",Some(("1","3")))];
    run(&d,11,false);
    d=Design::default();
    for n in [1usize,2,11,12,13,24]{
        for cycle in [false,true]{
            d.tokens=(0..n).map(|i|{
                let txt=if i+1<n{format!("x{}",i+1)}else if cycle{"x0".into()}else{"-2.5".into()};
                reg_token(10+i as u32,&format!("x{i}"),Some("number"),&txt)
            }).collect();
            run(&d,13,cycle||n%2==0)
        }
    }
    d.tokens=vec![reg_token(1,"entry",Some("number"),"a"),reg_token(2,"a",Some("number"),"b"),reg_token(3,"b",Some("number"),"a")];
    run(&d,13,true);
    let axis=|name:&str,values:&[&str]|Axis{name:At{line:1,col:2,value:name.into()},values:values.iter().map(|k|k.to_string()).collect(),under_dark:false};
    let when=|i:u32,a:&str,b:&str,value:&str|When{line:i,col:3,conds:vec![(a.into(),b.into())],value:At{line:i,col:11,value:value.into()}};
    d.axes=vec![axis("m",&["a","b","c"])];
    d.tokens=vec![reg_token(3,"a1",Some("number"),"1"),reg_token(4,"a2",Some("number"),"a1"),reg_token(5,"a3",Some("number"),"a2")];
    d.tokens[1].whens=vec![when(6,"m","a","12"),when(7,"m","b","a1"),when(8,"m","a","a3"),when(9,"m","z","a3"),when(10,"m","b","4")];
    run(&d,13,true);run(&d,13,false);
    d.tokens[1].whens=(0..64).map(|i|when(10+i,"m",&format!("v{i}"),"1")).collect();
    d.axes[0].values=vec!["v31".into(),"v32".into(),"v63".into()];
    run(&d,13,true);
    for (a,b) in [("red","blue"),("red","light-dark(red,blue)"),("light-dark(red,blue)","light-dark(red,green)"),("blue","light-dark(red,green)"),("Canvas","blue"),("red","Canvas"),("Canvas","LinkText"),("1","blue"),("red","1px"),("red","50%"),("'text'","red"),("1 2","red"),("red red","red"),("red",""),("red","bad("),("red","\"text\""),("unknown","red"),("round(0)","red"),("red","clamp(0,1,2)"),("rgb(0 0 0)","#fff"),("oklch(50% 0.1 90)","light-dark(white,black)") ]{
        let mut d=Design::default();
        let mut t=reg_token(10,"ink",Some("color"),a);
        t.whens=vec![when(11,"tone","night",b)];
        d.axes=vec![axis("tone",&["day","night"])];d.axes[0].under_dark=true;
        d.tokens.push(t);
        let (light,dark,result,errors,failures)=check::split_probe(&d,&v);
        let mut x=vec![];let mut answer=vec![];
        for f in [light,dark]{
            let data=f.as_ref().map(cfold).unwrap_or_default();
            u(&mut x,data.len() as u32);x.extend(data)
        }
        for e in failures{string(&mut x,e.id);string(&mut x,&e.message)}
        if let Some(f)=result{answer=cfold(&f)}
        for e in errors{diagnostic(&mut answer,&e)}
        row(12,&check_wire::design(&d,&v),&x,&answer)
    }
}
