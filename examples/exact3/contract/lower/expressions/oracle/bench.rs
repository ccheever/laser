use contract_syntax::{Expr, Span};
use std::{hint::black_box, time::Instant};
include!("commands.rs");

fn main() {
    let use_k=std::env::args().nth(1).unwrap()=="K";
    let f=if use_k {command_args} else {contract_lower::expr::command_args};
    let s=Span::default();
    let args:Vec<_>=["pan","gain","at","group","playbackRate","gain"].iter().enumerate()
        .map(|(i,k)|Expr::NamedArg((*k).into(),Box::new(Expr::Number(i as f64,s)),s))
        .chain([Expr::Number(42.,s)]).collect();
    let expected=contract_lower::expr::command_args("playSound",&args);
    let start=Instant::now();
    for _ in 0..100000 {
        let result=f(black_box("playSound"),black_box(&args));
        assert_eq!(black_box(result),expected);
    }
    println!("{}",start.elapsed().as_nanos());
}
