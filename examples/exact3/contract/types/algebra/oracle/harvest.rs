use crate::{held,Shapes,Ty,TypeError};
use contract_syntax::{Expr,Span,TypeExpr};
use std::fmt::Write;

fn hex(s: &[u8]) -> String {
    let mut text=String::new();
    for x in s { write!(text,"{x:02x}").unwrap(); }
    text
}
fn record(op:&str, p:&[u32], a:&str,b:&str,c:&str,d:&str,code:u32,output:&[u8]){
    let words=p.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();
    println!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}!", op,hex(&words),hex(a.as_bytes()),hex(b.as_bytes()),hex(c.as_bytes()),hex(d.as_bytes()),code,hex(output))
}
fn refusal(t:Result<(),TypeError>,id:&str)->(u32,String) {
    match t { Ok(())=>(0,String::new()),Err(e)=>{assert_eq!(id,e.id); (1,e.message)} }
}
fn holds(){
    let span=Span::point(3,1);
    let values=[(Ty::Action(None),11),(Ty::Action(Some(vec![])),11),(Ty::String,4),(Ty::Unknown,12)];
    for (t,tag) in &values {
        for (v,u) in &values {
            let (status,message)=refusal(held::compared(t,v,span),"type-operand");
            record("hold",&[2,*tag,*u],&t.to_string(),&v.to_string(),"","",status,message.as_bytes());
        }
        for holder in ["a list","`some(…)`","a derive of the root"]{
            for ident in [false,true] {
                let name=if ident {"launch"}else{""};
                let x=if ident {Expr::Ident(name.into(),span)}else{Expr::Str("".into(),span)};
                let (status,message)=refusal(held::value(t,&x,holder),"type-action-held");
                record("hold",&[1,*tag,ident as u32],name,holder,"","",status,message.as_bytes());
            }
        }
    }
    for shadow in [false,true]{
        let mut s=Shapes::default();
        if shadow {s.map.insert("action".into(),vec![]);}
        for (t,form,name) in [(TypeExpr::Named("action".into(),span),0,"action"),(TypeExpr::Action(None,span),1,"action"),(TypeExpr::Action(Some(vec![]),span),2,"action"),(TypeExpr::Named("string".into(),span),0,"string")] {
            let t=TypeExpr::Option(Box::new(t),Span::point(9,7));
            let got=s.resolve_value(&t,"shape");
            if let Err(e)=&got {assert_eq!(e.span,span);}
            let (status,message)=refusal(got.map(drop),"type-action-held");
            record("hold",&[3,form,shadow as u32],name,"shape","","",status,message.as_bytes());
        }
    }
}
pub fn run(){
    holds();
}
