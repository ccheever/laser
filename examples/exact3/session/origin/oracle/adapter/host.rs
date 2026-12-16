use serde_json::Value;

fn kind(value:&Value)->u32{
    match value {
        Value::String(_)=>1,
        Value::Null=>2,
        Value::Object(_)=>3,
        Value::Array(_)=>4,
        _=>5,
    }
}
fn fields<'a>(v:&'a Value,slot:&mut [u32;8],range:bool)->(u64, Option<&'a Value>){
    let mut child=None;
    let length=match v{
        Value::Array(a)=>{
            let start=if range{6}else{0};
            for (i,value) in a.iter().take(if range{2}else{3}).enumerate(){
                slot[start+i]=kind(value);
                if !range && i==2{child=Some(value)}
            }
            a.len()
        }
        Value::Object(m)=>{
            for (key,value) in m {
                let i=ses_origin_field(key.as_bytes()).unwrap() as usize;
                if range==(i>=6){
                    slot[i]=kind(value);
                    if i==2{child=Some(value)}
                }
            }
            m.len()
        }
        _=>0
    };
    (length as u64,child)
}
fn host_tag(v:&Value)->u32{
    let mut slot=[0;8];
    let object=v.as_object();
    let count=object.map_or(0,|m|m.len());
    let (key,value)=object.and_then(|m|m.iter().next()).map_or(("",&Value::Null),|(k,v)|(k.as_str(),v));
    let (length,child)=fields(value,&mut slot,false);
    let range=child.map_or(0,|v|fields(v,&mut slot,true).0);
    ses_origin_host(count as u64,key.as_bytes(),kind(value),length,&slot,range).unwrap()
}
