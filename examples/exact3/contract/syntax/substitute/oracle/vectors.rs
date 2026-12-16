#![allow(unused_imports,dead_code)]
use contract_syntax::*;
use std::collections::{BTreeMap,BTreeSet};
use std::cell::RefCell;
mod wire { include!("external.rs"); }
use wire::*;
include!("inputs.rs");

fn emit(mut w:Input) {
    w.lengths();
    let mut buf=Vec::new();
    for v in w.p.iter().chain(&w.rows){buf.extend(v.to_le_bytes());}
    for v in w.cells{buf.extend(v.to_le_bytes());}
    for v in w.ranges{buf.extend(v.to_le_bytes());}
    buf.extend(w.kinds);
    for v in w.edges{buf.extend(v.to_le_bytes());}
    buf.extend(w.bytes);
    println!("{}",buf.iter().map(|b|format!("{b:02x}")).collect::<String>());
}
fn expression(text:&str)->Expr{
    parse(&format!("fn g(x: number) -> number = {text}\ncomponent A:\n  view:\n    text \"a\"\n")).unwrap().fns[0].body.clone()
}
fn subst(e:&Expr,map:&BTreeMap<String,Expr>){
    let expected=inline::subst_values(e,map);
    let mut w=Input::new(0);
    w.p[6]=w.put(e);
    w.p[7]=w.map(map,184);
    w.p[20]=w.put(&expected);
    assert_eq!(expected,w.run::<Expr>());
    emit(w);
}
fn share(e:&Expr){
    let replies=RefCell::new(Vec::new());
    let expected=share_calls(e,&|n|{let yes=n=="f";replies.borrow_mut().push((n.to_owned(),yes));yes});
    let mut w=Input::new(6);
    w.p[6]=w.put(e);
    let answers=replies.into_inner();
    w.p[7]=w.list(answers.iter().map(|(_,v)|u32::from(*v)).collect());
    w.p[20]=w.put(&expected);
    let d=w.invoke();
    assert_eq!(d.p[17],0);
    assert_eq!(d.p[21] as usize,answers.len());
    assert_eq!(expected,d.get::<Expr>(d.p[16]),"{e:?}");
    emit(w);
}
fn main(){
    derives();
    let mut rng=Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..24 {
        let e=expr(&mut rng,4);
        let mut m=BTreeMap::new();
        for n in NAMES{if rng.below(2)==0{m.insert(n.into(),expr(&mut rng,2));}}
        subst(&e,&m);
    }
    let s=Span::point(2,5);
    let id=|n:&str|Expr::Ident(n.into(),s);
    for n in ["pick","x","é"]{
        let m=BTreeMap::from([("extra".to_string(),id(n)),("pick".into(),id("other")),("x@1".into(),id("x@1"))]);
        subst(&Expr::Let{name:n.into(),value:Box::new(id("extra")),body:Box::new(Expr::Call(n.into(),vec![id(n),id("extra")],s)),span:s},&m);
        subst(&Expr::Arrow{params:vec![n.into(),format!("{n}@1")],body:Box::new(id("extra")),span:s},&m);
    }
    for src in CALLS{
        share(&expression(src));
    }
    for src in ["f(x)+f(x)+f(1)+f(1)","f(x)>0 || f(x)>0","f(x) + (match some(2) { case some(y) => f(x), case none => f(x) })","[g(1),g(1)]"]{
        share(&expression(src));
    }
}
fn derive(c:&Component){
    let expected=inline::resolved_derives(c);
    let mut w=Input::new(8);
    w.p[6]=w.component(c);
    let d=w.invoke();
    match expected{
        Ok(v)=>{
            d.check().unwrap();
            let indices:Vec<_>=v.iter().map(|(b,_)|c.derives.iter().position(|a|std::ptr::eq(a,*b)).unwrap() as u32).collect();
            let exprs:Vec<_>=v.into_iter().map(|(_,e)|e).collect();
            assert_eq!(indices,d.get::<Vec<u32>>(d.p[22]));
            assert_eq!(exprs,d.get::<Vec<Expr>>(d.p[16]),"{c:?}");
            w.p[20]=w.put(&exprs);
            w.p[23]=w.put(&indices);
        }
        Err(err)=>{
            assert_eq!(err,d.check().unwrap_err());
            w.p[14]=match err.id{"type-duplicate-name"=>51,"type-derive-cycle"=>52,"syntax-derive-depth"=>53,"syntax-derive-size"=>54,_=>panic!()};
            w.p[20]=w.put(&err.message);
            w.p[23]=w.put(&err.span);
        }
    }
    emit(w);
}
fn derives(){
    let mut c=parse("component Widget:\n  view:\n    text \"a\"\n").unwrap().components.remove(0);
    derive(&c);
    let s=Span::point(1,2);
    let bind=|name:&str,expr| Binding{name:name.into(),expr,span:s};
    c.states=vec![bind("state",expression("d"))];
    for src in ["x","a","a+a","b+b","a+b","x > 0 ? b+b : a","x > 0 ? a : a","x > 0 && a+a","match some(1) { case some(a) => a, case none => b }","d"]{
        c.derives=vec![bind("d",expression(src)),bind("b",expression("a+a")),bind("a",expression("f(x)"))];
        derive(&c);
    }
    c.derives.push(c.derives[0].clone());
    derive(&c);
}
