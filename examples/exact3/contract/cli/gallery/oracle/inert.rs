#[path="abi/inert.rs"] pub mod sinks;
#[path="abi/handler.rs"] pub mod handler;
pub mod tree;
use std::collections::HashSet;

use contract_syntax::{Component,File};
#[path="stock_inert.rs"] mod stock;
include!("unique.in");

fn term(x:&str)->u32 {
    let names=include_str!("names.txt");
    names.split('|').position(|s|s==x).map(|i|i as u32)
        .or_else(||x.strip_prefix('a')?.parse::<u32>().ok().map(|n|n+1000)).unwrap()
}

fn compare(file:&File,c:&Component) {
    let mut t=tree::Tree::new(&file.components,Some(file));
    let component=t.id(&c.name);
    for p in &c.props {
        let name=&p.name;
        let prop=t.id(name);
        let mut flags=stock::names_symbol(c,name) as u32;
        flags|=(stock::shows_image(c,file,name) as u32)<<1;
        flags|=(stock::draws_path(c,file,name) as u32)<<2;
        flags|=match stock::style_sample(c,file,name) {
            Some("-exact-label")=>8,Some("24px")=>16,None=>0,_=>unreachable!()
        };
        let mut scratch=vec![0; t.words.len()+2];
        let bits=sinks::cli_inert_sinks(&t.words,component,prop,&mut scratch).unwrap();
        assert_eq!(bits,i64::from(flags),"{} {name}",c.name);
        let mut responses=vec![vec![flags]];
        for ne in [false,true] {
            let values=stock::compared_literals(c,name,ne);
            let ids:Vec<_>=values.iter().map(|s|t.id(s)).collect();
            let n=sinks::cli_inert_compared(&t.words,component,prop,ne,&mut scratch).unwrap();
            assert_eq!(&scratch[..n as usize],&ids,"{} {name}",c.name);
            responses.push(ids);
        }
        let signature:Vec<_>=stock::oracle_handler(c,file,name).unwrap_or_default().iter()
            .map(|&(k,ty)|term(k)|(term(ty)<<16)).collect();
        let n=handler::cli_inert_handler(&t.words,&t.offsets,&t.text,component,prop,&mut scratch).unwrap();
        assert_eq!(&scratch[..n as usize],&signature,"{} {name}",c.name);
        responses.push(signature);
        println!("{}\t{}\t{:?}\t{:?}\t{:?}\t{:?}",component,prop,t.words,t.offsets,t.text,responses);
    }
}

include!("measurement.in");
fn main() {
    if std::env::args().nth(1).as_deref()==Some("bench"){
        let inputs=include!("fixtures.in");
        let file=contract_syntax::parse(inputs.iter().find(|pair|pair.0=="BOUNDARIES").unwrap().1).unwrap();
        return measure("inert declarations",100,
            &||stock::Inert::new(&file.components,&file,&mut HashSet::new()).declarations(),
            &||adapted::Inert::new(&file.components,&file,&mut HashSet::new()).declarations());
    }
    for &name in exact_kernel_style::generated::SYMBOL_ROLES.iter().chain(
        ["", "nosuchrole", "arrow.back.ios", "arrow_back_ios", "sf/star", "add"].iter()) {
        assert_eq!(stock::role(name),adapted::role(name));
        let i=exact_kernel_style::generated::SYMBOL_ROLES.iter().position(|s| *s==stock::role(name)).unwrap();
        println!("R\t{name}\t{i}");
    }
    let mut seed=119u32;
    let roles=exact_kernel_style::generated::SYMBOL_ROLES;
    let mut checked=0;
    for _ in 0..std::env::var("GALLERY_COUNT").ok().map(|s|s.parse::<usize>().unwrap()).unwrap_or(1_000_000) {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut prop=roles[(seed>>8) as usize%roles.len()].to_string();
        match seed%5 {
            0=>prop.push(char::from_u32(seed%0x110000).unwrap_or('\u{fffd}')),
            1=>prop=prop.replace('.',"_"),
            2=>prop=prop.replace('_',"."),
            3=>prop.push_str("\0\n"),
            _=>{},
        }
        assert_eq!(adapted::role(&prop),stock::role(&prop),"{prop:?}");
        checked+=1;
    }
    eprintln!("seed 119 roles {checked}");
    for (name,source) in include!("fixtures.in") {
        let file=contract_syntax::parse(source).unwrap_or_else(|e|panic!("{name}: {e:?}"));
        actions(&file);
        for c in &file.components {compare(&file,c);}
    }
}

fn actions(file:&File) {
    let mut names=HashSet::from(["noop_bool".to_string(),"noop_bool_2".to_string()]);
    let mut taken=names.clone();
    let want=stock::Inert::new(&file.components,file,&mut names);
    let got=adapted::Inert::new(&file.components,file,&mut taken);
    assert_eq!(names,taken);
    assert_eq!(want.declarations(),got.declarations());
    let mut signatures=Vec::new();
    let mut labels=Vec::new();
    for c in &file.components {
        for p in &c.props {
            let key=&p.name;
            let label=want.action(c,file,key);
            assert_eq!(label,got.action(c,file,key));
            let pairs:Vec<_>=stock::oracle_handler(c,file,key).unwrap_or_default()
                .iter().map(|&(k,t)|term(k)|(term(t)<<16)).collect();
            signatures.push(pairs);
            labels.push(label);
        }
    }
    println!("A\t{signatures:?}\t{labels:?}\t{:?}",want.declarations());
}

mod bridge {
    pub use super::{sinks as inert,handler,tree};
    pub mod actions;
    pub mod bindings;
}
#[path="adapted.rs"] mod adapted;
