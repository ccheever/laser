use contract_syntax::{Component,File};
use std::collections::HashSet;
use super::bridge::{actions as act,bindings,handler,inert,tree::Tree};

fn signature(c:&Component,file:&File,prop:&str)->Vec<u32>{
    let mut t=Tree::new(&file.components,Some(file));
    let key=t.id(&c.name);
    let id=t.id(prop);
    // At most eight authored arguments and six event arguments.
    let mut sig=vec![0;14];
    let n=handler::cli_inert_handler(&t.words,&t.offsets,&t.text,key,id,&mut sig).unwrap();
    sig.truncate(n.try_into().unwrap());
    sig
}

#[derive(Default)]
pub(super) struct Inert {
    pairs:Vec<u32>,
    starts:Vec<u32>,
    names:Vec<String>,
    declarations:String,
}

impl Inert {
    pub(super) fn new<'a>(components: impl IntoIterator<Item=&'a Component>,file:&File,
                          taken:&mut HashSet<String>)->Self {
        let mut tree=Tree::new(&file.components,Some(file));
        let mut queries=Vec::new();
        for c in components {
            let key=tree.id(&c.name);
            for p in &c.props {
                queries.extend([key,tree.id(&p.name)]);
            }
        }
        let count=queries.len()/2;
        let mut starts=vec![0;count+1];
        let mut pairs=vec![0;count];
        let grow=|size:usize| {
            let n=size.max(1).saturating_mul(2).min(u32::MAX as usize);
            assert!(n>size);
            n
        };
        loop {
            let n=bindings::cli_inert_collect(&tree.words,&tree.offsets,&tree.text,&queries,
                                               &mut pairs,&mut starts).unwrap();
            if n!=-1 { pairs.truncate(n.try_into().unwrap()); break; }
            pairs.resize(grow(pairs.len()),0);
        }
        let mut names=vec![String::new();count];
        let mut bytes=Vec::new();
        let mut ends=Vec::new();
        for key in taken.iter() {
            bytes.extend_from_slice(key.as_bytes());
            ends.push(bytes.len().try_into().unwrap());
        }
        let prefix=bytes.len();
        let initial=ends.len();
        ends.resize(initial+count,0);
        bytes.resize(prefix.saturating_add(128).min(u32::MAX as usize),0);
        let mut ids=vec![0;count];
        let mut order=vec![0;count];
        let mut out=vec![0;128];
        let n=loop {
            let n=bindings::cli_inert_publish(&pairs,&starts,initial.try_into().unwrap(),
                            &mut bytes,&mut ends,&mut order,&mut ids,&mut out).unwrap();
            if n!=-1 {break u64::try_from(n).unwrap();}
            if bytes.len()<u32::MAX as usize {bytes.resize(grow(bytes.len()),0);}
            out.resize(grow(out.len()),0);
        };
        let mut pos=prefix;
        for (id,&end) in ids.into_iter().zip(&ends[initial..]).take((n>>32) as usize) {
            let name=std::str::from_utf8(&bytes[pos..end as usize]).unwrap().to_owned();
            taken.insert(name.clone());
            names[id as usize]=name;
            pos=end as usize;
        }
        out.truncate(n as u32 as usize);
        Self{pairs,starts,names,declarations:String::from_utf8(out).unwrap()}
    }

    pub(super) fn action(&self,c:&Component,file:&File,prop:&str)->String {
        let sig=signature(c,file,prop);
        let i=act::cli_inert_action(&self.pairs,&self.starts,&sig).unwrap();
        self.names.get(i as usize).cloned().unwrap_or_else(||"noop".into())
    }

    pub(super) fn declarations(&self)->String {
        self.declarations.clone()
    }
}

fn bits(c:&Component,file:Option<&File>,prop:&str)->u32 {
    let components=file.map_or(std::slice::from_ref(c),|f|f.components.as_slice());
    let mut t=Tree::new(components,file);
    let key=t.id(&c.name);
    let id=t.id(prop);
    let mut q=vec![0;t.words.len()+2];
    inert::cli_inert_sinks(&t.words,key,id,&mut q).unwrap().try_into().unwrap()
}

pub(super) fn names_symbol(c:&Component,prop:&str)->bool {bits(c,None,prop)&1!=0}
pub(super) fn shows_image(c:&Component,f:&File,prop:&str)->bool {bits(c,Some(f),prop)&2!=0}
pub(super) fn draws_path(c:&Component,f:&File,prop:&str)->bool {bits(c,Some(f),prop)&4!=0}
pub(super) fn style_sample(c:&Component,f:&File,prop:&str)->Option<&'static str> {
    match bits(c,Some(f),prop)&24 {
        8=>Some("-exact-label"), 16=>Some("24px"),_=>None
    }
}

pub(super) fn role(prop:&str)->&'static str {
    exact_kernel_style::generated::SYMBOL_ROLES[act::cli_inert_role(prop.as_bytes()).unwrap() as usize]
}

pub(super) fn compared_literals(c:&Component,prop:&str,ne:bool)->Vec<String> {
    let mut t=Tree::new(std::slice::from_ref(c),None);
    let key=t.id(&c.name);
    let id=t.id(prop);
    let mut buf=vec![0;t.words.len()];
    let n=inert::cli_inert_compared(&t.words,key,id,ne,&mut buf).unwrap();
    buf[..usize::try_from(n).unwrap()].iter().map(|&i|t.strings[i as usize].clone()).collect()
}
