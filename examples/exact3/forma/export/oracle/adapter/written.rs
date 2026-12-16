fn length_row(l:&Length,vocab:&Vocab)->Json{
    match l{
        Length::Px(n)=>json!([0,n,null]),
        Length::Rem(n)=>json!([1,n,null]),
        Length::Em(n)=>json!([2,n,l.css()]),
        Length::Named(name)=>json!([3,named_px(name,vocab),name]),
        Length::Base(r)=>json!([4,r.fold(&|n|named_px(n,vocab)),r.css()])
    }
}
pub(crate) fn value_row(v:&Value,dark:bool,vocab:&Vocab)->Option<Json>{
    Some(match v{
        Value::Inherited(_)|Value::Color(_)=>json!([0,null]),
        Value::Length(l)=>json!([1,length_row(l,vocab)]),
        Value::Number(n)=>json!([2,n]),
        Value::Family(f)=>json!([3,f]),
        Value::Type(t)=>json!([4,[length_row(&t.size,vocab),t.weight,t.leading,t.family,t.style]]),
        Value::Shadow(s)=>{
            let mut rows=vec![];
            for layer in &s.list{
                let c=match &layer.color{
                    Some(value)=>crate::export::colour_side(value,dark,vocab)?,
                    None=>Json::Null
                };
                let lengths=layer.lengths.iter().map(|l|l.px(&|n|named_px(n,vocab))).collect::<Vec<_>>();
                rows.push(json!([c,lengths,layer.inset]))
            }
            json!([5,[rows,s.text,(!s.bases().is_empty()).then(||s.css())]])
        }
        Value::Duration(ms)=>json!([6,ms]),
        Value::Easing(e)=>json!([7,e]),
    })
}
pub(crate) const TYPES:[&str;8]=["","dimension","number","fontFamily","typography","shadow","duration","cubicBezier"];
// entry
fn named_px(name:&str,vocab:&Vocab)->Option<f64>{
    let input=crate::export::refs::tape(&json!(vocab.sizes));
    let mut v=[0];
    (laser_forma::forma_export_named_px(&input,name.as_bytes(),&mut v).unwrap()==1).then(||f64::from_bits(v[0]))
}
pub(crate) fn written(v:&Value,dark:bool,vocab:&Vocab)->Option<Written>{
    let raw=crate::export::refs::tape(&value_row(v,dark,vocab)?);
    let mut tmp=vec![0;(raw.len()*4+4).min(u32::MAX as usize)];
    let out=crate::export::refs::receive(|dst|laser_forma::forma_export_written(&raw,&mut tmp,dst).unwrap());
    if out.is_empty(){return None}
    let ty=TYPES[out[0] as usize];
    let mut at=4;
    let value=crate::import::json_at(&out,&mut at);
    let Json::Object(exact)=crate::import::json_at(&out,&mut at) else{unreachable!()};
    Some(Written{ty,value,exact})
}
