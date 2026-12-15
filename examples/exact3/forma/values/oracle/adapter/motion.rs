use crate::css::Item;
use crate::fold::{FoldError,Names,Named};
use crate::Kind;

fn ask(mode:u32,items:&[Item],mut names:Option<&mut dyn Names>)->Result<(u32,Vec<u8>),FoldError>{
    let (tag,bits,name,text)=match items {
        [Item::Dim(n,s)]=>(4,n.to_bits(),s.as_str(),""),
        [Item::Ident(s)]=>(0,0,s.as_str(),""),
        [Item::Func(f,_,s)]=>(6,0,f.as_str(),s.as_str()),
        [Item::Number(n)]=>(2,n.to_bits(),"",""),
        [_]=>(1,0,"",""), _=>(9,0,"",""),
    };
    let (mut code,mut ms,mut other)=(0,0,String::new());
    let mut out=vec![0;256];
    loop {
        let n=laser_forma::forma_motion(mode,tag,bits,name.as_bytes(),text.as_bytes(),code,ms,other.as_bytes(),&mut out).unwrap();
        if n==u32::MAX {out.resize(out.len()*2,0);continue;}
        let status=u32::from_le_bytes(out[..4].try_into().unwrap());
        if status==3 {
            (code,ms,other)=match names.as_deref_mut().unwrap().named(name)? {
                Named::Unknown=>(1,0,String::new()),
                Named::Duration(n)=>(2,n.to_bits(),String::new()),
                Named::Easing(v)=>(3,0,v),_=>(4,0,String::new())
            };
            continue;
        }
        let data=out[4..n as usize].to_vec();
        if mode>=2 && status!=0 {return Err(FoldError{id:match status {1=>"forma-kind",2=>"forma-unknown-token",_=>unreachable!()},message:String::from_utf8(data).unwrap()})}
        return Ok((status,data))
    }
}
pub(crate) fn keyword(name:&str)->Option<&'static str>{
    let (status,bytes)=ask(0,&[Item::Ident(name.to_owned())],None).unwrap();
    if status!=0 {return None}
    static POOL:std::sync::Mutex<Vec<&'static str>>=std::sync::Mutex::new(Vec::new());
    let mut pool=POOL.lock().unwrap();
    if let Some(s)=pool.iter().find(|x|x.as_bytes()==bytes){return Some(*s)}
    let s=String::from_utf8(bytes).unwrap().leak();
    pool.push(s);Some(s)
}
pub(crate) fn inferred(items:&[Item])->Option<Kind>{
    match ask(1,items,None).unwrap().0 {5=>Some(Kind::Duration),6=>Some(Kind::Easing),9=>None,_=>unreachable!()}
}
pub(crate) fn duration(items:&[Item],names:&mut dyn Names)->Result<f64,FoldError>{
    Ok(f64::from_le_bytes(ask(2,items,Some(names))?.1.try_into().unwrap()))
}
pub(crate) fn easing(items:&[Item],names:&mut dyn Names)->Result<String,FoldError>{
    Ok(String::from_utf8(ask(3,items,Some(names))?.1).unwrap())
}
