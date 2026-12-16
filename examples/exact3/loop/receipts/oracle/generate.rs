#![allow(dead_code,unused_imports)]
use std::{cell::RefCell, collections::BTreeMap, path::Path};
include!("abi/receipts.rs");
include!("original.rs");
include!("more.rs");
mod history_ref;
mod units {
    pub struct Units;
    pub struct Unit;
}
struct Inputs(Vec<(String,String)>);
struct Qualification { tree:String, base:String }
mod work {
    use super::*;
    pub struct Counts { pub main_history_calls: u64, pub changed_input_projections: u64 }
    pub struct Work<'a> { pub diff:&'a str, pub log:&'a str }
    impl Work<'_> {
        pub fn add(&self, f: impl FnOnce(&mut Counts)) {
            f(&mut Counts { main_history_calls:0, changed_input_projections:0 });
        }
        pub fn capture(&self, _: &Path, argv: &[&str], _: &[()], _: Option<std::time::Instant>) -> Result<String,String> {
            Ok(match argv[1] {
                "diff-tree" => self.diff,
                "log" => self.log,
                _=>panic!("{argv:?}"),
            }.into())
        }
    }
}
impl Inputs {
    fn load_control(&mut self,_:&Path,path:&str,oid:&str,_:std::time::Instant,_:&work::Work) -> Result<(),String> {
        self.0.push((path.into(),oid.into()));
        Ok(())
    }
    fn reading(&self,_:&units::Units,_:&units::Unit,_:&str,e:&[String],_:&impl Fn(&str)->bool)->Option<String>{
        Some(e.concat())
    }
}

fn hex(s:&str)->String {
    s.as_bytes().iter().map(|b|format!("{b:02x}")).collect()
}

fn get(s:&str,w:u64)->&str {
    if w==u64::MAX {return "absent"}
    let i=(w>>32) as usize;
    &s[i..i+w as u32 as usize]
}

fn history(diff:&str, log:&str, fixed:bool) {
    let q=Qualification {tree:"a".into(),base:"b".into()};
    let mut inputs=Inputs(vec![]);
    let mut diagnostics=Vec::new();
    let work=work::Work {diff,log};
    let result=history_ref::History::load(Path::new("."),(&q,"c","d"),&mut inputs,&work,&mut diagnostics);
    let mut rows=[0;128];
    let code=ffi::lo_receipts_history(diff.as_bytes(),log.as_bytes(),&mut rows).unwrap();
    let mut line=String::new();
    if fixed {line=format!("h\t{}\t{}",hex(diff),hex(log));}
    match result {
        Err(e)=>{
            assert!(code>1<<63,"{diff:?} {code} {e}");
            let mut dst=[0;128];
            let n=ffi::lo_receipts_diagnostic(code as u32,&[],&mut dst).unwrap();
            assert_eq!(e.as_bytes(),&dst[..n as usize],"{diff:?}");
            if fixed {line+=&format!("\terr\t{}",hex(&e));}
        }
        Ok(h)=>{
            let expected=history_ref::unpack(h);
            assert_eq!(code as usize,expected.len()+diagnostics.len(),"{diff:?} {log:?}");
            let mut matched=vec![];
            let mut missing=vec![];
            let mut loads=vec![None;inputs.0.len()];
            if fixed {line+="\tok";}
            for row in rows[..code as usize*7].chunks_exact(7) {
                let path=get(diff,row[0]);
                if row[5]==u64::MAX {
                    let mut dst=[0;256];
                    let n=ffi::lo_receipts_diagnostic(0,path.as_bytes(),&mut dst).unwrap();
                    missing.push(String::from_utf8(dst[..n as usize].to_vec()).unwrap());
                    if fixed {line+=&format!("\t-{}",hex(path));}
                } else {
                    let commit=get(log,row[5]);
                    let old=[get(diff,row[1]).to_owned(),get(diff,row[2]).to_owned()];
                    let new=[get(diff,row[3]).to_owned(),get(diff,row[4]).to_owned()];
                    loads[row[6] as usize-1]=Some((path.to_string(),old[0].clone()));
                    if fixed {
                        let e=&expected[matched.len()];
                        let rank=inputs.0.iter().position(|(p,_)| p==&e.0).unwrap()+1;
                        line+=&format!("\t+{},{},{},{},{},{},{}",hex(&e.0),hex(&e.2[0]),hex(&e.2[1]),hex(&e.3[0]),hex(&e.3[1]),hex(&e.1),rank);
                    }
                    matched.push((path.into(),commit.into(),old,new));
                }
            }
            assert_eq!(expected,matched,"{diff:?} {log:?}");
            assert_eq!(missing,diagnostics,"{diff:?} {log:?}");
            assert_eq!(inputs.0,loads.into_iter().map(Option::unwrap).collect::<Vec<_>>());
        }
    }
    if fixed {println!("{line}");}
}

