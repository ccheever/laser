#![allow(dead_code)]
#[cfg(standalone)]
#[derive(Debug)]
pub enum Failure { Internal(String) }
#[cfg(standalone)]
impl From<String> for Failure {
    fn from(s:String)->Self { Self::Internal(s) }
}
#[cfg(standalone)]
type Result<T> = std::result::Result<T,Failure>;
#[cfg(standalone)]
mod order_file;
#[cfg(standalone)]
use order_file::*;
#[cfg(not(standalone))]
use exact_apple_tool::{order_file::*,Failure};

fn lit(data:&[u8]) -> String {
    format!("b\"{}\"", data.iter().map(|b| format!("\\x{b:02x}")).collect::<String>())
}
fn failure(e: Failure)->String {
    match e { Failure::Internal(s)=>s, #[allow(unreachable_patterns)] _=>panic!("{e:?}") }
}
fn parse(data:&[u8], i:usize) {
    println!("pub fn test_parse_{i}() -> bool:\n\tlet s={}\n\tvar pairs: FixedArray[u32,128]=fixed_new()",lit(data));
    println!("\tlet n=at_validated_order_file_parse_bytes(s:, edit spans: pairs.as_mut_slice())");
    match ValidatedOrderFile::parse_bytes(data.to_vec(),"sample") {
        Ok(v)=>{
            assert_eq!(v.bytes(),data);
            println!("\tif n!={}: return false",v.symbols().len());
            for (j,name) in v.symbols().iter().enumerate(){
                println!("\tif pairs[{}]!={} or not s.eq_at(pairs[{}],{}): return false",2*j+1,name.len(),2*j,lit(name.as_bytes()));
            }
            println!("\treturn true");
        }
        Err(e)=>{
            let msg=failure(e);
            let code=[" is empty;", " exceeds ", " contains a NUL byte;", " is not valid UTF-8;", " has malformed symbol line ", " lists zero symbols;"].iter().position(|p|msg.starts_with(&format!("order file sample{p}"))).unwrap()+1;
            println!("\tif n!=-{code}: return false");
            let second=if code==5 { "s.tail(pairs[0]).take(pairs[1])" }else{ "b\"\"" };
            println!("\treturn at_ordering_test_message(code: {code}, first: b\"sample\", second: {second}, x: 0, y: 0, expected: {})",lit(msg.as_bytes()));
        }
    }
}
fn main(){
    maps();
    effects();
    let mut cases=vec![vec![], b"# only comments\n\n".to_vec(), b"_main\0_foo\n".to_vec(),vec![255,254],b"_bad symbol\n".to_vec(),b"# launch order\n_main\narm64:_exact_session_create\n".to_vec(),b"_main\n_exact_session_create\n".to_vec(),b"\xff\0".to_vec(),b"a\nb:\r\n".to_vec(),"\u{2003}# c\n arm:o.o:  λ\r\nx\nx".as_bytes().to_vec(),"x\u{3000}y".as_bytes().to_vec(),b"\n #\t\n\t : #ok ".to_vec(),b"\xf0\x9f".to_vec()];
    cases.push("x\t\u{301}\\\"\u{7f} 😊".as_bytes().to_vec());
    let mut seed=1237001u32;
    for n in 1..33 {
        cases.push((0..n).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            b"abC_:# \n\r\t\x80\0"[(seed>>16) as usize%12]}).collect());
    }
    for (i,b) in cases.iter().enumerate(){parse(b,i);}
    for n in [MAX_ORDER_FILE_BYTES-1,MAX_ORDER_FILE_BYTES,MAX_ORDER_FILE_BYTES+1]{
        let mut b=vec![b' ';n]; b[0]=b'a';
        let ok=ValidatedOrderFile::parse_bytes(b,"sample").is_ok();
        println!("pub fn test_size_{n}() -> bool:\n\treturn at_ordering_size({n})=={}",if ok{0}else{-2});
    }
}

