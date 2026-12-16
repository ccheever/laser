#![allow(dead_code,unused)]
use contract_syntax::{File,Lexer,Token,parse,fmt,grammar_table,Span,SyntaxError};
include!("private.rs");
mod fixtures {
    use super::case;
    include!("fixture_body.rs");
}
fn case(name:&str){println!("test\t{name}")}
fn hex(s:&str)->String{s.as_bytes().iter().map(|b|format!("{b:02x}")).collect()}
fn observe_format(s:&str)->Result<String,SyntaxError>{observe(s,false)}
fn observe_format_canonical(s:&str)->Result<String,SyntaxError>{observe(s,true)}
fn observe(s:&str,canonical:bool)->Result<String,SyntaxError>{
    let answer=if canonical{fmt::format_canonical(s)}else{fmt::format(s)};
    let result=match &answer{Ok(t)=>hex(t),Err(e)=>format!("!{}:{}:{}:{}:{}",e.id,e.span.line,e.span.col,e.span.end_col,hex(&e.message))};
    println!("{}\t{}\t{}",if canonical{"canonical"}else{"format"},hex(s),result);
    if let Ok(after)=&answer{
        if let (Ok(a),Ok(b))=(parse(s),parse(after)){
            println!("semantic\t{}",u32::from(fmt::semantic_eq(a,b)));
        }
    }
    answer
}
fn observe_parse(s:&str)->Result<File,SyntaxError>{
    let a=parse(s);
    println!("parse\t{}\t{}",hex(s),a.as_ref().err().map_or("ok",|e|e.id));a
}
fn observe_tokenize(s:&str,line:u32)->Result<Vec<Token>,lexer_api::LexError>{
    let a=Lexer::tokenize(s,line);
    println!("lex\t{}\t{}",hex(s),a.as_ref().unwrap().len());a
}
use contract_syntax::lexer as lexer_api;
fn project(src:&str,dst:&str,marks:&[(usize,usize)],line:u32,col:u32,end:u32){
    let mut b=origin::Boundaries::default();
    for &(x,y) in marks{b.mark(x,y)}
    let mut err=[SyntaxError{id:"test",message:String::new(),span:Span::at(line,col,end,23)}];
    b.restore_errors(src,dst,&mut err);
    let p=err[0].span;
    println!("project\t{}\t{}\t{}\t{line},{col},{end},23,0\t{},{},{},{},0",hex(src),hex(dst),
        marks.iter().flat_map(|(a,b)|[a.to_string(),b.to_string()]).collect::<Vec<_>>().join(","),p.line,p.col,p.end_col,p.source_id)
}
fn main(){
    fixtures::collect();
    for src in ["?", "x = (", "component A {\n view { }\n}", "component A\n  view\n    text \"unterminated", "\0"] {
        let _=observe(src,true);
        let _=observe(src,false);
    }
    for s in include_str!("slate.txt").split("===\n"){rewrite(s)}
    rewrite("");rewrite("\u{feff}source x as shape y\r\n");rewrite("a `unterminated ${and");
    for (a,b) in [("",""),("x and y","x && y"),("x😃z\r\ny","xéz\ny"),("prefixABC\n","prefixXYZ\n"),("ab","a!b"),("a\rb","a\rb")]{
        for (l,c,e) in [(0,0,0),(1,1,1),(1,1,2),(1,2,3),(1,2,8),(1,3,4),(1,4,4),(1,5,6),(1,6,80),(2,1,4),(3,1,1)]{
            project(a,b,&[(0,0),(b.len(),a.len())],l,c,e)
        }
    }
    for i in 1..=8{project("abcde","ab-Xe",&[(0,0),(2,2),(2,3),(4,4),(5,5)],1,i,i+1)}
}
fn rewrite(s:&str){
    let mut a=vec![];
    let t=rewrite_tokens_slate(s,|x,y|a.extend([x,y]));
    a.extend([t.len(),s.len()]);
    let mut b=vec![];
    let lines=std::iter::once(0).chain(t.match_indices('\n').map(|(i,_)|i+1)).collect::<Vec<_>>();
    let u=rewrite_declarations_and_blocks_slate(&t,|x,y,z|b.extend([x,lines[y]+z]));
    b.extend([u.len(),t.len()]);
    let ids=|v:Vec<usize>|v.iter().map(usize::to_string).collect::<Vec<_>>().join(",");
    println!("tokens\t{}\t{}\t{}",hex(s),hex(&t),ids(a));
    println!("blocks\t{}\t{}\t{}",hex(&t),hex(&u),ids(b));
}
