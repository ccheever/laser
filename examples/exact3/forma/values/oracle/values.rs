use super::*;
use std::collections::BTreeSet;
use css::Item;
fn u(dst:&mut Vec<u8>, n:usize) { dst.extend_from_slice(&(n as u32).to_le_bytes()); }
fn string(dst:&mut Vec<u8>, s:&str) {u(dst,s.len()); dst.extend_from_slice(s.as_bytes());}
fn items(out:&mut Vec<u8>, list:&[Item]){
    for item in list {
        match item {
            Item::Ident(s)=>{u(out,0);string(out,s)}
            Item::Hash(s)=>{u(out,1);string(out,s)}
            Item::Number(n)|Item::Percent(n)|Item::Dim(n,_)=>{
                u(out,match item {Item::Number(_)=>2,Item::Percent(_)=>3,_=>4});
                out.extend_from_slice(&n.to_le_bytes());
                if let Item::Dim(_,unit)=item {string(out,unit)}
            }
            Item::Str(s)=>{u(out,5);string(out,s)}
            Item::Func(f,args,text)=>{
                u(out,6);string(out,f);
                for (i,arg) in args.iter().enumerate(){if i>0 {u(out,9)} items(out,arg)}
                u(out,if args.is_empty(){11}else{10}); string(out,text)
            }
            Item::Slash=>u(out,7),
            Item::Op(c)=>{u(out,8);u(out,*c as usize)}
        }
    }
}
fn row(op:usize,s:&str,x:&str,out:Vec<u8>){
    row_bytes(op,s,x.as_bytes(),out);
}
fn row_bytes(op:usize,s:&str,x:&[u8],out:Vec<u8>){
    let mut d=vec![];u(&mut d,op);string(&mut d,s);u(&mut d,x.len());d.extend(x);u(&mut d,out.len());d.extend(out);
    for b in d {print!("{b:02x}")} println!()
}
fn tag(id:&str)->usize{match id {"forma-syntax"=>1,"forma-value-size"=>2,"forma-value-depth"=>3,_=>panic!()}}
pub(super) fn harvest(){
    motions();
    presentation();
    residuals();
    tokens_cases();
    faces();
    quantities();
    value_cases();
    shadows();
    let mut examples=include!("../inputs/css_cases.rs");
    for s in [""," ","a", "λ.し -a --z z-z _1","a.1","a.", "aé","\u{7f}","\u{80}","\u{a0}",
              "0.1E-2Px +.9EM -0% 1e+03 2e 3e-4 1E+ 42e9","1.","4E","1e309","-1e400","1e308","1e-324",
              "#ABCDEF00 # #zx9","a + - * /", "+a","-+", "-","-1-1","+","-.","a\t\x0c\r\n b","a\x0bb",
              ",","x,","f()","f( , )","F(G(1,foo), bar,(), )","a((b+ c) / 3)", "a(b(", "foo( ( ",
              "X(\"hi ) there\")","\"a","'a'","calc(a?)","-exact-platform-color(ios named:测试 , light-dark( #AAA, red ))",
              "-EXACT-PLATFORM-COLOR(ios \"(red)\",  \u{a0} #abc \u{a0} )","-exact-platform-color(ios \"a)b\", red)","-exact-platform-color()",
              "-exact-platform-color(a,)","-exact-platform-color(foo", "-exact-platform-color(a,(b), ? )",
              "-exact-platform-color(ios \"a,b\", rgb(1,2,3))","-exact-platform-color(ios \"a\")tail",
              "AZaz09_ -x +4.9e+3em .5s", "#09AZaz", "1a 2z 3A 4Z", "9e0","0.0e9","\u{7e}","\u{81}"] {
        examples.insert(s.to_string());
    }
    for n in [31,32,33,34]{
        let nested=format!("{}x{}","(".repeat(n),")".repeat(n));
        for v in [nested.clone(),format!("'{nested}'"),format!("\"{nested}\""),format!(")-{nested}"),
            format!("-exact-platform-color(ios don't, {nested})")] {examples.insert(v);}
    }
    for n in [4095,4096,4097]{examples.insert("a".repeat(n));}
    let mut seed=37u32;
    for _ in 0..160{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut s=String::new();
        for _ in 0..seed%35 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(b"\x08\x09\x0a\x0b\x0c\x0d\x0e !\"#$%&'()*+,-./019:;@AZ[\x5c]^_`aez{|}~"[(seed>>16) as usize%40] as char);
        }
        examples.insert(s);
    }
    for v in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"),"/tests/corpus")).unwrap(){
        let p=v.unwrap().path();
        if p.extension().is_none_or(|s|s!="forma"){continue}
        for line in std::fs::read_to_string(p).unwrap().lines(){
            if let Some((_,v))=lex::split_comment(line).0.split_once('='){examples.insert(v.trim().to_owned());}
        }
    }
    for s in &examples {
        let mut out=vec![];
        match css::parse(s) {
            Ok(list)=>{u(&mut out,0);items(&mut out,&list)}
            Err(why)=>{u(&mut out,tag(css::refusal_id(s,&why)));out.extend_from_slice(why.as_bytes())}
        }
        row(0,s,"",out);
        if s.len()>=4095 || s.contains("(((((") || s=="a" {
            for op in [1,2]{
                let mut out=vec![];
                if let Some((id,why))=if op==1 {css::over_limit(s)} else {css::over_bytes("a name",s)}{
                    u(&mut out,tag(id));out.extend_from_slice(why.as_bytes())
                }else{u(&mut out,0)}
                row(op,s,"a name",out)
            }
        }
    }
    for s in ["a".to_string(),"(".repeat(33),"a".repeat(4097)] {
        for why in ["a value nests at most 32 functions deep", "a value nests at most 32 functions dee","a value nests at most 32 functions deeply","bad"] {
            let mut out=vec![];u(&mut out,tag(css::refusal_id(&s,why)));row(3,&s,why,out)
        }
    }
}
