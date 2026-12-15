//! Resolve Astryx packages and offer operations on a Forma design.
use crate::{Design,Diagnostic,Vocab,View,k,twire};
use super::{Import,Unmapped};

/// Import the resolved light, dark and local values of a theme.
pub fn import(json:&str,prefix:&str,design:&Design,vocab:&Vocab)->Result<Import,Vec<Diagnostic>>{
    let _work=crate::budget::Work::begin(crate::budget::IMPORT);
    super::bounded(resolve(json,prefix,design,vocab))
}

fn read(json:&str,prefix:&str)->Result<Vec<twire::Side>,Vec<Diagnostic>>{
    let s=super::read_json(json,false);
    let mut tmp=vec![0;256];
    let mut tab=vec![0;128];
    let raw=crate::loan(|dst|{
        let n=k::forma_import_astryx_import(&s,prefix.as_bytes(),&mut tab,&mut tmp,dst).unwrap();
        if n==u32::MAX{tmp.resize(tmp.len()*2,0);tab.resize(tab.len()*2,0)}
        n
    });
    let mut v=View(&raw);let mut rows=vec![];
    if v.word()!=0{return Err(vec![super::theme_diagnostic(&mut v)])}
    while !v.0.is_empty(){
        rows.push((v.word(),v.text(),v.text(),super::theme_optional(&mut v),super::theme_optional(&mut v),super::theme_optional(&mut v),v.text(),v.text()))
    }
    Ok(rows)
}

fn answers(rows:&[twire::Side])->Vec<u8>{
    let mut replies=vec![(None,None,false);rows.len()];
    let s=twire::sides(rows,&replies);
    let mut calls=vec![0;rows.len()];
    assert_eq!(k::forma_theme_queries(&s,&mut calls).unwrap() as usize,rows.len());
    for ((request,q),(_,_,shown,l,r,_,_,_)) in calls.into_iter().zip(&mut replies).zip(rows){
        *q=match request{
            0=>continue,
            1=>(l.as_deref().and_then(super::colour_literal),r.as_deref().and_then(super::colour_literal),false),
            2=>(super::unfolded(shown),None,false),
            3=>match super::kinds::bare(l.as_deref().unwrap(),|_|None){
                Ok(text)=>(Some(text),None,false),
                Err(why)=>(Some(why),None,true)
            },
            _=>unreachable!()
        }
    }
    twire::sides(rows,&replies)
}

fn resolve(json:&str,prefix:&str,d:&Design,vocab:&Vocab)->Result<Import,Vec<Diagnostic>>{
    let rows=read(json,prefix)?;
    let s=answers(&rows);
    let mut tab=vec![0;12*rows.len()+5];
    let mut dst=vec![0;256];let mut err=vec![0;256];
    let mut unmapped:Vec<Unmapped>=vec![];
    let mut all=vec![];
    loop{
        let n=k::forma_theme_palette(&s,&mut tab,&mut dst,&mut err).unwrap();
        if n as u32==u32::MAX{dst.resize(2*dst.len(),0);err.resize(2*err.len(),0);continue}
        let mut v=View(&dst[..n as u32 as usize]);
        while !v.0.is_empty(){
            let name=v.text();let value=v.text();let kind=super::theme_kind(v.borrow());
            all.push(super::Mapped{name,value,kind,whens:vec![]})
        }
        super::theme_reports(&mut View(&err[..(n>>32) as usize]),&mut unmapped);
        break
    }
    let why=super::kinds::unfolded(&all,&[],d,vocab);
    let data=twire::replies(s,&why);
    let bytes=crate::loan(|dst|k::forma_theme_carried(&data,&tab,dst).unwrap());
    let mut v=View(&bytes);
    let mapped=v.word() as usize;
    let mut tokens=(0..v.word()).map(|_|all[v.word() as usize].clone()).collect::<Vec<_>>();
    let sources=super::theme_sources(&mut v);
    super::theme_reports(&mut v,&mut unmapped);
    let moved=super::theme_settle(&mut tokens,(sources,&[]),(&[],&[]),d,vocab,&mut unmapped)?;
    let ops=super::reconcile(d,&[],&[],&tokens);
    let offers=super::theme_offers(false,prefix,d,vocab,&[],&tokens);
    let counted=super::theme_count(rows.len(),mapped,0,moved,&unmapped,false)?;
    Ok(Import{ops,offers,counted,unmapped,dials:vec![],pins:vec![],notes:vec![]})
}
