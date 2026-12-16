//! Convert a Read packet and dispatch the K planner's requests.
use super::*;
use crate::{k,View,budget::import_loan};
type Failure=Vec<Diagnostic>;

/// Plan the named files using the default vocabulary.
pub fn import(files:&[(String,String)],prefix:&str,design:&Design)->Result<Import,Failure>{
    import_with(files,prefix,design,&crate::Vocab::default())
}
/// Plan the named JSON files against this design and vocabulary.
pub fn import_with(files:&[(String,String)],prefix:&str,design:&Design,vocab:&crate::Vocab)->Result<Import,Failure>{
    let _work=crate::budget::Work::begin(crate::budget::IMPORT);
    let packet=read(files).map_err(|m|vec![Diagnostic::new("forma-import-source",m,1,1)])?;
    planned(packet,prefix,design,vocab)
}

pub(super) fn refusal(data:&[u8])->Failure{
    let mut v=View(data);
    let line=v.word();let col=v.word();let id=v.borrow();
    let key=["forma-axes","forma-import-axis","forma-import-source","forma-import-tuples","forma-value-depth","forma-value-size"]
        .into_iter().find(|s|*s==id).unwrap();
    vec![Diagnostic::new(key,v.text(),line,col)]
}
fn double<T:Default+Clone>(buf:&mut Vec<T>){
    buf.resize(buf.len().checked_mul(2).unwrap(),T::default());
}

struct TupleLoan{w:Vec<u32>,types:Vec<u32>,cache:Vec<u32>}
impl TupleLoan{
    fn new(tab:&[u32],i:u32)->Self{
        let mut w=vec![0;tab[7] as usize*2];
        let n=k::forma_dtcg_winners(tab,i,&mut w).unwrap();
        assert_ne!(n,u32::MAX);
        w.truncate(n as usize);
        Self{types:vec![0;w.len()/2],cache:vec![0;w.len()/2],w}
    }
}
fn reply(data:&mut Vec<u8>,text:Option<&str>){
    match text{
        Some(s)=>{u(data,1+u32::try_from(s.len()).unwrap());data.extend(s.as_bytes());}
        None=>u(data,0)
    }
}

fn observations(s:&[u8],tab:&mut Vec<u32>)->Result<Vec<u8>,Failure>{
    let mut stored=vec![0;1024];
    while k::forma_dtcg_observations(tab,&mut stored).unwrap()==u32::MAX{double(tab)}
    assert!(word(&stored,88)>=92, "missing observation pool");
    let mut previous=0;
    let mut loans:Vec<_>=(0..tab[3]).map(|i|TupleLoan::new(tab,i)).collect();
    let mut pool=vec![0;1024];
    let mut room=512usize;
    loop{
        let cursor=k::forma_dtcg_cursor(tab).unwrap();
        if cursor==0{break}
        assert_ne!(previous,cursor,"planner cursor did not advance");
        previous=cursor;
        let at=cursor as u32 as usize;
        let path=&s[at+4..at+4+word(s,at)];
        let TupleLoan{w,types,cache}=&mut loans[(cursor>>32) as usize];
        let mut answers=vec![];
        let result=loop{
            let mut dst=vec![0;room];
            let n=import_loan(|state|k::forma_dtcg_evaluate(s,w,path,&answers,types,cache,&mut pool,
                &mut vec![0;room/4],&mut vec![0;room/4],&mut vec![0;room/4],state,
                &mut vec![0;room],&mut vec![0;room],&mut vec![0;room],&mut vec![0;room],&mut dst).unwrap());
            if n==u32::MAX{room=room.checked_mul(2).unwrap();continue}
            if n==u32::MAX-1{double(&mut pool);continue}
            assert!(n>=4,"missing observation");
            dst.truncate(n as usize);
            if n<8||word(&dst,4)!=2{break dst}
            let answer=crate::import::colour_literal(std::str::from_utf8(&dst[8..]).unwrap());
            reply(&mut answers,answer.as_deref());
        };
        loop{
            let mut err=vec![0;room];
            let n=import_loan(|state|k::forma_dtcg_observe(s,&result,tab,&mut stored,state,&mut vec![0;room],&mut err).unwrap());
            if n==0{break}
            if n!=u32::MAX{return Err(refusal(&err[..n as usize]))}
            if stored.len()<=room{double(&mut stored)}
            else if word(&stored,88)>=stored.len()/2{double(&mut stored)}
            else{room=room.checked_mul(2).unwrap()}
        }
    }
    Ok(stored)
}

