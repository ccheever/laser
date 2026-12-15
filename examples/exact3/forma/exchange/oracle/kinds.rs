thread_local!{
    static PROBES:std::cell::RefCell<Vec<u8>>=Default::default();
}
pub(crate) fn joint(text:&str,v:&Vocab)->Result<Folding,Vec<Diagnostic>>{
    let checked=crate::check(text,v);
    let q=xwire::reply(&checked);
    PROBES.with(|calls|{
        let mut calls=calls.borrow_mut();
        string(&mut calls,text);
        u(&mut calls,q.len() as u32);calls.extend(q)
    });
    checked
}
fn validations(d:&Design,ts:&[import::Mapped],axes:&[(String,Vec<String>)],owned:&[&str],typed:bool)->Vec<u8>{
    let s=xwire::packet(d,&Vocab::default(),ts,axes,owned,&[]);
    let mut want=vec![];let mut why=vec![None;ts.len()];
    for (i,t) in ts.iter().enumerate(){
        if typed&&t.kind.is_none(){continue}
        let op=edit::Op::AddToken{name:t.name.clone(),kind:t.kind.map(String::from),value:t.value.clone(),meta:vec![],
            whens:t.whens.iter().map(|(c,v)|(c.clone(),v.clone(),None)).collect(),comment:None,before:None};
        u(&mut want,i as u32);operation(&mut want,&op);
        why[i]=edit::valid(&op).err().and_then(|ds|ds.into_iter().next()).map(|d|d.message)
    }
    row(26,&s,&[typed as u8],&want);
    xwire::validation(s,&why)
}
fn kind_case(d:&Design,ts:&[import::Mapped],axes:&[(String,Vec<String>)]){
    let s=validations(d,ts,axes,&[],true);
    PROBES.with(|p|p.borrow_mut().clear());
    let why=import::kinds::unfolded(ts,axes,d,&Vocab::default());
    let mut want=vec![];
    let mut kept=vec![];let mut mask=vec![];
    for (i,msg) in why.into_iter().enumerate(){
        opt(&mut want,&msg);
        if msg.is_none(){u(&mut kept,i as u32)}
        mask.push(msg.is_some() as u8)
    }
    PROBES.with(|p|row(27,&s,&p.borrow(),&want));
    row(28,&mask,&[],&kept)
}
fn proposal(key:&str,k:Option<&'static str>,value:&str)->import::Mapped{
    import::Mapped{name:key.into(),value:value.into(),kind:k,whens:vec![]}
}
fn joint_cases(){
    let d=crate::parse("forma t\n").unwrap();
    let len=Some("length");
    let num=Some("number");
    let mut tokens=vec![
        proposal("t.radius",len,"0.5rem"),
        proposal("t.radius.lg",len,"t.radius"),
        proposal("t.radius.sm",len,"calc(t.radius - 4px)"),
        proposal("t.ink",None,"#000"),
        proposal("t.shadow",Some("box-shadow"),"0 1px 2px t.ink"),
        proposal("t.gap",len,"12%")
    ];
    kind_case(&d,&tokens,&[]);
    kind_case(&d,&[],&[]);
    kind_case(&d,&tokens[3..4],&[]);
    tokens[3].value="other".into();
    tokens.push(proposal("other",None,"bad"));
    tokens.push(proposal("t.ink",None,"#000"));
    tokens.push(proposal("invalid name",len,"13px"));
    tokens.push(proposal("a",Some("family"),"A  B"));
    kind_case(&d,&tokens,&[]);
    let axes=vec![("scheme".into(),vec!["lo".into(),"hi".into()]),("ignored".into(),vec![]),("mode".into(),vec!["one".into(),"two".into()])];
    let mut t=proposal("a",len,"4px");
    t.whens.push((vec![("mode".into(),"one".into()),("scheme".into(),"hi".into())],"bad".into()));
    kind_case(&d,&[t.clone(),proposal("b",num,"1")],&axes);
    t.whens[0].1="1px".into();
    kind_case(&d,&[t.clone(),proposal("b",num,"1")],&axes);
    kind_case(&d,&[t],&axes[1..]);
    let d=crate::parse("forma t\n\ntheme\n  a = 2px\n  b: number = 1\n  c = red\n").unwrap();
    for (kind,v) in [(num,"2px"),(num,"4px"),(len,"3"),(len,"#aaa"),(len,"4px"),(num,"4"),(len," 2px "),(len,"calc(3 + 2)")]{
        kind_case(&d,&[proposal("a",kind,v),proposal("b",num,"4"),proposal("c",num,"red")],&[])
    }
    for v in ["invalid in value","2px mode=x","text # with comment","'var(--q)'","1px\n  b = a",""]{
        kind_case(&d,&[proposal("x",len,v),proposal("y",len,"x")],&[])
    }
}
