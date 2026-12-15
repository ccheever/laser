fn reg_vocab()->Vocab{
    Vocab{roles:vec![("Canvas",true),("secondary-label",false),("LinkText",true),("fg",false),("-exact-what",false)].into_iter().map(|(name,system)|Role{
        name:name.to_owned(),system,accent:false,fallback:["#fff".to_owned(),"#000".to_owned()]
    }).collect(),named_lengths:vec!["-exact-body".into(),"hairline".into()],bases:vec!["space.md".into()],..Vocab::default()}
}
fn reg_token(i:u32,name:&str,k:Option<&str>,value:&str)->Token{
    Token{name:At{line:i,col:5,value:name.into()},value:At{line:i,col:17,value:value.into()},kind:k.map(str::to_owned),meta:vec![],whens:vec![]}
}
fn reg_dial(i:u32,key:&str,kind:DialKind,v:&str,r:Option<(&str,&str)>)->Dial{
    Dial{name:At{value:key.into(),line:i,col:4},kind,value:At{value:v.into(),line:i,col:14},range:r.map(|(a,b)|(a.into(),b.into())),meta:vec![]}
}
fn reg_cases(){
    use DialKind::*;
    let mut d=Design::default();
    let v=reg_vocab();
    let run=|d:&Design|{
        let keys: BTreeSet<&str>=["foo","ok","missing","Canvas","canvas","cAnvas","secondary-label","-exact-secondary-label","-EXACT-secondary-label","fg","-exact-fg","red","currentcolor"].into_iter().chain(d.dials.iter().map(|x|x.name.value.as_str())).chain(d.tokens.iter().chain(&d.icons).map(|x|x.name.value.as_str())).collect();
        let (x,mut out,errors)=check::registry_probe(d,&v,&keys.into_iter().collect::<Vec<_>>());
        for e in errors{diagnostic(&mut out,&e)}
        row(6,&check_wire::design(d,&v),&x,&out)
    };
    run(&d);
    for (i,(name,k)) in [("foo",None),("foo",Some("length")),("red",None),("in",None),("FROM",None),("inherit",None),("initial",None),("currentcolor",None),("unset",None),("revert-layer",None),("none",None),("alpha",None),("transparent",None),("revert",None),("bogus",Some("other")),("icon.a",Some("icon"))].into_iter().enumerate(){
        d.tokens.push(reg_token(i as u32+4,name,k,"red"));
    }
    run(&d);d.tokens.clear();
    d.icons.push(reg_token(90,"icon.settings",None,"icon(sf \"p\")"));
    for (i,(name,k)) in [("Canvas",None),("canvas",None),("fg",Some("color")),("-exact-fg",None),("secondary-label",Some("length")),("-exact-what",None),("LinkText",Some("box-shadow")),("foo",Some("family")),("bar",Some("number"))].into_iter().enumerate(){
        d.tokens.push(reg_token(3+i as u32,name,k,"#abc"))
    }
    run(&d);d.tokens.clear();
    d.axes=vec![Axis{name:At{value:"dim".into(),line:2,col:1},under_dark:true,values:vec!["yes".into(),"no".into()]}];
    for (i,k) in ["length","number","duration","easing","text-shadow","family","color","type","box-shadow"].into_iter().enumerate(){
        let mut t=reg_token(i as u32+5,&format!("p{i}"),Some(k),"x");
        t.whens=vec![When{value:t.value.clone(),line:9,col:5,conds:vec![("dim".into(),"yes".into())]}];
        d.tokens.push(t)
    }
    run(&d);d.axes[0].under_dark=false;run(&d);d=Design::default();
    for (kind,values) in [(Number,vec![("0",Some(("0","1"))),("1",Some(("0","1"))),("-1",Some(("0","1"))),("2",Some(("0","1"))),("1",Some(("1","0"))),("1",Some(("x","0"))),("1",None),("2px",None),("calc(4)",None),("1 2",None),("1",Some(("1","1"))),("inherit",None)]),
        (Length,vec![("10px",Some(("0","20PX"))),("1",None),("0",Some(("0","1px"))),("-0",Some(("0","1px"))),("2px",Some(("4px","2px"))),("3px",None),("0rem",None),("2em",None),("inherit",Some(("x","y")))]),
        (Color,vec![("red",None),("  inherit ",None),("blue",Some(("0","1"))),("var(--x)",None),("Canvas",None),("blah",None),("(",None),("light-dark(blue,red)",None)])]{
        for (i,(value,range)) in values.iter().enumerate(){
            d.dials.push(reg_dial(i as u32+1,&format!("dial{i}"),kind,value,*range))
        }
        run(&d);d.dials.clear()
    }
    d.dials=vec![reg_dial(1,"red",Color,"blue",None),reg_dial(2,"from",Number,"inherit",None),reg_dial(3,"a",Number,"1",Some(("0","2"))),reg_dial(4,"a",Length,"2px",Some(("0","3px"))),reg_dial(5,"foo",Color,"#abc",None)];
    d.tokens.push(reg_token(8,"foo",None,"red"));
    run(&d);
    // No range. Bytes at offset zero happen to decode as two valid
    // strings "000..." and "1" if treated as a pair of offsets.
    let mut d=Design{name:"0".repeat(245),..Design::default()};
    d.axes.push(Axis{name:At{value:"mode".into(),line:2,col:3},values:vec!["value".into()],under_dark:false});
    d.dials.push(reg_dial(10,"step",Number,"inherit",None));
    run(&d)
}
