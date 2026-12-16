    use crate::export::refs::{tape,receive};
    use laser_forma as k;
    let why=|code|String::from_utf8(receive(|dst|k::forma_export_kind_reason(code,decl.kind.as_deref().unwrap_or("token").as_bytes(),dst).unwrap())).unwrap();
    let mut wants=Vec::new();
    let mut rows=vec![json!(under),json!(decl.whens.iter().map(|w|&w.conds).collect::<Vec<_>>())];
    for (modes,sides) in tuples{
        let moved=changed(&sides[0])||changed(&sides[1]);
        let reply=moved.then(||incoming(&sides[0]).zip(incoming(&sides[1]))).flatten();
        let (equal,shadow,extension)=reply.as_ref().map_or((false,false,false),|((ty,l,x),(_,d,_))|(alike(l,d),ty=="shadow",x.is_object()));
        let action=k::forma_export_kind_target(moved,reply.is_some(),equal,shadow,extension).unwrap();
        let text=match action{
            0=>None,
            1|2=>return Err((sides[action as usize-1].clone(),why(action))),
            _=>{
                let ((ty,l,x),(_,d,_))=reply.unwrap();
                let (base,kept)=baseline(&sides[0]);
                let exact=if action&1==1{x}else{kept};
                let answer=if action>=6{shadow_sides(&l,&d,&exact)}else{read(&ty,&l,&base,&exact)};
                Some(answer.ok_or_else(||(sides[0].clone(),why(1)))?)
            }
        };
        rows.push(json!([branch(modes).map_or(0,|i|i+1),modes,text]));
        wants.push(text);
    }
    let raw=tape(&Json::Array(rows));
    let mut work=vec![0;tuples.len()];
    let output=receive(|dst|k::forma_export_kind_ops(&raw,&mut work,dst).unwrap());
    let mut r=crate::View(&output);
    let mut ops=vec![];
    while !r.0.is_empty(){
        let n=r.word() as usize;
        let mut pairs=crate::View(&r.0[..n]);
        r.0=&r.0[n..];
        let mut when=vec![];
        while !pairs.0.is_empty(){when.push((pairs.text(),pairs.text()))}
        ops.push(crate::Op::SetToken{name:written.into(),when,value:r.text(),at:None,comment:None});
    }
    let Some((folding,unchanged,before,index))=taken else{return Ok(ops)};
    let checked=folding.tokens.get(index);
    let mut values=vec![];
    if let Some(t)=checked.filter(|_|!unchanged){
        for ((modes,_),want) in tuples.iter().zip(wants){
            let pins:Vec<_>=modes.iter().map(|(a,v)|(a.as_str(),v.as_str())).collect();
            let value=folding.tuple(&pins).and_then(|i|t.values.get(i));
            let target=match (want,value){
                (Some(w),Some(v))=>Some(canonical(&w,v,vocab)),
                (None,_)=>before.tokens.get(index).and_then(|b|b.values.get(before.tuple(&pins)?)).map(Value::css),
                _=>None
            };
            values.push(json!([value.map(Value::css),target]));
        }
    }
    match k::forma_export_validate(checked.is_some(),unchanged,&tape(&Json::Array(values))).unwrap(){
        0=>Ok(ops),1=>Err((String::new(),why(3))),2=>Ok(vec![]),
        i=>Err((tuples[i as usize-3].1[0].clone(),why(4)))
    }
}
fn canonical(want:&str,like:&Value,vocab:&Vocab)->String{
    let src=crate::export::refs::receive(|dst|laser_forma::forma_export_canonical(like.kind().name().as_bytes(),want.as_bytes(),dst).unwrap());
    let checked=crate::check(std::str::from_utf8(&src).unwrap(),vocab).ok().and_then(|f|f.tokens.first().and_then(|t|t.values.first()).map(Value::css));
    let data=crate::export::refs::receive(|dst|laser_forma::forma_export_checked_text(want.as_bytes(),checked.as_deref().unwrap_or_default().as_bytes(),checked.is_some(),dst).unwrap());
    String::from_utf8(data).unwrap()
}
fn shadow_sides(light:&Json,dark:&Json,exact:&Json)->Option<String>{
    let l=read_packet("shadow",light,&Json::Null,exact);
    let d=read_packet("shadow",dark,&Json::Null,exact);
    let raw=crate::export::refs::tape(&json!([light,dark,exact,l[4],d[4]]));
    let out=crate::export::refs::receive(|dst|laser_forma::forma_export_shadow_sides(&raw,dst).unwrap());
    (out[0]!=0).then(||String::from_utf8(out[4..].to_owned()).unwrap())
}
