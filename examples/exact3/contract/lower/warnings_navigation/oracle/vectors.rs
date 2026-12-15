use super::*;
use project::Tree;
fn hex(b:&[u8])->String{b.iter().map(|x|format!("{x:02x}")).collect()}
fn words(w:&[u32])->String{hex(&w.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>())}
fn record(op:u32,a:&Tree,expected:&[LowerError]){
    let mut d=Vec::new();
    let mut r=Vec::new();
    for e in expected{
        let start=d.len() as u32;
        d.extend(e.id.as_bytes());
        let mid=d.len() as u32;
        d.extend(e.message.as_bytes());
        let s=e.span;
        let index=a.spans.iter().position(|x|*x==s).unwrap() as u32;
        r.extend([start,mid,mid,d.len() as u32,s.source_id,s.line,s.col,s.end_col,index]);
    }
    println!("{op}\t{}\t{}\t{}\t{}",words(&a.w),hex(&a.t),words(&r),hex(&d));
}
fn element(line:u32,tag:&str,attrs:&[(&str,&str)],children:Vec<Node>)->Node{
    let span=Span::at(line,3,7,9);
    Node::Element{tag:tag.into(),positional:vec![],attrs:attrs.iter().map(|&(k,v)|Attr{name:k.into(),value:if v=="?"{Expr::Ident("computed".into(),span)}else{Expr::Str(v.into(),span)},span,written:true}).collect(),children,span,instance:0}
}
pub(super) fn run(){
    let mut seed=1038u32;
    for n in 0..23{
        let mut kids=Vec::new();
        for j in 0..(n%5){
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let rel=["Search","x\x0cSEARCH y","searcher","?","search","foo\u{b}search"][(seed%6) as usize];
            let mut attrs=vec![("role","tab"),("rel",rel)];
            if n!=6 {attrs.push(("aria-controls","x"))}
            if n==11 {attrs.push(("role","?"))}
            kids.push(element(j+4,"button",&attrs,vec![]));
        }
        if n==8 {kids.push(Node::Empty(Span::point(12,2)))}
        let role=if n==7 {"?"} else if n==9 {"tab"} else {"group"};
        let list=element(1,"view",&[("role","tablist")],vec![element(2,"row",&[("role",role)],kids)]);
        let mut a=Tree::new();
        a.node(&list);
        for (op,f) in [(1,tabs::single_tab as fn(&Node,&mut Vec<LowerError>)),(2,tabs::search_tab)]{
            let mut out=vec![];
            f(&list,&mut out);
            record(op,&a,&out);
        }
    }
    let file=contract_syntax::parse("component App:\n  view:\n    column\n").unwrap();
    let mut c=contract_types::check(&file,crate::tags::style).unwrap();
    for (id,tid) in [("back",""),("Back",""),("bak",""),("?",""),("far","back"),("far","")]{
        c.expanded.root.view=vec![element(1,"main",&[("navigationKey","root"),("navigationBack","back")],vec![element(2,"button",&[("id",id),("testId",tid)],vec![])])];
        check_case(&c,3);
    }
    let heading=|n| {
        let mut el=element(n,"text",&[("role","heading"),("aria-level","1")],vec![]);
        if let Node::Element{positional,..}=&mut el{positional.push(Expr::Str(" Héllo\n World ".into(),Span::point(n,1)))}
        el
    };
    let simple=|n,t|element(n,t,&[],vec![]);
    let search=|n|element(n,"input",&[("type","search")],vec![]);
    let item=|n|element(n,"button",&[("press","?")],vec![]);
    for children in [
        vec![],vec![item(4)],vec![item(4),simple(5,"text")],vec![heading(4),heading(5)],
        vec![heading(4),simple(5,"text"),simple(6,"text"),simple(7,"button")],
        vec![search(3),search(4),heading(5),simple(6,"input")],
        vec![element(4,"row",&[],vec![heading(5),item(6)])],
        vec![simple(3,"text"),heading(4),element(5,"box",&[],vec![simple(6,"text")])],
        vec![element(4,"box",&[("background","red")],vec![]),item(5)],
        vec![element(4,"button",&[("commandfor","s"),("command","SHOW-modal")],vec![])],
        vec![element(4,"view",&[("role","?")],vec![])],
        vec![element(3,"view",&[("role","tablist")],vec![]),element(4,"view",&[("role","tablist")],vec![]),heading(5)],
    ]{
        let header=element(2,"header",&[],children);
        c.expanded.root.view=vec![header.clone(),heading(8)];
        for op in [4,5,6]{check_case(&c,op)}
        for (k,v) in [("display","none"),("appearance","none"),("appearance","?"),("display","flex")]{
            c.expanded.root.view=vec![element(1,"main",&[(k,v)],vec![header.clone()])];
            check_case(&c,4);
            check_case(&c,6);
        }
    }
    for source in include!("programs.rs"){
        let Ok(file)=contract_syntax::parse(source) else{continue};
        let Ok(checked)=contract_types::check(&file,crate::tags::style) else{continue};
        for op in 3..=10 {check_case(&checked,op)}
    }
}
fn check_case(c:&Checked<'_>,op:u32){
    let mut a=Tree::new();
    let mut out=vec![];
    let root=&c.expanded.root;
    match op{
        3=>navigation_back::unnamed(c,&mut out),
        4=>nested_header::nested_header(&root.view,&mut out),
        5=>header_bar::route_header(&root.view,&[],&mut out),
        6=>routeless_header::check(c,&mut out),
        7=>launch::launch_identity(root,&c.file.fns,&mut out),
        8=>launch::keep_gated_by_pending(root,&mut out),
        9=>out=screens::screen_by_state(c),
        10=>out=root_replace::router(c),
        _=>unreachable!()
    }
    if op==4||op==5{a.list(&root.view)}else if op==7 || op==8{a.app(root,if op==7{&c.file.fns}else{&[]})}else{a.checked(c,op)}
    record(op,&a,&out);
}
