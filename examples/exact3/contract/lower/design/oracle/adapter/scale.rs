use crate::cx::LowerCx;
use exact_forma::Kind;

fn encode(values:&[String])->Vec<u8> {
    let mut data=Vec::new();
    for value in values {
        data.extend(u32::try_from(value.len()).unwrap().to_le_bytes());
        data.extend(value.as_bytes());
    }
    data
}

fn declarations(names:&[String],query:&str)->(Vec<u8>,String) {
    let packet=encode(names);
    let mut data=vec![0;packet.len()+4*names.len()];
    let mut out=vec![0;256];
    let n=crate::ffi::cl_theme_scale_names(&packet,query.as_bytes(),&mut data,&mut out).unwrap();
    assert_ne!(n,u64::MAX);
    data.truncate((n>>32) as usize);
    out.truncate(n as u32 as usize);
    (data,String::from_utf8(out).unwrap())
}

pub(super) fn declare(cx:&mut LowerCx,names:Vec<String>) {
    let (data,_)=declarations(&names,"");
    let mut bytes=data.as_slice();
    let mut result=Vec::new();
    while !bytes.is_empty() {
        let n=u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        assert_eq!(&bytes[4..8],&[0;4]);
        result.push(std::str::from_utf8(&bytes[8..8+n]).unwrap().to_owned());
        bytes=&bytes[8+n..];
    }
    cx.scale_declared=result;
}

pub(super) fn values(cx:&LowerCx,query:&str)->Option<Vec<String>> {
    let (_,text)=declarations(&cx.scale_declared,query);
    (!text.is_empty()).then(||text.split('|').map(str::to_owned).collect())
}

fn batch(job:u32,kind:Kind,values:&[String],key:&str)->(Vec<String>,String,u32) {
    let kind=match kind {Kind::Length=>1,Kind::BoxShadow=>2,Kind::TextShadow=>3,_=>0};
    let packet=encode(values);
    let width=values.iter().map(String::len).max().unwrap_or(0);
    let folds=1+width/8;
    let css=width+64*folds;
    let mut data=vec![0;48*packet.len()+448*values.len()];
    let mut ranges=vec![0;10*values.len()];
    let mut dst=vec![0;512+key.len()+width+css];
    let n=crate::ffi::cl_theme_scale_tuples(job,kind,&packet,key.as_bytes(),&mut data,
        &mut vec![0;width],&mut vec![0;width+6*folds],&mut vec![0;css+32],
        &mut vec![0;css],&mut dst,&mut vec![0;4*folds],&mut vec![0;folds],&mut ranges).unwrap();
    assert_ne!(n,u32::MAX);
    if job==1 {
        let items=ranges[..2*n as usize].chunks_exact(2).map(|r|
            std::str::from_utf8(&data[r[0] as usize..r[1] as usize]).unwrap().to_owned()).collect();
        (items,String::new(),0)
    } else {
        dst.truncate(n as usize);
        (Vec::new(),String::from_utf8(dst).unwrap(),ranges.first().copied().unwrap_or(0))
    }
}

pub(super) fn refusal(kind:Kind,name:&str,values:&[String])->Option<(&'static str,String)> {
    let (_,text,id)=batch(0,kind,values,name);
    match id {
        0=>None,
        1=>Some(("forma-kind",text)),
        2=>Some(("forma-base-expression",text)),
        _=>unreachable!(),
    }
}

pub(super) fn expanded(kind:Kind,values:&[String])->Vec<String> {
    batch(1,kind,values,"").0
}

pub(super) fn place(kind:Kind,values:&[String],px:&str)->Option<String> {
    let (_,text,_)=batch(2,kind,values,px);
    (!text.is_empty()).then_some(text)
}
