fn pair_rows(){
    use fold::{Folded as F,Half,Host};
    let half=|b:u8,a:f64|Half::legacy(exact_color::Rgba8{r:0,g:0,b,a});
    let c=half(80,0.);let black=half(0,1.);
    let pairs=["bg,Canvas,fg, secondary-label,-exact-secondary-label","bg ,bg,  cAnvas ,Canvas","",", ,bg, ,fg,","ink,dim,none,unknown","Canvas, ,dim,ink,na,na","-exact-fg,\u{2003}bg","fg,-exact-fg,Canvas,bg"];
    let v=reg_vocab();
    for (i,(scheme,val)) in [
        (Some("fixed"),vec![]),(Some("fixed"),vec![Value::Color(F::One(c))]),
        (Some("fixed"),vec![Value::Color(F::Pair(c,c))]),
        (Some("fixed"),vec![Value::Color(F::Pair(c,black))]),
        (Some("fixed"),vec![Value::Color(F::Host(Host::Role("Canvas".into())))]),
        (Some("fixed"),vec![Value::Inherited(Kind::Length)]),
        (Some("fixed"),vec![Value::Color(F::Pair(c,half(80,1e-9)))]),
        (Some("fixed"),vec![Value::Color(F::Pair(c,half(80,0.9e-9)))]),
        (Some("fixed"),vec![Value::Color(F::Pair(c,half(79,0.)))]),
        (Some("fixed"),vec![Value::Color(F::One(c)),Value::Number(1.)]),
        (Some("unknown"),vec![]),(None,vec![])
    ].into_iter().enumerate(){
        let mut d=Design::default();
        let mut ink=reg_token(10,"ink",Some("color"),"black");
        if let Some(word)=scheme{ink.meta.push(("scheme".into(),word.into()))}
        ink.meta.push(("pair".into(),pairs[i%pairs.len()].to_owned()));
        ink.meta.push(("pair".into(),"LinkText,bg,fg".into()));
        let bg=reg_token(3,"bg",Some("color"),"red");
        let mut canvas=reg_token(7,"Canvas",None,"red");
        canvas.meta=vec![("pair".into(),"canvas,bg".into()),("scheme".into(),"fixed".into()),("scheme".into(),"bad".into())];
        let mut dim=reg_token(9,"dim",Some("length"),"2px");
        dim.meta=vec![("pair".into(),"bg".into()),("scheme".into(),"fixed".into())];
        let fg=reg_token(20,"-exact-fg",None,"blue");
        d.tokens=vec![ink,bg,canvas,dim,fg];
        let values=vec![val,vec![],vec![],vec![Value::Length(Length::Px(2.))],vec![]];
        let (mut answer,errors)=check::pair_probe(&d,&v,&values);
        for e in errors{diagnostic(&mut answer,&e)}
        let mut x=vec![];
        for list in &values{
            let mut bytes=vec![];
            for item in list{
                u(&mut bytes,item.kind() as u32);
                let f=item.color().map(cfold).unwrap_or_default();
                u(&mut bytes,f.len() as u32);bytes.extend(f)
            }
            u(&mut x,bytes.len() as u32);x.extend(bytes)
        }
        row(8,&check_wire::design(&d,&v),&x,&answer)
    }
}
