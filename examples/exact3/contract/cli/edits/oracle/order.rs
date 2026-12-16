use contract_syntax::{Attr, Expr, Span, SyntaxError, TemplatePart};
use std::collections::{BTreeMap, BTreeSet};
use serde_json::json;
use css::Scope;
mod css { include!("original_css.rs"); }
include!("define.rs");

fn emit(pairs:&[(&str,&str)]) {
    let attrs:Vec<_>=pairs.iter().enumerate().map(|(i,(name,value))|{
        let span=Span::point(i as u32+1,1);
        Attr{name:name.to_string(),value:Expr::Str(value.to_string(),span),span,written:true}
    }).collect();
    let mut ready=Vec::new();
    let mut remaining=css::MAX_SUBSTITUTION_BYTES;
    let mut outer=Scope::new();
    for key in ["--outer","--a","--b","--c","--d","--e","--f"] { outer.insert(key,css::resolve("5",&[],false,&mut remaining).unwrap()); }
    let cycle=define(&attrs.iter().collect::<Vec<_>>(),&mut [outer,Scope::new()],&mut remaining,&mut ready)
        .err().map(|e|{assert!(e.message.contains("cycle"));e.span.line-1}).unwrap_or(u32::MAX);
    let names:Vec<_>=pairs.iter().map(|&(name,s)|(name,css::resolve(s,&[],false,&mut 999).unwrap().reads)).collect();
    println!("{}",json!([names,ready,cycle]));
}
fn main(){
    emit(&[]);
    emit(&[("--ink","red")]);
    emit(&[("--ink","var(--ink)")]);
    emit(&[("--ink","var(--b)"),("--b","var(--ink)")]);
    emit(&[("--ink","var(--good, var(--ink))"),("--good","red")]);
    emit(&[("--frozen","var(--ink)"),("--n","5"),("--gap","12px"),("--ink","#123456")]);
    emit(&[("--d","var(--a) var(--b)"),("--c","var(--a)"),("--b","var(--a)"),("--a","var(--outer)")]);
    emit(&[("--a","var(--b)"),("--z","red"),("--a","5"),("--b","var(--a)")]);
    let mut seed=67135u32;
    for _ in 0..28 {
        let mut pairs=Vec::new();
        for _ in 0..6 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let name=["--a","--b","--c","--d","--e","--f"][(seed>>8) as usize%6];
            let val=["red","var(--a)","var(--b, var(--b))","var(--c)","var(--d)","var(--e)","var(--f)","var(--outer)"][(seed>>16)as usize%8];
            pairs.push((name,val));
        }
        emit(&pairs);
    }
    assert!(contract::migrate_source("").is_ok());
}
