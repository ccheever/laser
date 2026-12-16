use contract_syntax::{Span,SyntaxError,lex_raw::{scan_raw,RawKind}};
use serde_json::json;
include!("original_location.rs");
fn main(){
    for (before,after,end) in [("x","x",1),("x","x",u32::MAX),(" a","a",u32::MAX-1)]{
        let err=original_location(before,after,SyntaxError{id:"x",message:"why?".into(),span:Span::at(1,1,end,0)});
        let s=err.span;
        println!("{}",json!([before,after,1,1,s.line,s.col,s.end_col,err.message,end]));
    }
    for (before,after) in [
        ("\u{feff}x"," \u{feff}x"),(" \u{feff}","\u{feff}"),
        ("a b","component\n  b"),("a b","b b"),("x x","x"),("x x","x x"),
        ("--x --x","  --x\n--x"),("--x","--x --x"),("--x --x","--x"),("--x --y --x","--x --x --y"),
        ("...// x\n--name","--name // x"),("a\r\n  --b","a\nb\n  --b"),("a","a"),("",""),
        ("é --a","123\n\n  --a"),("a","x"),("a // x","a // x"),("box.box","box.box"),
        ("x --x = 1 --x = 2","\n\n --x = 1\n--x = 2"),("a --x --y --x","--x --x"),
    ] {
        for (l,c) in scan_raw(after).into_iter().map(|t|(t.line,t.col)).chain([(123,432)]){
            let err=original_location(before,after,SyntaxError{id:"x",message:"why?".into(),span:Span::at(l,c,c+3,0)});
            let s=err.span;
            println!("{}",json!([before,after,l,c,s.line,s.col,s.end_col,err.message]));
        }
    }
}
