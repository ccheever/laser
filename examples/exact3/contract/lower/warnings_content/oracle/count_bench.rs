// Prepare identical checked jobs once, outside all three clocks. Include
// syntax projection, type calls, allocation and result publication in K.
pub use contract_lower::LowerError;
#[path="../abi/content.rs"]
pub mod wc_ffi;
mod wc;
mod original;
mod count_bounds;
include!("cases.inc");

// Repeat a state name directly, in a sum and under lexical shadowing.
// The scoped case uses the declaration again after the local closes.
fn component_sample(c:&mut contract_types::Checked<'_>,seed:u32){
    use contract_syntax::{Node,Expr,Span,BinOp,TemplatePart};
    let text=&c.expanded.root.view[0];
    let display=|line,add|{
        let at=Span::at(line,1,5,seed);
        let mut expr=Expr::Ident("quantity".into(),at);
        if add{
            expr=Expr::Binary(BinOp::Add,Box::new(expr),Box::new(Expr::Number(1.,at)),at);
        }
        let mut node=text.clone();
        let Node::Element{positional,..}=&mut node else{panic!()};
        *positional=vec![Expr::Template(vec![TemplatePart::Expr(expr),TemplatePart::Text(" cats".into())],at)];
        node
    };
    let span=Span::at(3,1,5,seed);
    let value=if seed%2==0{Expr::Str("s".into(),span)}else{Expr::Number(2.,span)};
    c.expanded.root.view=vec![display(1,false),display(2,true),Node::Let{
        name:"quantity".into(),value,body:vec![display(4,false)],span
    },display(5,false)];
}

fn main(){
    use std::hint::black_box;
    let only=std::env::args().nth(1);
    if only.as_deref()==Some("bounds"){
        count_bounds::check();
        return
    }
    let scoped=std::env::var_os("WC_COUNT_COMPONENT").is_some();
    let file=contract_syntax::parse(if scoped{
        "component App:\n  state quantity = 2\n  view:\n    text quantity\n"
    }else{"component App:\n  view:\n    text \"x\"\n"}).unwrap();
    let jobs:Vec<_>=(0..2048).map(|seed|{
        let mut c=contract_types::check(&file,contract_lower::tags::style).unwrap();
        if scoped{component_sample(&mut c,seed);}else{count_sample(&mut c,seed);}
        c
    }).collect();
    let run=|k:bool|{
        let mut hits=0;
        for _ in 0..8{
            for c in &jobs{
                let c=black_box(c);
                let errors=if k{wc::evaluate(wc::Tree::counts(c),21)}else{original::count_plural(c)};
                hits+=black_box(errors).len();
            }
        }
        hits
    };
    if let Some(arm)=only{
        assert!(arm=="Rust" || arm=="K");
        println!("{}",run(arm=="K"));
        return
    }
    for c in &jobs{
        assert_eq!(original::count_plural(c),wc::evaluate(wc::Tree::counts(c),21));
    }
    let expected=run(false);
    assert_eq!(run(true),expected);
    for i in 0..11{
        let mut order=["Rust","K","RustRepeat"];
        if i%2!=0{order.swap(0,1);}
        for name in order{
            let begin=std::time::Instant::now();
            let hits=run(name=="K");
            let ns=begin.elapsed().as_nanos();
            assert_eq!(hits,expected);
            println!("{i} {name} {} {ns} {hits}",jobs.len()*8);
        }
    }
}
