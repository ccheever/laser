use std::collections::BTreeMap;
#[derive(PartialEq,Eq,PartialOrd,Ord,Clone,Copy)]
enum Kind {Component,Call,Style,Decoration,Atom,Keyframes,Timeline}
struct Scope{names:BTreeMap<(Kind,String),()>}
struct UseDecl{path:String}
struct UseName{name:String,span:u32}
type CompileError=(String,String,u32);
fn name_error(id:&str,msg:String,span:u32)->CompileError{(id.into(),msg,span)}
mod cli_k {pub mod choices {include!("abi/choices.rs");}}
include!("unknown.rs");
fn main(){
    let n=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut seed=73u64;
    let mut next=|n:usize|{
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed>>32) as usize%n
    };
    let texts=["","aaa","a","a0","A","b","é","name with space","/path","kind","x","a_a","\u{0}","☀","\u{60}","aa0"];
    let kinds=[Kind::Component,Kind::Call,Kind::Style,Kind::Decoration,Kind::Atom,Kind::Keyframes,Kind::Timeline];
    for _ in 0..n {
        let u=UseDecl{path:texts[next(texts.len())].into()};
        let name=UseName{name:texts[next(texts.len())].into(),span:next(1000) as u32};
        let mut from=Scope{names:BTreeMap::new()};
        for _ in 0..next(16){
            from.names.insert((kinds[next(7)],texts[next(texts.len())].into()),());
        }
        assert_eq!(unknown(&u,&name,&from),adapted(&u,&name,&from));
    }
    println!("{n} scopes");
}
