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
    super::colour_literal(value).or_else(||{
        let mut tmp=vec![0;value.len()];
        let text=crate::text(|dst|k::forma_theme_hsl(value.as_bytes(),&mut tmp,dst).unwrap());
        if text.is_empty(){None}else{super::colour_literal(&text)}
    })
}
pub(super) fn read(css:&str,tail:bool)->Result<Sheet,Vec<Diagnostic>>{
    let (blocks,deep)=super::css_read(css);
    super::source_read(&blocks,&deep)?;
    let custom=if tail{
        let text=super::strip_comments(css);
        let mut tmp=vec![0;text.len()];
        crate::loan(|dst|k::forma_theme_variant(text.as_bytes(),&mut tmp,dst).unwrap())
    }else{vec![]};
    let mut sheet=Sheet{source:deep.len(),unmapped:vec![],decls:vec![],entries:vec![],first:None};
    for d in deep{
        let bytes=crate::loan(|dst|k::forma_theme_deep(d.why.as_bytes(),d.prelude.as_bytes(),d.line as u32,dst).unwrap());
        sheet.unmapped.push(super::theme_report(&mut View(&bytes)))
    }
    for (seq,block) in blocks.into_iter().enumerate(){
        let s=pack(&block.context);
        let mut tmp=vec![0;s.len()];
        let cmd=crate::loan(|dst|k::forma_theme_context(&s,&custom,tail,&mut tmp,dst).unwrap());
        let mut v=View(&cmd);let op=v.word();
        if op==0{continue}
        let label=v.text();
        let mut targets=vec![];let mut bits=0;
        let mut refused=None;
        match op{
            1|4=>{
                if op==4{sheet.first.get_or_insert(seq);}
                refused=Some(String::from_utf8(v.0.to_vec()).unwrap())
            },
            2=>{bits=v.word()|8;sheet.first.get_or_insert(seq);}
            3=>{
                let dark=v.word()!=0;
                let mut rules=vec![];
                while !v.0.is_empty(){rules.push(&block.context[v.word() as usize])}
                let list=pack(&engine::nested(&rules));
                let mut tmp=vec![0;list.len()];let mut buf=vec![0;list.len()+128];let mut err=buf.clone();
                let raw=crate::loan(|dst|k::forma_theme_classify(&list,tail,dark,!rules.is_empty(),&mut tmp,&mut buf,&mut err,dst).unwrap());
                let mut v=View(&raw);
                if v.word()==1{refused=Some(String::from_utf8(v.0.to_vec()).unwrap())}
                else if tail{bits=v.word()}
                else{while !v.0.is_empty(){
                    let dark=v.word()!=0;let name=v.text();targets.push(((!name.is_empty()).then_some(name),dark))
                }}
            }
            _=>unreachable!()
        }
        sheet.source+=block.decls.len();
        for (name,value) in block.decls{
            if let Some(why)=&refused{
                sheet.unmapped.push(Unmapped{block:label.clone(),name,value,why:why.clone(),token:None})
            }else if tail{sheet.entries.push(Entry{seq,block:label.clone(),name,value,bits})}
            else{sheet.decls.push((label.clone(),name,value,targets.clone()))}
        }
    }
    Ok(sheet)
}

pub(super) struct Decisions{
    pub mapped:usize,
    pub other:Vec<(usize,u32)>,
    pub sources:Vec<(String,Vec<Unmapped>)>,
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
    let sources=super::theme_sources(&mut v);
    super::theme_reports(&mut v,out);
    Decisions{mapped,other,sources,data,tab}
}
pub(super) fn name(var:&str,prefix:&str,mode:u32)->(String,String){
    let raw=crate::loan(|dst|k::forma_theme_name(mode,var.as_bytes(),prefix.as_bytes(),dst).unwrap());
    let mut v=View(&raw);
    (v.text(),String::from_utf8(v.0.to_vec()).unwrap())
}
