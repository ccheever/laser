use contract_syntax::{Expr,Node,File,Span};
use std::collections::HashSet;
mod k {include!("abi/styles.rs");}
type CompileError=(&'static str,&'static str,Span);
fn refusal(id:&'static str,m:&'static str,s:Span)->CompileError{(id,m,s)}
include!("style_original.rs");
include!("class_adapter.rs");

fn main(){
    let mut seed=991u32;
    let limit=std::env::args().nth(1).map(|s|s.parse::<usize>().unwrap());
    let mut files=Vec::new();
    for class in ["A","(on ? A : B)","(on ? 0 : B)","(on ? A : 1)","(on ? 0 : 1)","1","C","B"]{
        let s=format!("component Widget:\n  view:\n    column:\n      view class={class} width=2\n      text \"x\" class=B\nstyle B:\n  width=1\nstyle A:\n  width=2\nstyle C:\n  width=3\n");
        files.push(contract_syntax::parse(&s).unwrap());
    }
    for i in 0..limit.unwrap_or(32){
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let file=&mut files[i%8];
        if i>=8{
            let choices=["A","B","C","名","D","","AB","BB","a"];
            file.styles[seed as usize%3].name=choices[(seed>>12)as usize%choices.len()].into();
            let Node::Element{children,..}=&mut file.components[0].view[0] else{panic!()};
            let Node::Element{attrs,..}=&mut children[(seed>>22)as usize%2] else{panic!()};
            attrs[0].name=["class","class","classy","clas","value","名","clash"][(seed>>16)as usize%7].into();
            if let Expr::Ident(ref mut name,_)=attrs[0].value{*name=choices[(seed>>5)as usize%9].into();}
        }
        let (names,errors)=referenced_styles(file);
        let (t,e,g,spans)=snapshot_classes(file);
        let mut keep=vec![9;file.styles.len()];
        let mut codes=vec![9;g.len()];
        assert!(k::cli_snapshot_styles(&t,&e,&g,&mut keep,&mut codes).unwrap());
        let want=file.styles.iter().map(|s|u8::from(names.contains(&s.name))).collect::<Vec<_>>();
        let mut issues=vec![0;g.len()];
        for (id,msg,span) in errors{
            assert_eq!(id,"snapshot-class");
            issues[spans.iter().position(|s|*s==span).unwrap()]=if msg.starts_with("choose"){1}else{2};
        }
        assert_eq!((&keep,&codes),(&want,&issues),"{i}");
        if limit.is_none(){
            let hex=|s:&[u8]|s.iter().map(|x|format!("{x:02x}")).collect::<String>();
            println!("{}\t{}\t{}\t{}\t{}",hex(&t),e.iter().map(u32::to_string).collect::<Vec<_>>().join(","),hex(&g),hex(&want),hex(&issues));
        }
    }
    if let Some(n)=limit{println!("{n}");}
}
