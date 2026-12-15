fn rec(d:&Design,axes:&[(String,Vec<String>)],owned:&[&str],tokens:&[import::Mapped]){
    let mut b=vec![];
    for op in import::reconcile(d,axes,owned,tokens){operation(&mut b,&op)}
    row(10,&xwire::packet(d,&Vocab::default(),tokens,axes,owned,&[]),&[],&b)
}
fn reconciliation(){
    let mut d=Design::default();
    let mut a=import::Mapped{name:"a".into(),kind:None,value:"red".into(),whens:vec![]};
    let mut b=import::Mapped{name:"b".into(),kind:Some("family"),value:"'Hello World', serif".into(),whens:vec![]};
    let c=vec![("x".into(),"a".into()),("y".into(),"b".into())];
    let mut r=c.clone();r.reverse();
    b.whens.push((c.clone(),"'Sans'".to_string()));
    let axes=[("x".into(),vec!["a".into(),"b".into()]),("y".into(),vec!["a".into(),"b".into()])];
    rec(&d,&axes,&[],&[a.clone(),b.clone()]);
    let at=|x:&str|At{value:x.to_string(),line:1,col:1};
    let when=|conds:&[(String,String)],v:&str|crate::syntax::When{conds:conds.to_vec(),value:at(v),line:2,col:1};
    d.axes.push(crate::syntax::Axis{name:at("x"),values:vec!["a".into()],under_dark:true});
    for v in [" red ","blue"]{
        d.tokens.push(Token{name:at("a"),kind:None,value:at(v),meta:vec![],whens:vec![when(&c,"teal"),when(&c[..1],"navy")]})
    }
    d.tokens.push(Token{name:at("b"),kind:Some("family".into()),value:at("'Hello  World', serif"),whens:vec![],meta:vec![]});
    for value in ["red","blue"]{
        a.value=value.into();
        for w in [vec![],vec![(r.clone(),"teal ".into())],vec![(r.clone(),"red".into()),(vec![("x".into(),"b".into())],"blue".into())],
            vec![(vec![c[0].clone(),c[0].clone()],"teal".into())]]{
            a.whens=w;
            for owned in [&[][..],&["x"],&["x","y"]]{
                rec(&d,&axes,owned,&[a.clone(),b.clone()])
            }
        }
    }
    b.value="'Hello  World', serif".into();
    rec(&d,&[],&[],&[b]);
    d.tokens[0].whens=vec![when(&[c[0].clone(),c[0].clone()],"teal")];
    a.whens=vec![(c,"teal".into()),(vec![],String::new())];
    rec(&d,&[],&[],&[a]);
}
