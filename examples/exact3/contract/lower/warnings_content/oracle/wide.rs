// Keep the stock visitors unchanged. Both sides receive the same nodes.
pub use contract_lower::LowerError;
use contract_syntax::{Node,Attr,Expr,Span};
use std::hint::black_box;
use std::time::Instant;
#[path="../abi/content.rs"]
pub mod wc_ffi;
mod wc;
mod states;
mod svg;
include!("literal.inc");

fn el(i:u32,tag:&str,pair:Option<(&str,String)>,children:Vec<Node>)->Node{
    let span=Span::at(i,1,3,2);
    let attrs=pair.into_iter().map(|(key,s)|Attr{
        name:key.into(),value:Expr::Str(s,span),written:true,span
    }).collect();
    Node::Element{tag:tag.into(),attrs,children,span,positional:vec![],instance:0}
}
fn nodes(n:u32,op:u32)->Vec<Node>{
    if op==1{return (1..=n).map(|i|el(i,"box",None,vec![])).collect()}
    let mut body=vec![];
    for i in 0..n{
        let children=if i%128==0{vec![el(i,"foreignObject",None,vec![])]}else{vec![]};
        body.push(el(i,"g",Some(("id",i.to_string())),children));
        body.push(el(n+i,"use",Some(("href",format!("#{}",n-1-i))),vec![]));
    }
    vec![el(0,"svg",None,body)]
}
fn rust(t:&[Node],op:u32)->Vec<LowerError>{
    let mut out=vec![];
    if op==1{states::dead(t,&mut out)}else{svg::use_foreign_object(t,&mut out)}
    out
}
fn live(t:&[Node],op:u32)->Vec<LowerError>{wc::evaluate(wc::Tree::view(t),op)}
fn main(){
    let only=std::env::args().nth(1);
    for op in [1,2]{
        for n in if op==1{[5000,10000,20000,40000]}else{[250,500,1000,2000]}{
            let view=nodes(n,op);
            if let Some(arm)=&only{
                let out=if arm=="Rust"{rust(&view,op)}else{live(&view,op)};
                println!("{op} {n} {}",out.len());
                continue
            }
            let want=rust(&view,op);
            let got=live(&view,op);
            assert_eq!(want.len(),if op==1{0}else{n.div_ceil(128) as usize});
            assert_eq!(want.len(),got.len());
            for (a,b) in want.iter().zip(&got){
                assert_eq!((a.id,a.span,&a.message),(b.id,b.span,&b.message));
            }
            let mut tree=wc::Tree::view(&view);
            tree.end();
            for i in 0..7{
                let mut order=["Rust","K","RustRepeat"];
                if i%2==1{order.swap(0,1);}
                for arm in order{
                    let start=Instant::now();
                    let out=if arm=="K"{live(black_box(&view),op)}else{rust(black_box(&view),op)};
                    let elapsed=start.elapsed().as_nanos();
                    assert_eq!(black_box(&out).len(),want.len());
                    println!("{op} {n} {i} {arm} {elapsed} {}",out.len());
                }
                if op==1{
                    let start=Instant::now();
                    let count=wc_ffi::cl_warnings_content(1,black_box(&tree.data),&mut []).unwrap();
                    let elapsed=start.elapsed().as_nanos();
                    assert_eq!(count,0);
                    println!("{op} {n} {i} Prepared {elapsed} {count}");
                }
            }
        }
    }
}
