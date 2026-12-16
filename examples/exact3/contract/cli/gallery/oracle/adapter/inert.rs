use contract_syntax::{Component,File};
use std::collections::HashSet;
use super::bridge::{actions as act,handler,inert,tree::Tree};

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

fn write(mut f: impl FnMut(&mut [u8])->i64)->String {
    let mut dst=vec![0;128];
    loop {
        let n=f(&mut dst);
        if n==-1 && dst.len()<u32::MAX as usize {
            dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0);
            continue;
        }
        dst.truncate(n.try_into().unwrap());
        return String::from_utf8(dst).unwrap();
    }
}

#[derive(Default)]
pub(super) struct Inert {
    pairs:Vec<u32>,
    starts:Vec<u32>,
    order:Vec<u32>,
    names:Vec<String>,
}

impl Inert {
    pub(super) fn new<'a>(components: impl IntoIterator<Item=&'a Component>,file:&File,
                          taken:&mut HashSet<String>)->Self {
        let mut s=Self::default();
        s.starts.push(0);
        for c in components {
            for p in &c.props {
                s.pairs.extend(signature(c,file,&p.name));
                s.starts.push(s.pairs.len().try_into().unwrap());
            }
        }
        s.order.resize(s.starts.len(),0);
        let n=act::cli_inert_new(&s.pairs,&s.starts,&mut s.order).unwrap();
        s.order.truncate(n.try_into().unwrap());
        s.names.resize(s.starts.len(),String::new());
        // Names are reserved in encounter order before sorted publication.
        let mut first=s.order.clone();
        first.sort_unstable();
        for i in first {
            let stem=write(|dst|act::cli_inert_stem(s.signature(i),dst).unwrap());
            s.names[i as usize]=super::unique(&stem,taken);
        }
        s
    }

    fn signature(&self,i:u32)->&[u32] {
        let n=i as usize;
        &self.pairs[self.starts[n] as usize..self.starts[n+1] as usize]
    }

    pub(super) fn action(&self,c:&Component,file:&File,prop:&str)->String {
        let sig=signature(c,file,prop);
        let i=act::cli_inert_action(&self.pairs,&self.starts,&sig).unwrap();
        self.names.get(i as usize).cloned().unwrap_or_else(||"noop".into())
    }

    pub(super) fn declarations(&self)->String {
        self.order.iter().map(|&i| {
            let name=&self.names[i as usize];
            write(|dst|act::cli_inert_declarations(name.as_bytes(),self.signature(i),dst).unwrap())
        }).collect()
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
