//! Import Tailwind theme keys and backing declarations.
use super::{engine::{self,Decl},kinds,theme_css as css,Import,Mapped,Unmapped};
use crate::{Design,Diagnostic,Vocab,k,twire,View};

/// Import against the default vocabulary.
pub fn import(css:&str,prefix:&str,design:&Design)->Result<Import,Vec<Diagnostic>>{
    import_with(css,prefix,design,&Vocab::default())
}

/// Import with the vocabulary used for checking the design.
pub fn import_with(css:&str,prefix:&str,design:&Design,vocab:&Vocab)->Result<Import,Vec<Diagnostic>>{
    let _work=crate::budget::Work::begin(crate::budget::IMPORT);
    super::bounded(resolve(css,prefix,design,vocab))
}

struct Cascade{
    decls:Vec<Decl>,names:engine::Names,items:Vec<twire::Other>,
    redefined:Vec<(String,String)>,shadowed:Vec<String>
}

fn cascade(src:Vec<css::Entry>,first:Option<usize>,prefix:&str,out:&mut Vec<Unmapped>)->Cascade{
    let entries=src.into_iter().map(|e|{
        let (kind,token)=css::name(&e.name,prefix,3);
        (e.seq,e.block,e.name,e.value,e.bits,kind,token)
    }).collect::<Vec<_>>();
    let data=twire::sheet(&entries,first.unwrap_or_default());
    let mut tab=vec![0;16*entries.len()+6+2*entries.iter().map(|e|e.2.len()+1).sum::<usize>()];
    let gone=crate::loan(|dst|k::forma_theme_slots(&data,&mut tab,dst).unwrap());
    let mut v=View(&gone);
    let report=|e:&twire::Entry,why|Unmapped{block:e.1.clone(),name:e.2.clone(),value:e.3.clone(),token:None,why};
    while let Some(i)=v.word().checked_sub(1){out.push(report(&entries[i as usize],v.text()))}
    let mut work=vec![0;6*entries.len()];
    let bytes=crate::loan(|dst|k::forma_theme_cascade(&data,&tab,&mut work,dst).unwrap());
    let mut v=View(&bytes);
    let shadowed=(0..v.word()).map(|_|entries[v.word() as usize].2.clone()).collect();
    let mut items=vec![];let mut redefined=vec![];
    while let Some(i)=v.word().checked_sub(1){
        let e=&entries[i as usize];let op=v.word();
        if op==0{items.push((e.2.clone(),e.3.clone(),e.6.clone(),e.5.clone(),e.1.clone(),kinds::vars_in(&e.3)))}
        else{
            if op==2{redefined.push((e.2.clone(),e.1.clone()))}
            out.push(report(e,v.text()))
        }
    }
    let mut decls=vec![];
    while !v.0.is_empty(){
        let e=&entries[v.word() as usize];let sides=v.word();let mut targets=vec![];
        if sides&1!=0{targets.push((None,false))}
        if sides&2!=0{targets.push((None,true))}
        decls.push((e.1.clone(),e.2.clone(),e.3.clone(),targets))
    }
    let names=engine::name(&decls,|key|k::forma_theme_key(&data,key.as_bytes(),&tab).unwrap()
        .checked_sub(1).map(|i|entries[i as usize].6.clone()));
    Cascade{decls,names,items,redefined,shadowed}
}

fn expand(data:&[u8],tab:&[u32],n:usize,jobs:&[u32])->Vec<u8>{
    let mut memo=vec![0;71+16*n];
    let mut text=vec![0;8192];
    let mut tmp=vec![0;8192];
    let mut pool=vec![0;8192+32*jobs.len()];
    let mut dst=vec![0;pool.len()];
    loop{
        let size=k::forma_theme_expand(data,tab,jobs,&mut memo,&mut text,&mut pool,&mut tmp,&mut dst).unwrap();
        if size!=u32::MAX{dst.truncate(size as usize);return dst}
        pool.resize(2*pool.len(),0);dst.resize(2*dst.len(),0);
        if text.len()<17*65537{text.resize(2*text.len(),0)}
        if tmp.len()<data.len()+32{tmp.resize(2*tmp.len(),0)}
    }
}

