use crate::twire::{Side,Answer};
thread_local!{
    static STAGE:std::cell::RefCell<Vec<u8>>=Default::default();
}
fn get_text(b:&mut &[u8])->String{
    let n=get_word(b) as usize;let t=&b[..n];*b=&b[n..];String::from_utf8(t.to_vec()).unwrap()
}
fn get_word(b:&mut &[u8])->u32{
    let n=u32::from_le_bytes(b[..4].try_into().unwrap());*b=&b[4..];n
}
fn maybe(b:&mut &[u8])->Option<String>{(get_word(b)!=0).then(||get_text(b))}
fn side_input(mut b:&[u8])->Vec<Side>{
    assert_eq!(get_word(&mut b),0);
    let mut rows=vec![];
    while !b.is_empty(){
        rows.push((get_word(&mut b),get_text(&mut b),get_text(&mut b),maybe(&mut b),maybe(&mut b),maybe(&mut b),get_text(&mut b),get_text(&mut b)))
    }
    rows
}
fn response(row:&Side)->Answer{
    let (_,_,shown,l,r,_,kind,_)=row;
    match kind.as_str(){
        "reported"=>(None,None,false),
        "colour"=>(l.as_deref().and_then(import::colour_literal),r.as_deref().and_then(import::colour_literal),false),
        "local"=>(import::unfolded(shown),None,false),
        _=>match (l,r){
            (Some(a),Some(b)) if a.trim()==b.trim()=>match import::kinds::bare(a,|_|None){
                Ok(v)=>(Some(v),None,false),Err(e)=>(Some(e),None,true)
            },
            _=>(None,None,false)
        }
    }
}
pub(crate) fn before(tokens:&[import::Mapped],reports:&[import::Unmapped]){
    let mut b=vec![];
    for t in tokens{
        string(&mut b,&t.name);string(&mut b,&t.value);string(&mut b,t.kind.unwrap_or(""));
    }
    let mut out=vec![];u(&mut out,b.len() as u32);out.extend(b);
    for r in reports{
        string(&mut out,&r.block);string(&mut out,&r.name);string(&mut out,&r.value);
        opt_text(&mut out,r.token.as_deref());string(&mut out,&r.why)
    }
    ORIGINAL.with_borrow_mut(|t|*t=(tokens.to_vec(),reports.len()));
    STAGE.with_borrow_mut(|x|*x=out)
}
fn proposals(text:&str,raw:&[u8]){
    let sides=side_input(raw);
    let responses=sides.iter().map(response).collect::<Vec<_>>();
    let data=crate::twire::sides(&sides,&responses);
    let mut calls=vec![];
    for (_,_,_,l,r,_,kind,_) in &sides{
        calls.push(match kind.as_str(){
            "colour"=>1,"local"=>2,"reported"=>0,
            _=> if l.as_ref().zip(r.as_ref()).is_some_and(|(x,y)|x.trim()==y.trim()){3}else{0}
        });
    }
    row(13,&data,&[],&calls);
    let d=crate::parse("forma t\n").unwrap();
    let _=import::astryx::import(text,"a",&d,&crate::Vocab::default());
    let result=STAGE.with_borrow_mut(std::mem::take);
    assert!(result.len()>=4);
    row(10,&data,&[],&result);
    let (why,chosen)=SELECTED.with_borrow_mut(std::mem::take);
    assert!(!chosen.is_empty());
    row(12,&crate::twire::replies(data,&why),&[],&chosen);
}

thread_local!{
    static SELECTED:std::cell::RefCell<(Vec<Option<String>>,Vec<u8>)>=Default::default();
    static ORIGINAL:std::cell::RefCell<(Vec<import::Mapped>,usize)>=Default::default();
}
pub(crate) fn reasons(why:&[Option<String>]){
    SELECTED.with_borrow_mut(|pair|pair.0=why.to_vec())
}
fn record_report(b:&mut Vec<u8>,r:&import::Unmapped){
    string(b,&r.block);string(b,&r.name);string(b,&r.value);opt_text(b,r.token.as_deref());string(b,&r.why)
}
pub(crate) fn after(mapped:usize,tokens:&[import::Mapped],sources:&[(String,Vec<import::Unmapped>)],reports:&[import::Unmapped]){
    let mut b=vec![];u(&mut b,mapped as u32);u(&mut b,tokens.len() as u32);
    let (original,start)=ORIGINAL.with_borrow_mut(std::mem::take);
    for token in tokens{u(&mut b,original.iter().position(|t|t==token).unwrap() as u32)}
    u(&mut b,sources.len() as u32);
    for (key,src) in sources{
        string(&mut b,key);u(&mut b,src.len() as u32);
        for item in src{record_report(&mut b,item)}
    }
    for item in &reports[start..]{record_report(&mut b,item)}
    SELECTED.with_borrow_mut(|pair|pair.1=b)
}
