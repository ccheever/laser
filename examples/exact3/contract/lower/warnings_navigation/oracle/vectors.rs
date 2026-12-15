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
}
