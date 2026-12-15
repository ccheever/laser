use std::collections::{HashMap,HashSet};
use crate::{k,View};
use super::Mapped;
use crate::Vocab;

pub(super) fn written(kind:&str)->&'static str{
    let s=crate::text(|dst|k::forma_import_written(kind.as_bytes(),dst).unwrap());
    ["length","number","type","family","text-shadow","duration","easing","box-shadow"].into_iter().find(|x|*x==s).unwrap()
}
pub(super) fn bare(value:&str,token:impl Fn(&str)->Option<String>)->Result<String,String>{
    let mut at=0;
    let mut input=String::new();
    let mut missing=false;
    let mut out=String::new();
    loop{
        let raw=crate::loan(|dst|k::forma_import_bare(value.as_bytes(),input.as_bytes(),at,missing,dst).unwrap());
        let mut v=View(&raw);
        let tag=v.word();
        if tag==1{return Err(String::from_utf8(v.0.to_owned()).unwrap())}
        out.push_str(v.borrow());
        if tag==0{return Ok(out)}
        at=v.word();
        let name=v.borrow();
        let reply=token(name);
        missing=reply.is_none();input=reply.unwrap_or_else(||name.to_owned());
    }
}
pub(super) fn vars_in(value:&str)->Vec<String>{
    let out=std::cell::RefCell::new(Vec::new());
    let _=bare(value,|name|{out.borrow_mut().push(name.to_owned());Some(String::new())});
    out.into_inner()
}
pub(super) fn folded(kind:&str,text:&str)->Result<String,String>{
    let call=|step,reply:&str|crate::loan(|dst|k::forma_import_folded(step,kind.as_bytes(),text.as_bytes(),reply.as_bytes(),dst).unwrap());
    let ask=call(0,"");
    let raw=match crate::check(std::str::from_utf8(&ask).unwrap(),&Vocab::default()){
        Ok(f)=>f.tokens[0].values.first().map_or_else(||call(2,""),|v|call(1,&v.css())),
        Err(e)=>e.first().map_or_else(||call(4,""),|d|call(3,&d.message))
    };
    let mut v=View(&raw);
    let ok=v.word()==0;
    let text=String::from_utf8(v.0.to_vec()).unwrap();
    if ok{Ok(text)}else{Err(text)}
}