fn requests(plan:&Cascade,all:&[Mapped])->Vec<u8>{
    let items=&plan.items;
    let made=all.iter().map(|t|t.name.clone()).collect::<Vec<_>>();
    let colours=plan.names.names.iter().map(|(v,t)|(v.clone(),t.clone())).collect::<Vec<_>>();
    let data=twire::others(items,&plan.redefined,&plan.shadowed,&colours,&made);
    let mut tab=vec![0;21+22*items.len()+6*(plan.redefined.len()+plan.shadowed.len()+colours.len()+made.len())];
    let bytes=crate::loan(|dst|k::forma_theme_owners(&data,&mut tab,dst).unwrap());
    let mut v=View(&bytes);let mut actions:Vec<twire::Action>=vec![];let mut jobs=vec![];
    let token=|name:&str|{
        let b=crate::loan(|dst|k::forma_theme_substitute(&data,name.as_bytes(),&tab,dst).unwrap());
        (!b.is_empty()).then(||View(&b).text())
    };
    while !v.0.is_empty(){
        let id=v.word();
        if id!=0{
            actions.push((vec![(id as usize-1,0,Ok(String::new()))],Some(v.text())));
            continue
        }
        let mut values=vec![];
        for _ in 0..v.word(){
            let i=v.word();let op=v.word();
            let answer=if op==1{kinds::bare(&items[i as usize].1,token)}else{jobs.push(i);Ok(String::new())};
            values.push((i as usize,op,answer))
        }
        actions.push((values,None))
    }
    let raw=expand(&data,&tab,items.len(),&jobs);
    let mut v=View(&raw);
    for (keys,_) in &mut actions{
        for (_,op,answer) in keys{
            if *op<2{continue}
            let err=v.word()!=0;let value=v.text();
            *answer=if err{Err(value)}
                else if *op==4&&k::forma_theme_leading(value.as_bytes()).unwrap(){kinds::folded("number",&value)}
                else{Ok(value)}
        }
    }
    assert!(v.0.is_empty());
    twire::completed(data,items,&actions)
}

fn resolve(css:&str,prefix:&str,d:&Design,vocab:&Vocab)->Result<Import,Vec<Diagnostic>>{
    let sheet=css::read(css,true)?;let mut unmapped=sheet.unmapped;
    let plan=cascade(sheet.entries,sheet.first,prefix,&mut unmapped);
    let (mut all,fates)=engine::assemble(&plan.decls,&plan.names,&[],&super::colour_literal);
    let selected=css::decide(&plan.decls,&plan.names,&fates,true,&mut unmapped);
    let start=all.len();
    let data=requests(&plan,&all);
    let bytes=crate::loan(|dst|k::forma_theme_compose(&data,dst).unwrap());
    let mut v=View(&bytes);let mut made=vec![];
    while !v.0.is_empty(){
        let id=v.word();
        if id==0{for _ in 0..v.word(){unmapped.push(super::theme_report(&mut v))}continue}
        made.push(id as usize-1);
        all.push(Mapped{name:v.text(),kind:super::theme_kind(v.borrow()),value:v.text(),whens:vec![]})
    }
    let why=kinds::unfolded(&all,&[],d,vocab);
    let s=twire::review(data,&all,start,&made,&[],&why);
    let bytes=crate::loan(|dst|k::forma_theme_review(&s,dst).unwrap());
    let mut v=View(&bytes);
    let count=v.word() as usize;
    let mut tokens=(0..v.word()).map(|_|all[v.word() as usize].clone()).collect::<Vec<_>>();
    let mut sources=super::theme_sources(&mut v);
    super::theme_reports(&mut v,&mut unmapped);
    sources.extend(selected.sources);
    let moved=super::landing::settle(&mut tokens,&sources,(&[],&[]),d,vocab,&mut unmapped)?;
    let ops=super::reconcile(d,&[],&[],&tokens);
    let counted=super::theme_count(sheet.source,selected.mapped,count,moved,&unmapped,false)?;
    Ok(Import{ops,offers:vec![],counted,unmapped,dials:vec![],pins:vec![],notes:vec![]})
}