fn maps(){
    let inline=b"# Object files:\n[  1] app.o\n# Symbols:\n0x1000\t0x10\t[  1] _main\n0x1010\t0x20\t[  1] _exact_session_create\n0x1030\t0x10\t[  1] _exact_session_open\n";
    let mut cases: Vec<(&[u8],Vec<&str>)>=vec![
        (inline,vec!["_main","_exact_session_create","_exact_session_open"]),
        (inline,vec!["_exact_session_open","_main"]),
        (inline,vec!["_main","_nonexistent_symbol"]),
        (b"# Symbols:\n0x1000\t0x10\t[  1] _main\n0x1010\t0x20\t[  1] _exact_session_create\n",vec!["_main","_exact_session_create"]),
        (b"",vec![]),(b"",vec![""]),
        (b"0x0\t\t]a\n# Symbols:\n# Dead Stripped Symbols:\n0x0\t\t]a",vec!["a"]),
        (b"# Symbols:\r\n0x0\t\t]a\tgarbage\n0xff\t\t]a\n0x0\t\t]b",vec!["a","b","a"]),
        (b"# Symbols:\n0x0\t\t]\n0xA\t\t]\xe1\x80\n0xF\t\t]\xff\xfe",vec!["","�","��"]),
        ("# Symbols:\n 0x+F\u{2003}\t0\t] λ \r\n0x0000000000000000000f\t\t]b".as_bytes(),vec!["λ","b"]),
        (b"# Symbols:\n0xFFFFFFFFFFFFFFFF\t\t]A\n0x0\t\t]B",vec!["A","B"]),
        (b"# Symbols:\n0x10000000000000000\t\t]a\n0x+\t\t]a\n0X0\t\t]a\n0x\t\t]a\n0xg\t\t]a",vec!["a"]),
        (b"# Symbols:\n#\n\n0x1\t\t[2 a\t]a\n0x1\t]a\n0x1\n0x1\t\t]ba",vec!["a"]),
        (b"# Symbols:\n0xABCDEF\t\t]ab\n0xabcdef\t\t]cd",vec!["ab","cd"]),
        (b"# Symbols: \n0x1\t0\t[1] a\n",vec!["a"]),
        (b"# Symbols:\r\r\n0x1\t0\t[1] a\n",vec!["a"]),
        (b"# Symbols:\n0x1\t0\t[1] a\n",vec!["a"]),
        (b"# Symbols:\r\n0x1\t0\t[1] a\n",vec!["a"]),
        (b"# Symbols:\n# Symbols\n0x1\t0\t[1] a\n",vec!["a"]),
        (b"# Symbols:\n# Symbols:X\n0x1\t0\t[1] a\n",vec!["a"]),
        (b"# Symbols:X\n# Symbols:\n0x1\t0\t[1] a\n",vec!["a"]),
        (b"# Symbols:\n0x1\t\t]a\n0x2\t\t]c\n0x3\t\t]a",vec!["a","c","a"]),
        (b"# Symbols:\n0x2\t\t]a\n0x1\t\t]c",vec!["a","c"]),
        (b"# Symbols:\n0x1\t\t]a",vec!["a","a","missing"]),
        (b"# Symbols:\n0x1\t\t]abcde\n0x2\t\t]abcdef\n#",vec!["abcdef","abcdef"]),
        (b"# Symbols:\n0x1\t\t]a\n#",vec!["z"]),
        (b"# Symbols:\n0x1\t\t]a\n#",vec!["a "]),
        (b"# Symbols:\n0x1\t\t]a b\tF\n",vec!["a b"]),
        ("# Symbols:\n0x1\t\t]abc🦀x\n0x2\t\t]abc🦀y".as_bytes(),vec!["abc🦀y"]),
    ];
    for (i,(data,raw)) in cases.drain(..).enumerate(){
        let names:Vec<_>=raw.iter().map(|s|s.to_string()).collect();
        let mut offset=0;
        println!("pub fn test_map_{i}() -> bool:\n\tvar a: FixedArray[u32,8]=fixed_new()\n\tvar d: FixedArray[u64,3]=fixed_new()");
        for (j,s) in names.iter().enumerate(){
            println!("\ta[{}]={offset}\n\ta[{}]={}",2*j,2*j+1,s.len());
            offset+=s.len();
        }
        println!("\tlet code=at_verify_link_map_order(data: {}, names: {}, spans: a.as_slice().take({}), edit detail: d.as_mut_slice())",lit(data),lit(names.concat().as_bytes()),2*names.len());
        println!("\tif not at_ordering_check_windows(data: {}, names: {}, spans: a.as_slice().take({}), d: d.as_slice(), code:, width: 12): return false",lit(data),lit(names.concat().as_bytes()),2*names.len());
        match verify_link_map_order(data,&names){
            Ok(())=>println!("\treturn code==0"),
            Err(e)=>{
                let msg=failure(e);
                let code=if msg.contains("did not resolve"){1}else{2};
                println!("\treturn code=={code} and at_ordering_test_map_message(code:, names: {}, spans: a.as_slice(), d: d.as_slice(), expected: {})",lit(names.concat().as_bytes()),lit(msg.as_bytes()));
            }
        }
    }
}
fn effects(){
    use std::{fs,path::Path};
    // This program starts with the opt-in variable absent.
    let mut tail=vec![];
    let out=Path::new("out/");
    let exe=Path::new("/app/Hello");
    assert!(append_link_tail(out,exe,&mut tail).unwrap().is_none());
    let tmp=std::env::temp_dir().join(format!("order-vectors-{}",std::process::id()));
    fs::create_dir(&tmp).unwrap();
    let v=ValidatedOrderFile::parse_bytes(b"x\n".to_vec(),"x").unwrap();
    let stage=v.stage_private(&tmp).unwrap();
    let path=stage.path().to_owned();
    let mut args=stage.linker_args();
    assert_eq!(args[3],path.to_string_lossy());
    args[3]="candidate".into();
    assert_eq!(fs::read(&path).unwrap(),v.bytes());
    drop(stage);
    assert!(!path.exists());
    for (i,(call,expected)) in [
        ("at_append_link_tail(suffix: false, path: b\"out/\",",tail[..8].join("\0")),
        ("at_append_link_tail(suffix: true, path: b\"/app/Hello\",",tail[8..].join("\0")),
        ("at_ordering_args(path: b\"candidate\",",args.join("\0")),
    ].into_iter().enumerate(){
        println!("pub fn test_frame_{i}() -> bool:\n\tvar buf: FixedArray[u8,256]=fixed_new()");
        println!("\tlet want={}\n\tif {call} edit dst: buf.as_mut_slice().take_mut(want.len-1))!=-as_i64(want.len): return false",lit(expected.as_bytes()));
        println!("\tif buf[0]!=0 or {call} edit dst: buf.as_mut_slice().take_mut(want.len))!=as_i64(want.len): return false\n\treturn buf.as_slice().eq_at(0,want)");
    }
    let oversized=tmp.join("big");
    fs::File::create(&oversized).unwrap().set_len(4194305).unwrap();
    let mut sink=vec![];
    let empty=stage_optional(Some(Path::new("")),&tmp,&mut sink).err().unwrap();
    for (code,msg) in [(18,empty),(10,ValidatedOrderFile::load(&tmp).unwrap_err()),(11,ValidatedOrderFile::load(&oversized).unwrap_err()),(2,ValidatedOrderFile::parse_bytes(vec![0;4194305],"sample").unwrap_err())]{
        let result=failure(msg).replace(&oversized.display().to_string(),"sample").replace(&tmp.display().to_string(),"sample");
        println!("pub fn test_failure_{code}() -> bool:\n\treturn at_ordering_test_message(code: {code}, first: b\"sample\", second: b\"\", x: 0, y: 0, expected: {})",lit(result.as_bytes()));
    }
    fs::remove_dir_all(tmp).unwrap();
}
