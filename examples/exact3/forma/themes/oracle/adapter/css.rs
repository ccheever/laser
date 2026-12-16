use super::{engine,Unmapped};
use crate::{k,View,Diagnostic};

pub(super) struct Entry{
    pub seq:usize,pub block:String,pub name:String,pub value:String,pub bits:u32,
}
pub(super) struct Sheet{
    pub source:usize,pub unmapped:Vec<Unmapped>,pub decls:Vec<engine::Decl>,
    pub entries:Vec<Entry>,pub first:Option<usize>
}
fn pack(values:&[String])->Vec<u8>{
    let mut b=vec![];
    for t in values{b.extend(u32::try_from(t.len()).unwrap().to_le_bytes());b.extend(t.as_bytes())}
    b
}
pub(super) fn literal(value:&str)->Option<String>{
    let mut tmp=vec![0;value.len()];
    let mut buf=vec![0;value.len()+5];
    let mut reply:Option<String>=None;
    let mut phase=0;
    loop{
        let cmd=crate::loan(|dst|k::forma_theme_literal(phase,value.as_bytes(),
            reply.as_deref().unwrap_or_default().as_bytes(),reply.is_some(),&mut tmp,&mut buf,dst).unwrap());
        let Some((&tag,body))=cmd.split_first() else{return None};
        let text=std::str::from_utf8(body).unwrap();
        phase=tag.into();
        match tag{
            1|3=>reply=super::colour_literal(text),
            4=>return Some(text.to_owned()),
            _=>unreachable!()
        }
    }
}
pub(super) fn read(css:&str,tail:bool)->Result<Sheet,Vec<Diagnostic>>{
    let (blocks,deep)=super::css_read(css);
    super::source_read(&blocks,&deep)?;
    let custom=if tail{
        let text=super::strip_comments(css);
        let mut tmp=vec![0;text.len()];
        crate::loan(|dst|k::forma_theme_variant(text.as_bytes(),&mut tmp,dst).unwrap())
    }else{vec![]};
    let skipped=deep.len().try_into().unwrap();
    let mut packet=vec![];
    for block in &blocks{
        let s=pack(&block.context);
        let mut tmp=vec![0;s.len()];
        let cmd=crate::loan(|dst|k::forma_theme_context(&s,&custom,tail,&mut tmp,dst).unwrap());
        let mut v=View(&cmd);
        let reply=match v.word(){
            3=>{
                let _label=v.borrow();
                let dark=v.word()!=0;
                let mut rules=vec![];
                while !v.0.is_empty(){rules.push(&block.context[v.word() as usize])}
                let list=pack(&engine::nested(&rules));
                let mut tmp=vec![0;list.len()];let mut buf=vec![0;list.len()+128];let mut err=buf.clone();
                crate::loan(|dst|k::forma_theme_classify(&list,tail,dark,!rules.is_empty(),&mut tmp,&mut buf,&mut err,dst).unwrap())
            }
            0|1|2|4=>vec![],
            _=>unreachable!()
        };
        packet.extend(u32::try_from(block.decls.len()).unwrap().to_le_bytes());
        for b in [cmd,reply]{packet.extend(u32::try_from(b.len()).unwrap().to_le_bytes());packet.extend(b)}
    }
    let mut rows=vec![0;5*blocks.len()];
    let stream=crate::loan(|dst|k::forma_theme_sheet(&packet,skipped,tail,&mut rows,dst).unwrap());
    let mut r=View(&stream);
    let source=r.word() as usize;let first=r.word().checked_sub(1).map(|i|i as usize);
    let mut sheet=Sheet{source,first,unmapped:vec![],decls:vec![],entries:vec![]};
    for d in deep{
        let bytes=crate::loan(|dst|k::forma_theme_deep(d.why.as_bytes(),d.prelude.as_bytes(),d.line as u32,dst).unwrap());
        sheet.unmapped.push(super::theme_report(&mut View(&bytes)))
    }
    for (seq,block) in blocks.into_iter().enumerate(){
        let op=r.word();
        if op==0{continue}
        let label=r.text();
        match op{
            1=>{
                let why=r.text();
                sheet.unmapped.extend(block.decls.into_iter().map(|(name,value)|
                    Unmapped{block:label.clone(),name,value,why:why.clone(),token:None}))
            }
            2=>{
                let bits=r.word();
                sheet.entries.extend(block.decls.into_iter().map(|(name,value)|
                    Entry{seq,block:label.clone(),name,value,bits}))
            }
            3=>{
                let n=r.word() as usize;
                let (payload,rest)=r.0.split_at(n);r.0=rest;
                let mut v=View(payload);
                let mut targets=vec![];
                while !v.0.is_empty(){
                    let dark=v.word()!=0;let name=v.text();targets.push(((!name.is_empty()).then_some(name),dark))
                }
                sheet.decls.extend(block.decls.into_iter().map(|(name,value)|
                    (label.clone(),name,value,targets.clone())))
            }
            _=>unreachable!()
        }
    }
    assert!(r.0.is_empty());
    Ok(sheet)
}

pub(super) struct Decisions{
    pub mapped:usize,
    pub other:Vec<(usize,u32)>,
    pub sources:Vec<u8>,
    pub data:Vec<u8>,pub tab:Vec<u32>
}
pub(super) fn decide(decls:&[engine::Decl],names:&engine::Names,fates:&[engine::Fate],tail:bool,out:&mut Vec<Unmapped>)->Decisions{
    let replies=decls.iter().zip(fates).map(|((_,_,value,_),f)|{
        if *f==engine::Fate::NotColour && k::forma_theme_probe_colour(value.as_bytes(),tail).unwrap(){
            super::unfolded(value)
        }else{None}
    }).collect::<Vec<_>>();
    let data=crate::twire::fates(decls,names,fates,&replies);
    let n=decls.len();let mut tags=vec![0;n];let mut tab=vec![0;11*n+3];
    if !tail{assert_eq!(k::forma_theme_through(&data,&mut tab,&mut tags).unwrap() as usize,n)}
    let raw=crate::loan(|dst|k::forma_theme_fates(&data,&tags,tail,&mut tab,dst).unwrap());
    let mut v=View(&raw);
    let mapped=v.word() as usize;
    let other=(0..v.word()).map(|_|(v.word() as usize,v.word())).collect();
    let sources=super::theme_sources(&mut v).to_vec();
    super::theme_reports(&mut v,out);
    Decisions{mapped,other,sources,data,tab}
}
pub(super) fn name(var:&str,prefix:&str,mode:u32)->(String,String){
    let raw=crate::loan(|dst|k::forma_theme_name(mode,var.as_bytes(),prefix.as_bytes(),dst).unwrap());
    let mut v=View(&raw);
    (v.text(),String::from_utf8(v.0.to_vec()).unwrap())
}