fn candidates(s:&[u8],tab:&mut [u32],pool:&[u8])->Result<Vec<Mapped>,Failure>{
    let mut room=256usize;
    loop{
        let mut err=vec![0;room];
        let n=import_loan(|state|k::forma_dtcg_cycles(tab,&mut vec![0;room],&mut vec![0;room],&mut vec![0;room],
            &mut vec![0;room],state,&mut vec![0;room],&mut err).unwrap());
        if n==0{break}
        if n!=u32::MAX{return Err(refusal(&err[..n as usize]))}
        room=room.checked_mul(2).unwrap();
    }
    let data=import_loan(|state|crate::loan(|out|{
        let len=out.len().max(256);
        k::forma_dtcg_choices(s,pool,tab,state,&mut vec![0;len],&mut vec![0;len],&mut vec![0;len],out).unwrap()
    }));
    let mut v=View(&data);
    if v.word()!=0{return Err(refusal(v.0))}
    let mut tokens=vec![];
    let kinds=[None,Some("length"),Some("number"),Some("box-shadow"),Some("text-shadow"),Some("duration"),Some("easing"),Some("type"),Some("family")];
    while !v.0.is_empty(){
        let _path=v.word();
        let kind=kinds[v.word() as usize];
        let name=v.text();let value=v.text();
        let whens=(0..v.word()).map(|_|{
            let conds=(0..v.word()).map(|_|(v.text(),v.text())).collect();
            (conds,v.text())
        }).collect();
        tokens.push(Mapped{name,value,whens,kind});
    }
    Ok(tokens)
}

pub(super) fn planned(read:Read,prefix:&str,design:&Design,vocab:&crate::Vocab)->Result<Import,Failure>{
    super::super::bounded(decisions(read,prefix,design,vocab))
}
fn decisions(read:Read,prefix:&str,design:&Design,vocab:&crate::Vocab)->Result<Import,Failure>{
    let mut s=read.packet();
    let d=crate::xwire::design(design,vocab);
    let mut room=1024usize;
    let mut tab=loop{
        let mut tab=vec![0;room];
        let mut err=vec![0;room];
        let n=import_loan(|state|k::forma_dtcg_prepare(&mut s,&d,prefix.as_bytes(),state,&mut tab,
            &mut vec![0;room],&mut vec![0;room],&mut vec![0;room],&mut err).unwrap());
        if n==0{break tab}
        if n!=u32::MAX{return Err(refusal(&err[..n as usize]))}
        room=room.checked_mul(2).unwrap();
        if s.len()-word(&s,88)<room{s.resize(word(&s,88)+room,0)}
    };
    let axes:Vec<(String,Vec<String>)>=links(&s,word(&s,20)).map(|r|(
        field_at(&s,r+4),links(&s,r+8).map(|item|field_at(&s,item+4)).collect()
    )).collect();
    let owned:Vec<&str>=axes.iter().map(|(a,_)|a.as_str()).collect();
    let pool=observations(&s,&mut tab)?;
    let tokens=candidates(&s,&mut tab,&pool)?;
    let why=other::refused(&tokens,(&axes,&owned),design,vocab).map_err(|d|vec![d])?;
    let mut replies=vec![];
    for msg in why{reply(&mut replies,msg.as_deref())}
    let report=crate::loan(|dst|{
        let room=dst.len().max(256);
        k::forma_dtcg_report(&s,&pool,&replies,&tab,&mut vec![0;tab[7] as usize],
            &mut vec![0;room/4],&mut vec![0;room],dst).unwrap()
    });
    let mut v=View(&report);
    let source=v.word() as usize;let mapped=v.word() as usize;let reported=v.word() as usize;
    let mut unmapped=vec![];
    for _ in 0..reported{
        let block=v.text();let name=v.text();let value=v.text();let why=v.text();let t=v.text();
        unmapped.push(Unmapped{block,name,value,why,token:(!t.is_empty()).then_some(t)});
    }
    let mut kept=vec![];
    while !v.0.is_empty(){kept.push(tokens[v.word() as usize].clone())}
    let ops=reconcile(design,&axes,&owned,&kept);
    Ok(Import{ops,offers:vec![],unmapped,counted:counted(source,mapped,reported)?,dials:vec![],pins:vec![],notes:vec![]})
}