fn cargo(s:&str, fixed:bool) {
    let mut names=[0;256];
    let expected=cargo_packages(s);
    let n=ffi::lo_receipts_cargo(s.as_bytes(),&mut names).unwrap();
    assert_eq!(n,expected.len() as u64,"{s:?}");
    if fixed {print!("c\t{}",hex(s));}
    for (i,v) in expected.iter().enumerate() {
        assert_eq!(get(s,names[i]),*v,"{s:?}");
        if fixed {print!("\t{}",hex(v));}
    }
    if fixed {println!();}
}

fn main() {
    let commands=["","cargo test -p new","cargo test -p app","cargo -p foo@1 -- -p bar",
        "env X=3 /a/cargo --package='x' || cargo -py && cargo -p=abc;cargo --package z",
        "cargo -p -p pkg | echo cargo -p no", "cargo -p 'x || y' -p \"a\\\"b\" -pfoo\\ bar",
        "cargo -p @x -p '' -p --", "cargo -p \\🦀 && cargo -p\"hé@1\"","x/cargo -p=a; /cargo -pX",
        "env\tcargo\n--package=a\r-p=b\x0c-p=c","cargo -p'open","cargo -pfoo\\","cargo -p= --package= || cargo -p a&b"];
    let diffs=["","a","a\0",":a\0b\0",":1 2 3 4 5 6\0p","::1 2 a b M\0p",
        ":000000 100644 o n A\0p\0:100755 000000 w x D\0a\0","1 2 a b M\0p\03 4 c d Z\0p\0",
        "  \t1\r2   old\x0cnew M  \0a\0:1 2 a b M\0p\0:3 4 c d M\0z\0",
        ":a b c d e\0\0","1 2 a b M\0🦀\0"];
    let logs=["","\0","\0head\0\np\0\0old\0\np\0a\0","a\0\nz\0a\0p","\0bad\0\0keep\0\na\0a\0🦀\0","\0\0\np"];
    let paths=["Cargo.toml","Cargo.lock","loop/tables/units.toml","copied/.toml","copied/a/b.toml","copied/a.TOML","copied/toml","copieD/a.toml","Cargo.lockx","","🦀"];
    if std::env::args().len()>1 {
        more(true);
        for s in commands {cargo(s,true);}
        for d in diffs {for l in logs {history(d,l,true);}}
        for s in paths {println!("p\t{}\t{}",hex(s),partial(s));}
        return
    }
    let mut seed=0xb2a6e9dfu32;
    let mut pick=|n:usize| {
        seed^=seed<<13; seed^=seed>>17; seed^=seed<<5;
        seed as usize%n
    };
    let words=["cargo"," -p"," --package","=z@1","\t","\r"," 🦀"," env ","'","\"","\\","&&",";","||","/cargo ","p","-p=", " -- ","\n","|","\x0b","a@b","\0"];
    let names=["a","p","🦀","a\nb","z","","b\t","\0"," x "];
    let mut count=0;
    for i in 0..1_000_000 {
        let mut s=String::from(commands[pick(commands.len())]);
        for _ in 0..pick(12) {s+=words[pick(words.len())];}
        cargo(&s,false);
        let mut path=String::from(paths[pick(paths.len())]);
        if pick(2)==0 {path+=names[pick(names.len())];}
        assert_eq!(partial(&path),ffi::lo_receipts_partial(path.as_bytes()).unwrap(),"{path:?}");
        let mut d=String::from(diffs[pick(diffs.len())]);
        let mut l=String::from(logs[pick(logs.len())]);
        let name=names[pick(names.len())];
        if pick(2)==0 {d+=&format!(":1 2 old {i} M\0{name}\0");}
        if pick(2)==0 {l+=&format!("\0\0{i}\0\n{name}\0");}
        if pick(4)==0 {d.truncate(d.char_indices().nth(pick(d.len()+1)).map_or(d.len(),|p|p.0));}
        history(&d,&l,false);
        count+=1;
    }
    for byte in 0u8..=255 {
        let s=[byte];
        if std::str::from_utf8(&s).is_err() {
            assert_eq!(ffi::lo_receipts_cargo(&s,&mut []).unwrap(),1<<63);
            assert_eq!(ffi::lo_receipts_history(&s,&[],&mut []).unwrap(),1<<63);
            assert!(!ffi::lo_receipts_partial(&s).unwrap());
        }
    }
    let listings=more(false);
    println!("{{\"listing\":{listings},\"cargo\":{count},\"partial\":{count},\"history\":{count}}}");
}
