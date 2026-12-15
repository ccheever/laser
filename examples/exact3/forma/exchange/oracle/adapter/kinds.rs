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

pub(super) fn validated(s:Vec<u8>,typed:bool,n:usize)->Vec<u8>{
    let raw=crate::loan(|dst|k::forma_import_validate(&s,typed,dst).unwrap());
    let mut v=View(&raw);
    let mut messages=vec![None;n];
    while !v.0.is_empty(){
        let i=v.word() as usize;v.word();
        let op=super::operation(v.word(),&mut v);
        messages[i]=crate::edit::valid(&op).err().and_then(|ds|ds.into_iter().next()).map(|d|d.message);
    }
    crate::xwire::validation(s,&messages)
}
pub(super) fn unpack(s:&[u8],pool:&[u8],tab:&[u32])->Vec<Option<String>>{
    let raw=crate::loan(|dst|k::forma_import_result(s,pool,tab,dst).unwrap());
    let mut v=View(&raw);let mut out=vec![];
    while !v.0.is_empty(){out.push(super::optional(&mut v))}
    out
}
pub(super) fn unfolded(tokens:&[Mapped],axes:&[(String,Vec<String>)],design:&crate::Design,vocab:&Vocab)->Vec<Option<String>>{
    let s=validated(crate::xwire::packet(design,vocab,tokens,axes,&[],&[]),true,tokens.len());
    let mut tab=vec![0;12+16*tokens.len()+7*design.tokens.len()];
    let mut pool=vec![0;256];
    let init=k::forma_import_kinds(&s,&mut tab,&mut vec![0;s.len()]).unwrap();
    assert_eq!(init as usize,tokens.len());
    let mut q=vec![];
    let mut more=1;
    loop{
        while k::forma_import_reasons(&s,&q,&mut tab,&mut pool).unwrap()==u32::MAX{pool.resize(2*pool.len(),0)}
        if more==0{break}
        let src=crate::loan(|dst|k::forma_import_probe(&s,&mut tab,dst).unwrap());
        if src.is_empty()||crate::budget::spend(src.len() as u64).is_err(){break}
        q=crate::xwire::reply(&crate::check(std::str::from_utf8(&src).unwrap(),vocab));
        loop{
            more=k::forma_import_review(&s,&q,&mut tab).unwrap();
            if more!=u32::MAX{break}
            tab.resize(2*tab.len(),0)
        }
    }
    unpack(&s,&pool,&tab)
}
pub(super) fn refused(tokens:&[Mapped],(axes,owned):(&[(String,Vec<String>)],&[&str]),design:&crate::Design,vocab:&Vocab)->Result<Vec<Option<String>>,crate::Diagnostic>{
    let mut why=unfolded(tokens,axes,design,vocab);
    let mask:Vec<_>=why.iter().map(|w|w.is_some() as u8).collect();
    let mut order=vec![0;tokens.len()];
    let spec=k::forma_import_kept(&mask,&mut order).unwrap();
    crate::budget::spend(spec>>32).map_err(|m|crate::Diagnostic::new("forma-import-source",m,1,1))?;
    order.truncate(spec as u32 as usize);
    let laid:Vec<_>=order.iter().map(|&i|tokens[i as usize].clone()).collect();
    for (i,w) in order.into_iter().zip(super::landing::landing(&laid,axes,owned,design,vocab)?){
        why[i as usize]=w;
    }
    Ok(why)
}
