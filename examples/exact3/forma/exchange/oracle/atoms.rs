fn result(r:Result<String,String>)->Vec<u8>{
    let mut b=vec![];
    match r{Ok(v)=>{u(&mut b,0);b.extend(v.as_bytes())},Err(e)=>{u(&mut b,1);b.extend(e.as_bytes())}}
    b
}
fn atoms(){
    use import::{engine as e,kinds as k};
    for dark in [false,true]{
        for theme in [None,Some("".to_string()),Some("cyan-2".to_string())]{
            let t=(theme,dark);
            row(12,t.0.as_deref().unwrap_or_default().as_bytes(),&[t.0.is_some() as u8,dark as u8],e::block_name(&t).as_bytes())
        }
    }
    for s in ["","--","var()","var(--)","var(--x)","var( -- )"," VAR(--x)","var(--x, red)","var(--x",
        "var( --x\t )a","var( x )","VAr(--a)","\u{85} var(  --汉 )\u{2003}","var(---y)","var(--x) .x",
        "","a.b .a::after","#b:is(.a,.b).y:only-child","a[x=y][y].c","a].b([.y","[x:y].word",".x.theme-y",":is(a,.b):root","字.[a]"]{
        let mut b=vec![];
        if let Some(name)=e::reference(s){
            let at=name.as_ptr() as usize-s.as_ptr() as usize;
            u(&mut b,at as u32);u(&mut b,(at+name.len()) as u32)
        }
        row(13,s.as_bytes(),&[],&b);
        b.clear();
        let mut at=0;
        for piece in e::split_compound(s){at+=piece.len();u(&mut b,at as u32)}
        row(14,s.as_bytes(),&[],&b)
    }
    for (p,s) in [("",""),("",".b,.a,.b"),("x,y","&.x,& .y"),("x","& &"),(".x,.y",":is(a,b),[a=x,y]"),("","&&&"),
        ("a",".x,.z,.p ,f"),("xx","&,.x,y"),("p","a],b,[,y"),("a, b","& &,& &,&&"),(""," a , b ,a ,\n"),("x,","&&.a") ]{
        nested(p,s);
    }
    for n in [1023,1024,1025]{nested("",&"q".repeat(n))}
    for n in [511,512,513]{nested(&"x".repeat(n),"&&")}
    for knd in ["length","number","family","type","duration","text-shadow","easing","box-shadow","ring","bad",""]{
        row(16,knd.as_bytes(),&[],k::written(knd).as_bytes())
    }
    for s in ["","x","a   b","'a   b'"," \"foo\\\" var(--a)\"  z\tvar(--a)","'var(--y)'","v","var","var(",
        "var( )","var(--foo","var(--)","var(--a)var(--b)","func(var( --a  ))","var(--x, var(--a))",
        "var(--a)  var(--b) var(--x)","foo var( --a)  --x", "var((--x))","var( --a , 2px )","--a var(  --b)  var(",
        "\u{85}var(--a) 3\t 'it\\'s'","a  \\ \u{2003} b","\"bad\\","var(--a) \n var(--a)\t"]{
        let req=std::cell::RefCell::new(vec![]);
        let r=k::bare(s,|v|{
            let name=match v{"--a"=>Some("token.a".to_owned()),"--b"=>Some("".to_owned()),_=>None};
            let mut x=req.borrow_mut();string(&mut x,v);opt(&mut x,&name);name
        });
        row(17,s.as_bytes(),&req.into_inner(),&result(r));
        let mut vars=vec![];strings(&mut vars,&k::vars_in(s));row(18,s.as_bytes(),&[],&vars)
    }
    for (kind,text) in [("number","calc(1 / 0.75)"),("length","1px"),("color","#123"),("duration","45ms"),("length","red"),("nonsense","1"),("type","no"),("easing","ease-out")]{
        let probe=format!("forma probe\n\ntheme\n  probe: {kind} = {text}\n");
        let mut x=vec![];string(&mut x,kind);string(&mut x,&probe);
        match crate::check(&probe,&Vocab::default()){
            Ok(f)=>{u(&mut x,1);x.extend(f.tokens[0].values[0].css().as_bytes())}
            Err(e)=>{u(&mut x,3);x.extend(e[0].message.as_bytes())}
        }
        row(19,text.as_bytes(),&x,&result(k::folded(kind,text)))
    }
}
fn nested(p:&str,s:&str){
    let a=p.to_owned();let b=s.to_owned();
    let mut x=vec![];let mut want=vec![];
    for item in import::engine::nested(&[&a]){string(&mut x,&item)}
    for item in import::engine::nested(&[&a,&b]){string(&mut want,&item)}
    row(15,s.as_bytes(),&x,&want)
}
