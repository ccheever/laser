fn capture(ops:&Value, design:&str, result:&Result<Vec<(String,Op)>,Value>) {
    use crate::fe_packet::{pack,put};
    use std::io::Write;
    fn opt(b:&mut Vec<u8>,v:&Option<String>) {
        if let Some(s)=v {put(b,s)} else {b.extend(u32::MAX.to_le_bytes())}
    }
    fn count(b:&mut Vec<u8>,n:usize) { b.extend(u32::try_from(n).unwrap().to_le_bytes()) }
    fn conds(b:&mut Vec<u8>,v:&[(String,String)]) {
        count(b,v.len());
        for (a,s) in v {put(b,a);put(b,s)}
    }
    let mut input=Vec::new();
    pack(&mut input,ops);
    let mut bytes=vec![u8::from(result.is_err())];
    let b=&mut bytes;
    match result {
        Err(e)=>b.extend(e["message"].as_str().unwrap().bytes()),
        Ok(xs)=>for (file,op) in xs {
            put(b,file);
            match op {
                Op::SetDial{name,value}=>{b.push(1);put(b,name);put(b,value)}
                Op::SetToken{name,when,value,at,comment}=>{assert!(at.is_none());b.push(2);put(b,name);conds(b,when);put(b,value);opt(b,comment)}
                Op::UnsetTokenWhen{name,when}=>{b.push(3);put(b,name);conds(b,when)}
                Op::AddToken{name,kind,value,meta,whens,comment,before}=>{
                    b.push(4);put(b,name);opt(b,kind);put(b,value);count(b,meta.len());
                    for m in meta {put(b,m)}
                    count(b,whens.len());
                    for (w,v,c) in whens {conds(b,w);put(b,v);opt(b,c)}
                    opt(b,comment);opt(b,before)
                }
                Op::RenameToken{from,to}=>{b.push(5);put(b,from);put(b,to)}
                Op::RemoveToken{name}=>{b.push(6);put(b,name)}
                Op::AddAxisValue{axis,value,before}=>{b.push(7);put(b,axis);put(b,value);opt(b,before)}
                Op::AddAxis{name,values,under_dark}=>{b.push(8);put(b,name);count(b,values.len());for v in values {put(b,v)} b.push(*under_dark as u8)}
                Op::SetParam{name,when,value,respell}=>{assert!(respell.is_none());b.push(9);put(b,name);conds(b,when);put(b,value)}
                Op::UnsetParam{name,when,respell}=>{assert!(respell.is_none());b.push(10);put(b,name);conds(b,when)}
                Op::RemoveAxisValue{axis,value}=>{b.push(11);put(b,axis);put(b,value)}
                Op::Restore{..}=>panic!(),
            }
        }
    }
    let dir=std::env::var_os("FE_CAPTURE").unwrap();
    let mut f=std::fs::OpenOptions::new().create(true).append(true).open(std::path::Path::new(&dir).join(std::process::id().to_string())).unwrap();
    writeln!(f,"{}",serde_json::json!([input,design,bytes])).unwrap();
}
pub(crate) fn parse_ops(ops:&Value,design:&str)->Result<Vec<(String,Op)>,Value>{
    let r=stock_ops(ops,design);
    capture(ops,design,&r);
    r
}
