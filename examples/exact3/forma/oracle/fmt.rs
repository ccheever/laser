#![allow(dead_code)]
#[path = "../src/syntax.rs"] mod syntax;
#[path = "../src/component.rs"] mod component;
use syntax::parse;
use std::{collections::BTreeSet, fs, path::Path};
include!("inputs/diagnostic.rs");
#[path = "../src/lex.rs"] mod lex;
#[path = "../src/fmt.rs"] mod fmt;
include!("inputs/design_inputs.rs");

fn num(dst: &mut Vec<u8>, n: u32) { dst.extend(n.to_le_bytes()); }
fn text(dst: &mut Vec<u8>, bytes: &[u8]) {
    num(dst,bytes.len().try_into().unwrap());
    dst.extend(bytes);
}
fn emit(mode:u32, src:&str, value:&str, status:u32, out:&[u8]) {
    let mut row=vec![];
    num(&mut row,mode);
    text(&mut row,src.as_bytes());
    text(&mut row,value.as_bytes());
    num(&mut row,status);
    text(&mut row,out);
    for b in row { print!("{b:02x}"); }
    println!();
}
fn main() {
    for s in inputs() {
        match exact_forma::format(&s) {
            Ok(out)=>emit(0,&s,"",0,out.as_bytes()),
            Err(errors)=>{
                let mut bytes=vec![];
                for e in errors {
                    let tag=match e.id {
                        "forma-header"=>100,"forma-indent"=>101,"forma-block"=>102,
                        "forma-syntax"=>103,"forma-component"=>104,"forma-fmt"=>105,
                        id=>panic!("{id}"),
                    };
                    num(&mut bytes,16+e.message.len() as u32);
                    num(&mut bytes,tag);
                    num(&mut bytes,e.line);
                    num(&mut bytes,e.col);
                    bytes.extend(e.message.as_bytes());
                }
                emit(0,&s,"",1,&bytes);
            }
        }
    }
    for s in ["x", "x=y", "x: color = light-dark(red, blue) label=\"say hi\"",
        "q:number= 1 in 0 .. 4 step=1", "t = fn(x=y) z=a b label=ü"] {
        let l=lex::Line {text:s.into(),indent:0,line:1,col:1};
        for v in ["", "red", "calc(5 + 2)", "你好"] {
            emit(1,s,v,0,fmt::token_with(&l,v).as_bytes());
            emit(2,s,v,0,fmt::dial_with(&l,v).as_bytes());
        }
    }
}
