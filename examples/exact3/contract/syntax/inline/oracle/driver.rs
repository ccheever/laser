#![allow(dead_code, unused)]
include!(concat!(env!("here"),"/codec.rs"));
include!(concat!(env!("here"),"/query.rs"));
use contract_syntax::inline::{self, routes};
use std::collections::BTreeSet;

fn check<T: Wire+PartialEq+std::fmt::Debug>(op:u32, mut doc:Doc, x:u64, y:u64, z:u64, expected:T) {
    let mut answer=Doc::new();
    let target=answer.put(&expected);
    let input=doc.0.clone();
    let id=doc.run(op,x,y,z);
    assert_eq!(doc.get::<T>(id),expected,"op {op}");
    if matches!(op,80|84){publication_limits(&doc,id);}
    println!("{op} {x} {y} {z} {target} {} {:?} {:?}",doc.0.len(),input,answer.0);
}
fn one<T:Wire,U:Wire+PartialEq+std::fmt::Debug>(op:u32,x:&T,expected:U) {
    let mut doc=Doc::new();
    let id=doc.put(x);
    check(op,doc,id,0,0,expected);
}
fn idents(e:&Expr,bound:&[&str]){
    let mut doc=Doc::new();
    let x=doc.put(e);
    let mut names:BTreeSet<String>=bound.iter().map(|s|s.to_string()).collect();
    let y=doc.list(&names.iter().cloned().collect::<Vec<_>>());
    let mut out=BTreeSet::from(["prefilled".to_owned()]);
    let z=doc.list(&out.iter().cloned().collect::<Vec<_>>());
    routes::collect_expr_idents(e,&mut names,&mut out);
    check(0,doc,x,y,z,Vec::from_iter(out));
}
include!(concat!(env!("here"),"/private.rs"));
include!("fixtures.rs");
include!("requests.rs");
include!("actions.rs");
include!("view.rs");
include!("root.rs");
include!("prepare.rs");
include!("adapter/probe.rs");
fn main(){
    std::fs::write("site-stock",site_probe()).unwrap();
    std::fs::write("entry-stock",entry_probe()).unwrap();
    assert_eq!(grow_loan(WORD_LIMIT/2),WORD_LIMIT-1);
    assert_eq!(grow_loan(WORD_LIMIT/2+1),WORD_LIMIT);
    assert_eq!(checked_count(WORD_LIMIT),u64::from(u32::MAX));
    assert!(u32::try_from(WORD_LIMIT+1).is_err());
    for mut bad in [vec![],vec![2],vec![0,0],vec![1,0],vec![3,0],vec![u64::MAX,0]]{
        let before=bad.clone();
        assert_eq!(inline_ffi::cs_in_apply(8,0,0,0,&mut bad).unwrap(),u32::MAX);
        assert_eq!(bad,before);
    }
    let mut exact=[2,0];
    assert_eq!(inline_ffi::cs_in_apply(8,0,0,0,&mut exact).unwrap(),0);
    assert_eq!(inline_ffi::cs_in_apply(u32::MAX,0,0,0,&mut exact).unwrap(),u32::MAX);
    number_cases();
    depth_cases();
    fixtures();
    frame_cases();
    requests();
    let s=Span::at(17,3,4,2);
    let id=|n:&str| Expr::Ident(n.into(),s);
    let call=|n:&str| Expr::Call(n.into(),vec![id("z"),id("a")],s);
    let file=parse(include_str!("device.txt")).unwrap();
    let (nested,compiled)=retained_use(&file);
    let (_,components,errors)=inline::expand_selective(&nested,&compiled,true);
    assert!(errors.is_empty());
    let mut doc=Doc::new();
    let x=doc.put(&nested);
    let y=doc.list(&Vec::from_iter(compiled));
    check(62,doc,x,y,0,components[1].view.clone());
    let r=file.components[1].resources[0].clone();
    for mask in 0..32 {
        let mut item=r.clone();
        if mask&1==0 {item.gate=None}
        if mask&2!=0 {item.args.push(id("arg"))}
        if mask&4!=0 {item.placeholder=Some(Placeholder{source:"empty".into(),args:vec![],span:s})}
        if mask&8!=0 {item.source="exactPage".into()}
        if mask&16!=0 {item.source="exactPagex".into()}
        one(1,&item,inline::device_fact(&item));
        one(2,&item,inline::reads_device(&item));
    }
    let mut row=r.clone();
    row.each=Some(ResourceEach{item:"item".into(),list:id("item"),key:Some(id("key")),span:s});
    row.args=vec![id("item"),id("arg")];
    one(1,&row,inline::device_fact(&row));
    one(3,&row,Vec::from_iter(row.request_reads()));
    let mut pages=r.clone();
    pages.pages=Some(ResourcePages{cursor:"cursor".into(),cursor_ty:TypeExpr::Named("number".into(),s),page:"page".into(),params:vec![],prev:Some("prev".into()),next:Expr::List(vec![id("page"),id("prev"),id("cursor"),id("next")],s),max_pages:3,span:s});
    pages.args=vec![id("page"),id("cursor")];
    one(1,&pages,inline::device_fact(&pages));
    one(3,&pages,Vec::from_iter(pages.request_reads()));
    for name in ["class","surface","dataTransfer","ordinary"] {
        for value in [id("x"),call("fn"),Expr::Ternary(Box::new(id("x")),Box::new(id("y")),Box::new(id("z")),s)] {
            let a=Attr{name:name.into(),value,span:s,written:false};
            let got=inline::attribute_values(&a);
            let mode=if got.is_empty(){0}else if std::ptr::eq(&got[0],&a.value){1}else if matches!(a.value,Expr::Ternary(..)){2}else{3};
            one(4,&a,mode as u32);
        }
    }
    let test=Expr::EnumMatch{subject:Box::new(id("m")),outcome:Some(Box::new(OutcomeSubject{name:"job".into(),is_mutation:false,gate:Some(Box::new(id("gate")))})),arms:vec![
        EnumMatchArm{pattern:MatchPattern::Variant{qualifier:None,variant:"On".into(),bindings:vec!["bound".into(),"bound".into()]},body:Expr::List(vec![id("bound"),id("a")],s),span:s},
        EnumMatchArm{pattern:MatchPattern::Wildcard,body:id("bound"),span:s}],span:s};
    let all=Expr::List(vec![
        test,Expr::Number(1.25,s),Expr::Bool(false,s),Expr::None(s),Expr::Hole(s),Expr::Str("text".into(),s),
        Expr::Template(vec![TemplatePart::Text("x".into()),TemplatePart::Expr(id("tpl"))],s),
        Expr::Let{name:"local".into(),value:Box::new(id("initializer")),body:Box::new(id("local")),span:s},
        Expr::Arrow{params:vec!["a".into(),"b".into()],body:Box::new(call("head")),span:s},
        Expr::Some(Box::new(id("some")),s),Expr::Typed(Box::new(id("typed")),TypeExpr::Infer(s),s),
        Expr::Match{subject:Box::new(id("subject")),var:"v".into(),some:Box::new(id("v")),none:Box::new(id("v")),span:s},
        Expr::Member(Box::new(id("obj")),"field".into(),s),
        Expr::Unary(UnOp::Not,Box::new(id("flag")),s),
        Expr::Binary(BinOp::Eq,Box::new(id("left")),Box::new(id("right")),s),
        Expr::Ternary(Box::new(id("cond")),Box::new(id("yes")),Box::new(id("no")),s),
        Expr::NamedArg("key".into(),Box::new(id("val")),s),
        Expr::EnumVariant{enum_name:"E".into(),variant:"V".into(),args:vec![id("arg")],span:s},
        Expr::RecordUpdate{base:Box::new(id("base")),fields:vec![id("update")],span:s},
        Expr::ParseId{entity:"T".into(),carrier:IdCarrier::String,expr:Box::new(id("parsed")),span:s},
        Expr::OutcomeIs{subject:Box::new(id("status")),variant:OutcomeVariant::Ok,span:s}
    ],s);
    idents(&all,&[]);
    idents(&all,&["v","bound","m","z"]);
    let cmd=Stmt::Command{name:"save".into(),args:vec![],span:s};
    let nest=Stmt::If{cond:id("a"),then:vec![cmd.clone()],otherwise:vec![Stmt::Match{subject:id("b"),some:("b".into(),vec![cmd]),none:vec![],span:s}],span:s};
    for name in ["save","absent"] {
        let body=vec![nest.clone()];
        let mut d=Doc::new();
        let x=d.put(&body);
        let y=d.text(name);
        check(5,d,x,y,0,inline::commands(&body,name));
    }
    let arm=StmtMatchArm{pattern:MatchPattern::Wildcard,body:vec![Stmt::Command{name:"send_now".into(),args:vec![],span:s}],span:s};
    let body=vec![Stmt::MatchArms{subject:id("mode"),outcome:None,arms:vec![arm],span:s}];
    let mut doc=Doc::new();
    let x=doc.put(&body);
    let y=doc.text("send_now");
    check(5,doc,x,y,0,inline::commands(&body,"send_now"));
    root_cases(&file);
    preparation(&file);
    sharing(&file);
    share_jobs(&file);
    visit_rows();
    final_cases(&file);
    navigation(&file);
    typed_args(&all,&file);
    action_cases(&file,&body,&all);
    let mut f=file;
    f.components[0].resources=vec![r];
    for (n,e) in [("a",id("b")),("b",Expr::List(vec![id("a"),id("vp")],s)),("none",id("c"))] {
        f.components[0].derives.push(Binding{name:n.into(),expr:e,span:s});
    }
    for e in [id("a"),id("none"),id("vp")] {
        let mut d=Doc::new();
        let x=d.put(&f);
        let y=d.put(&e);
        check(6,d,x,y,0,routes::guard_root_resources(&f,&e));
    }
    one(7,&f,routes::has_settled_route_guards(&f));
    body_predicates(&parse(include_str!("device.txt")).unwrap());
    call_targets();
    let mut d=Doc::new();
    let old=d.put(&id("a"));
    let reply=d.put(&id("b"));
    let parent=d.row(1,0,&[old,old]);
    let task=d.row(0,0,&[parent,1,0]);
    check(96,d,task,reply,0,id("b"));
    body_reply();
}
