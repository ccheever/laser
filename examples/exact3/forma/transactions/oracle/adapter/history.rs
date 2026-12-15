use crate::{k, View};
impl What{
    /// Wire spelling.
    pub fn name(self)->&'static str{
        let value=crate::text(|dst|k::forma_history_what(self as u32,dst).unwrap());
        ["token","param","dial","axis","other"].into_iter().find(|x|*x==value).unwrap()
    }
}
fn events(a:&Design,b:&Design,c:Option<&Design>)->Vec<u8>{
    let s=crate::txn::versions(a,b,c.unwrap_or(&Design::default()));
    let mut work=vec![0;s.len()/2+64];
    let mut text=vec![0;256];let mut aux=text.clone();
    let mut dst=vec![0;s.len()+256];
    loop{
        let n=k::forma_history_edits(&s,c.is_some(),&mut work,&mut text,&mut aux,&mut dst).unwrap();
        if n!=u32::MAX{
            dst.truncate(n as usize);
            if c.is_none(){return dst}
            return crate::loan(|out|k::forma_history_order(&dst,out).unwrap())
        }
        work.resize(work.len()*2,0);
        text.resize(text.len()*2,0);aux.resize(text.len(),0);
        dst.resize(dst.len()*2,0)
    }
}
fn optional(v:&mut View)->Option<String>{
    if v.0.starts_with(&u32::MAX.to_le_bytes()){v.word();None}else{Some(v.text())}
}
fn pairs(v:&mut View)->Vec<(String,String)>{(0..v.word()).map(|_|(v.text(),v.text())).collect()}
fn strings(v:&mut View)->Vec<String>{(0..v.word()).map(|_|v.text()).collect()}
fn record(v:&mut View)->Edit{
    Edit{what:[What::Token,What::Param,What::Dial,What::Axis,What::Other][v.word() as usize],
        name:v.text(),when:pairs(v),before:optional(v),after:optional(v)}
}
fn operation(tag:u32,v:&mut View)->Op{
    let name=v.text();
    match tag{
        10=>Op::AddAxis{name,under_dark:v.word()!=0,values:strings(v)},
        11=>Op::AddAxisValue{axis:name,value:v.text(),before:optional(v)},
        12=>Op::AddToken{name,kind:optional(v),value:v.text(),meta:strings(v),
            whens:(0..v.word()).map(|_|(pairs(v),v.text(),None)).collect(),comment:None,before:optional(v)},
        20=>Op::SetDial{name,value:v.text()},
        21=>Op::SetToken{name,when:pairs(v),value:v.text(),at:None,comment:None},
        22=>Op::UnsetTokenWhen{name,when:pairs(v)},
        23=>Op::SetParam{name,when:pairs(v),value:v.text(),respell:None},
        24=>Op::UnsetParam{name,when:pairs(v),respell:None},
        30=>Op::RemoveToken{name},
        31=>Op::RemoveAxisValue{axis:name,value:v.text()},
        _=>unreachable!()
    }
}
/// Read a change as edits.
pub fn edits(old:Option<&Design>,new:Option<&Design>)->Result<Vec<Edit>,String>{
    let empty=Design::default();
    let raw=events(old.unwrap_or(&empty),new.unwrap_or(&empty),None);
    let mut v=View(&raw);
    if v.word()==0{return Err(String::from_utf8(v.0.to_vec()).unwrap())}
    let mut result=vec![];
    while !v.0.is_empty(){v.word();assert_eq!(v.word(),1);result.push(record(&mut v))}
    Ok(result)
}
/// Inverse against the current design.
pub fn revert(old:&Design,new:&Design,now:&Design)->Revert{
    let raw=events(old,new,Some(now));
    let mut v=View(&raw);
    assert_eq!(v.word(),1);
    let mut result=Revert::default();
    while !v.0.is_empty(){
        v.word();
        match v.word(){
            2=>result.already.push(record(&mut v)),
            3=>result.conflicts.push(Conflict{edit:record(&mut v),now:optional(&mut v),why:v.text()}),
            tag=>result.ops.push(operation(tag,&mut v))
        }
    }
    result
}
