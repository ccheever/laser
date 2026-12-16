#![allow(unused)]
use contract_syntax::{grammar_table,Span,SyntaxError};
use format_ffi as k;
include!("private.rs");
struct Buffers {
    dst:Vec<u8>,marks:Vec<u32>,raw:Vec<u32>,stack:Vec<u32>,frames:Vec<u32>,
}
impl Buffers{
    fn new()->Self{Self{dst:vec![0;8192],marks:vec![0;8192],raw:vec![0;8192],stack:vec![0;2048],frames:vec![0;2048]}}
    fn compare(&mut self,src:&str,i:usize){
        let mut marks=vec![];
        let t=rewrite_tokens_slate(src,|x,y|marks.extend([x as u32,y as u32]));
        marks.extend([t.len() as u32,src.len() as u32]);
        let r=k::cs_fmt_tokens(src.as_bytes(),&mut self.dst,&mut self.marks,&mut self.raw,&mut self.stack,&mut self.frames).unwrap();
        assert_ne!(r.status,u32::MAX,"tokens refused {i} {src:?}");
        assert_eq!(t,std::str::from_utf8(&self.dst[..r.value as usize]).unwrap(),"tokens {i} {src:?}");
        assert_eq!(&marks,&self.marks[..r.status as usize*2],"token boundaries {i} {src:?}");
        marks.clear();
        let lines=std::iter::once(0).chain(t.match_indices('\n').map(|(j,_)|j+1)).collect::<Vec<_>>();
        let u=rewrite_declarations_and_blocks_slate(&t,|x,y,z|marks.extend([x as u32,(lines[y]+z) as u32]));
        marks.extend([u.len() as u32,t.len() as u32]);
        let r=k::cs_fmt_blocks(t.as_bytes(),&mut self.dst,&mut self.marks,&mut self.raw,&mut self.stack,&mut self.frames).unwrap();
        assert_ne!(r.status,u32::MAX,"blocks refused {i} {t:?}");
        assert_eq!(u,std::str::from_utf8(&self.dst[..r.value as usize]).unwrap(),"blocks {i} {t:?}");
        assert_eq!(&marks,&self.marks[..r.status as usize*2],"block boundaries {i} {t:?}");
        let p=(i%17) as u32;
        let mut b=origin::Boundaries::default();
        for pair in marks.chunks_exact(2){b.mark(pair[0] as usize,pair[1] as usize)}
        let mut e=[SyntaxError{id:"test",message:String::new(),span:Span::at((i%7) as u32,p,p+(i%13) as u32,42)}];
        let mut span=[e[0].span.line,e[0].span.col,e[0].span.end_col,42,9];
        b.restore_errors(&t,&u,&mut e);
        assert!(k::cs_fmt_restore(t.as_bytes(),u.as_bytes(),&marks,r.status,&mut span).unwrap());
        let q=e[0].span;
        assert_eq!(span,[q.line,q.col,q.end_col,q.source_id,0],"projection {i} {src:?}");
    }
}
fn main(){
    let mut b=Buffers::new();
    let mut seed=0x534c415445u64;
    let mut pick=|options:&[&'static str]|{
        seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;
        options[seed as usize%options.len()]
    };
    let heads=["shape S","shape S {","enum X","enum Y {","if ready","fn f(x:T): T = not a or b","else if b {","case Some(x)","component A","view","query fetch","resource a = source(","source v() as shape A","@media (prefers-reduced-motion: reduce) {","test \"x\"","obj.or","row { a; b; c }","x = x with {","each x in xs","next a =>","style Item","match x {","type T = {","/- a","state x","press(a or b)","clock or","// only","","a +","\u{feff}x","\0"];
    let body=["a: option<T>;","not   x and z","\t// c  ","// c","-webkit-x=1","color=\"#fff\"","name = 1","\u{2003}","a;","One","x => one","x: é","x,","x?.and","text `a ${not x and `ü ${t or f}`}`","value=\"a // b\"","(1 + 2) {","};","} else {","},","}","// foo\r","a or b","foo:","/","not","","\0","\u{7f}","url not x","text(\")\")","x with {"];
    let endings=["\n","\r\n"];
    let comments=[""," "," // 🍏"," // z  "];
    let indents=["","  ","    ","\t","\u{00a0}"];
    let mut s=String::new();
    let count=1_000_000;
    for i in 0..count{
        s.clear();
        s.push_str(pick(&heads));
        s.push_str(pick(&comments));
        for _ in 0..i%5{
            s.push_str(pick(&endings));
            s.push_str(pick(&indents));
            s.push_str(pick(&body));
            s.push_str(pick(&comments));
        }
        s.push_str(pick(&["","\n","\r\n","\n}","\n\n"]));
        b.compare(&s,i);
    }
    println!("{count} token, block and projection comparisons, seed 0x534c415445");
}
