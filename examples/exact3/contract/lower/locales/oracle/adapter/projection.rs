use crate::{err, LowerError};
use contract_syntax::{Attr, Expr, Span};
pub fn row(data: &mut Vec<u8>, name: &str, kind: u8, value: &[u8]) {
    data.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
    data.extend(u32::try_from(value.len()).unwrap().to_le_bytes());
    data.push(kind);
    data.extend(name.as_bytes());
    data.extend(value);
}
pub fn expr(data: &mut Vec<u8>, name: &str, e: &Expr) {
    match e {
        Expr::Str(s,_) => row(data,name,1,s.as_bytes()),
        Expr::Bool(b,_) => row(data,name,3+*b as u8,&[]),
        _ => match crate::values::numeric_literal(e) {
            Some(n) => row(data,name,2,&n.to_le_bytes()),
            None => row(data,name,0,&[]),
        }
    }
}
pub fn pack(attrs: &[Attr]) -> Vec<u8> {
    let mut data = vec![];
    for a in attrs { expr(&mut data,&a.name,&a.value); }
    data
}
pub fn result(r:u64,dst:&[u8],span:impl FnOnce(usize)->Span)->Result<(),LowerError>{
    if r==0 {return Ok(());}
    let bytes=&dst[..r as u32 as usize];
    let end=bytes.iter().position(|&b| b==0).unwrap();
    let id=IDS.iter().find(|id| id.as_bytes()==&bytes[..end]).unwrap();
    err(id,std::str::from_utf8(&bytes[end+1..]).unwrap(),span((r>>32) as usize))
}
