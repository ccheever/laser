//! Import shadcn theme blocks.
use super::{engine::{self,Decl,Names},theme_css as css,Import,Mapped,Unmapped};
use crate::{k,twire,xwire,View,Design,Diagnostic,Vocab};

fn axis(decls:&[Decl],design:&Design,vocab:&Vocab)->Result<Vec<String>,Vec<Diagnostic>>{
    let data=xwire::declarations(decls,None,&[],&[]);
    let n=decls.iter().map(|d|d.3.len()).sum::<usize>();
    let mut tab=vec![0;5*(2*n+1)];
    let d=xwire::design(design,vocab);
    let bytes=crate::loan(|dst|k::forma_import_shadcn_import(&data,&d,&mut tab,dst).unwrap());
    let mut v=View(&bytes);
    if v.word()!=0{return Err(vec![super::theme_diagnostic(&mut v)])}
    let mut values=vec![];
    while !v.0.is_empty(){values.push(v.text())}
    Ok(values)
}

fn select(decls:&[Decl],names:&Names,themes:&[String],full:&[Decl],plan:&css::Decisions)->Vec<twire::Draft>{
    let data=xwire::declarations(decls,Some(names),&[],themes);
    let n=decls.len();let m=decls.iter().map(|d|d.3.len()).sum::<usize>();
    let mut tab=vec![0;4+6*n+11*(2*m+1)];let mut order=vec![0;m];
    assert_ne!(k::forma_import_winners(&data,&mut tab,&mut order).unwrap(),u32::MAX);
    let mut work=vec![0;3*n];
    let raw=crate::loan(|dst|k::forma_theme_select(&data,&tab,&mut work,dst).unwrap());
    let token=|key:&str|{
        let id=k::forma_theme_token_of(&plan.data,key.as_bytes(),&plan.tab).unwrap();
        id.checked_sub(1).map(|i|names.names[&full[i as usize].1].clone())
    };
    let mut v=View(&raw);let mut rows=vec![];
    while !v.0.is_empty(){
        let own=(0..v.word()).map(|_|v.word() as usize).collect::<Vec<_>>();
        let kind=["","length","box-shadow","family"][plan.other[own[0]].1 as usize];
        let msg=v.text();let mut values=vec![];
        let mut why=(!msg.is_empty()).then_some(msg);
        if why.is_none(){
            for _ in 0..v.word(){
                let theme=v.text();let text=v.borrow();
                if why.is_some(){continue}
                match super::kinds::bare(text,token){
                    Ok(value)=>values.push((theme,value)),Err(e)=>why=Some(e)
                }
            }
        }
        rows.push((own,kind.to_string(),values,why))
    }
    rows
}

fn propose(data:&[u8],tokens:&mut Vec<Mapped>,unmapped:&mut Vec<Unmapped>)->Vec<usize>{
    let bytes=crate::loan(|dst|k::forma_theme_drafts(data,dst).unwrap());
    let mut v=View(&bytes);let mut made=vec![];
    while !v.0.is_empty(){
        let id=v.word();
        if id==0{for _ in 0..v.word(){unmapped.push(super::theme_report(&mut v))}continue}
        made.push(id as usize-1);
        let name=v.text();let kind=super::theme_kind(v.borrow());let value=v.text();
        let whens=(0..v.word()).map(|_|(vec![("theme".into(),v.text())],v.text())).collect();
        tokens.push(Mapped{name,kind,value,whens})
    }
    made
}

fn radius(prefix:&str,tokens:&mut Vec<Mapped>,vars:&[String])->Vec<twire::Extra>{
    let s=twire::radius(tokens,vars);
    let mut tmp=vec![0;prefix.len()+16];
    let bytes=crate::loan(|dst|k::forma_theme_radius(&s,prefix.as_bytes(),&mut tmp,dst).unwrap());
    let mut v=View(&bytes);let mut extra=vec![];
    while !v.0.is_empty(){
        tokens.push(Mapped{name:v.text(),kind:Some("length"),value:v.text(),whens:vec![]});
        extra.push((v.text(),v.text()))
    }
    extra
}

/// Plan an import and its role offers.
pub fn import(css:&str,prefix:&str,design:&Design,vocab:&Vocab)->Result<Import,Vec<Diagnostic>>{
    let _work=crate::budget::Work::begin(crate::budget::IMPORT);
    super::bounded(resolve(css,prefix,design,vocab))
}

fn resolve(css:&str,prefix:&str,d:&Design,vocab:&Vocab)->Result<Import,Vec<Diagnostic>>{
    let sheet=css::read(css,false)?;
    let decls=sheet.decls;let mut unmapped=sheet.unmapped;
    let themes=axis(&decls,d,vocab)?;
    let names=engine::name(&decls,|key|Some(css::name(key,prefix,2).1));
    let (mut all,fates)=engine::assemble(&decls,&names,&themes,&css::literal);
    let plan=css::decide(&decls,&names,&fates,false,&mut unmapped);
    let axes=if themes.is_empty(){vec![]}else{
        vec![("theme".into(),std::iter::once("default".to_string()).chain(themes.iter().cloned()).collect())]
    };
    let start=all.len();
    let other=plan.other.iter().map(|&(i,_)|decls[i].clone()).collect::<Vec<_>>();
    let rows=select(&other,&names,&themes,&decls,&plan);
    let data=twire::drafts(&other,&names,&rows);
    let made=propose(&data,&mut all,&mut unmapped);
    let vars=made.iter().map(|&i|other[rows[i].0[0]].1.clone()).collect::<Vec<_>>();
    let extra=radius(prefix,&mut all,&vars);
    let why=super::kinds::unfolded(&all,&axes,d,vocab);
    let s=twire::review(data,&all,start,&made,&extra,&why);
    let bytes=crate::loan(|dst|k::forma_theme_review(&s,dst).unwrap());
    let mut v=View(&bytes);
    let count=v.word() as usize;
    let mut tokens=(0..v.word()).map(|_|all[v.word() as usize].clone()).collect::<Vec<_>>();
    let mut sources=super::theme_sources(&mut v);
    super::theme_reports(&mut v,&mut unmapped);
    sources.extend(plan.sources);
    let owned=&["theme"];
    let moved=super::landing::settle(&mut tokens,&sources,(&axes,owned),d,vocab,&mut unmapped)?;
    let ops=super::reconcile(d,&axes,owned,&tokens);
    let offers=super::theme_offers(true,prefix,d,vocab,&axes,&tokens);
    let counted=super::theme_count(sheet.source,plan.mapped,count,moved,&unmapped,true)?;
    Ok(Import{ops,offers,counted,unmapped,dials:vec![],pins:vec![],notes:vec![]})
}
