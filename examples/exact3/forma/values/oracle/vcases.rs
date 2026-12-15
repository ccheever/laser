fn value_cases(){
    for v in [Value::Inherited(Kind::Family),Value::Inherited(Kind::Length),Value::Inherited(Kind::Color),
        Value::Color(Folded::Host(Host::Role("Canvas".into()))),
        Value::Number(-0.),Value::Number(0.123),Value::Number(f64::MAX),
        Value::Length(Length::Px(7.)),Value::Length(Length::Em(1.2)),Value::Length(Length::Rem(0.8)),
        Value::Length(Length::Named("-exact-body".into())),Value::Length(Length::Base(Residual::base("space.md"))),
        Value::Shadow(Shadows{text:false,list:vec![]}),Value::Shadow(Shadows{text:true,list:vec![]}),
        Value::Duration(200.),Value::Duration(-0.),Value::Easing("ease-in".into()),
        Value::Family("system-ui, serif".into()),Value::Type(Type{style:None,weight:Some(500),size:Length::Px(16.),leading:None,family:None})]{
        for op in 38..=40{
            let (tag,aux,bits,s)=projection(&v,op==40);
            let mut x=tag.to_le_bytes().to_vec();x.extend(aux.to_le_bytes());x.extend(bits.to_le_bytes());
            let mut out=vec![];
            match op{38=>u(&mut out,v.kind() as usize),39=>u(&mut out,v.color().is_some() as usize),_=>out.extend(v.css().as_bytes())}
            row_bytes(op,&s,&x,out);
            if let Value::Length(l)=&v{
                if op==40 {x[0]=9;row_bytes(op,&s,&x,l.css().into_bytes())}
            }
        }
    }
}
