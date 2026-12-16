use super::{Modes,Value};
use laser_forma as k;
use crate::check_wire::View;
pub(crate) type ByContext=std::collections::BTreeMap<String,Vec<(String,Value)>>;

fn u(out:&mut Vec<u8>,n:u32){out.extend(n.to_le_bytes())}
// wire

pub(crate) fn tape(doc:&Value)->Vec<u8>{
    let mut data=vec![0;4];
    json_wire(doc,&mut data);
    data
}
pub(crate) fn receive(mut f:impl FnMut(&mut [u8])->u32)->Vec<u8>{
    let mut buf=vec![0;256];
    loop {
        let n=f(&mut buf);
        if n!=u32::MAX {buf.truncate(n as usize);return buf}
        assert!(buf.len()<u32::MAX as usize);
        buf.resize(buf.len().saturating_mul(2).min(u32::MAX as usize),0);
    }
}
pub(super) fn header(doc:&Value)->Option<Value>{
    let data=tape(doc);
    let mut at=k::forma_export_header(&data).unwrap() as usize;
    (at!=0).then(||crate::import::json_at(&data,&mut at))
}
pub(super) fn context_map(doc:&Value)->Option<Vec<(String,Modes,bool)>>{
    let data=tape(doc);
    let buf=receive(|dst|k::forma_export_context_map(&data,dst).unwrap());
    let mut v=View(&buf);
    if v.word()==0{return None}
    let mut out=vec![];
    while !v.0.is_empty(){
        let name=v.text();
        let len=v.word() as usize;
        let mut row=View(&v.0[..len]);
        v.0=&v.0[len..];
        let dark=row.word()==2;
        let mut modes=vec![];
        while !row.0.is_empty(){modes.push((row.text(),row.text()))}
        out.push((name,modes,dark));
    }
    Some(out)
}
pub(super) fn tokens_by_context(doc:&Value)->Result<ByContext,String>{
    let data=tape(doc);
    let mut tmp=vec![0;data.len()];
    let buf=crate::budget::import_loan(|state|receive(|dst|k::forma_export_tokens(&data,state,&mut tmp,dst).unwrap()));
    let mut v=View(&buf);
    if v.word()!=0{return Err(String::from_utf8(v.0.to_vec()).unwrap())}
    let mut out=ByContext::new();
    while !v.0.is_empty(){
        let key=v.text();
        let end=v.word() as usize;
        let mut all=vec![];
        while buf.len()-v.0.len()<end{
            let name=v.text();
            let mut at=buf.len()-v.0.len();
            let t=crate::import::json_at(&buf,&mut at);
            v.0=&buf[at..];
            all.push((name,t))
        }
        out.insert(key,all);
    }
    Ok(out)
}
