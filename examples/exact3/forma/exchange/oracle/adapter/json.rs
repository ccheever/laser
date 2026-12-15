// Materialize the caller's serde_json::Value from a completed K tree.
// Each subtree points to the first byte after it. Numbers arrive as bits.
pub(crate) fn json_at(s:&[u8],at:&mut usize)->serde_json::Value{
    use serde_json::{Number,Value};
    let mut h=View(&s[*at..]);let tag=h.word();let end=h.word() as usize;
    *at+=8;
    let body=&s[*at..end];
    let val=match tag{
        1=>{
            let mut items=Vec::new();
            while *at<end{items.push(json_at(s,at))}
            Value::Array(items)
        }
        3=>{
            let mut items=serde_json::Map::new();
            while *at<end{
                let Value::String(key)=json_at(s,at) else{unreachable!()};
                items.insert(key,json_at(s,at));
            }
            Value::Object(items)
        }
        5|6=>Value::String(String::from_utf8(body.to_owned()).unwrap()),
        7=>Value::Null,
        8|12=>Value::Bool(tag==8),
        9=>Value::Number(Number::from(u64::from_le_bytes(body.try_into().unwrap()))),
        10=>Value::Number(Number::from(i64::from_le_bytes(body.try_into().unwrap()))),
        11=>Value::Number(Number::from_f64(f64::from_le_bytes(body.try_into().unwrap())).unwrap()),
        _=>unreachable!()
    };
    *at=end;val
}
pub(crate) fn read_json(text:&str,bounded:bool)->Vec<u8>{
    let mut tape=vec![0;text.len()];
    let mut err=vec![0;256];
    crate::loan(|dst|{
        let n=k::forma_import_json(text.as_bytes(),bounded,&mut tape,&mut err,dst).unwrap();
        if n==u32::MAX{err.resize(err.len()*2,0)}
        n
    })
}
pub(crate) fn dtcg_doc(text:&str,refuse:&dyn Fn(String)->Vec<Diagnostic>)->Result<serde_json::Value,Vec<Diagnostic>>{
    let b=read_json(text,true);
    let mut v=View(&b);
    match v.word(){
        0=>Ok(json_at(&b,&mut 4)),
        1=>Err(refuse(String::from_utf8(v.0.to_vec()).unwrap())),
        2=>Err(vec![diagnostic(&mut v)]),
        _=>unreachable!()
    }
}
pub(crate) fn json_strings<'a>(v:&'a serde_json::Value,out:&mut Vec<&'a str>){
    use serde_json::Value;
    let mut nodes=vec![];let mut refs=vec![v];
    let mut i=0;
    while i<refs.len(){
        let start=refs.len();
        let tag=match refs[i]{
            Value::String(_)=>6,
            Value::Object(o)=>{refs.extend(o.values());3}
            Value::Array(a)=>{refs.extend(a);1}
            _=>0
        };
        nodes.extend([tag,start as u32,(refs.len()-start) as u32]);
        i+=1;
    }
    let mut order=vec![0;refs.len()];
    let n=k::forma_json_strings(&nodes,&mut vec![0;refs.len()],&mut order).unwrap();
    for &i in &order[..n as usize]{out.push(refs[i as usize].as_str().unwrap())}
}
