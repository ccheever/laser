use serde_json::{json,Value};
#[allow(unused_imports)] mod bindings {include!("abi/record.rs");}
use bindings::ffi as dt_ffi;
struct Case{name:String}
struct Scripted{case:Case}
#[derive(Clone)] struct Prepared{lean:String}
mod leanrun{pub(super) fn module(items:&[String])->String{items[0].clone()}}
fn clone_case(s:&String)->String{s.clone()}
fn hash(bytes:&[u8])->String{String::from_utf8(bytes.to_vec()).unwrap()}
fn programs()->Vec<String>{PROGRAMS.iter().map(|s|s.to_string()).collect()}
fn hex(raw:&[u8])->String{raw.iter().map(|b|format!("{b:02x}")).collect()}

fn check(items:&[(String,String,Vec<String>)],digest:&str)->String{
    let scripts=items.iter().map(|(name,_,_)|Scripted{case:Case{name:name.clone()}}).collect::<Vec<_>>();
    let prepared=items.iter().map(|(_,replay,_)|Prepared{lean:replay.clone()}).collect::<Vec<_>>();
    let observations=items.iter().map(|(_,_,lines)|lines.clone()).collect::<Vec<_>>();
    let want=stock(&scripts,&prepared,&observations,digest).unwrap();
    let got=dt_encode(&scripts,&prepared,&observations,digest).unwrap();
    assert_eq!(want,got);
    got
}
fn random(seed:&mut u64,limit:usize)->usize{
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed>>32) as usize % limit
}
fn main(){
    let rounds=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let original=std::fs::read_to_string(std::path::Path::new(&std::env::var_os("RUST_TREE").unwrap())
        .join("semantics/gate/expectations.json")).unwrap();
    let record:Value=serde_json::from_str(&original).unwrap();
    let real=record["cases"].as_array().unwrap().iter().map(|c|(
        c["name"].as_str().unwrap().into(),c["replay"].as_str().unwrap().into(),
        serde_json::from_value(c["lean"].clone()).unwrap())).collect::<Vec<_>>();
    assert_eq!(original,check(&real,record["inputs"].as_str().unwrap()));
    let pool=["","a","\r\n","\\\"","🦊","\0\x01\x08\x0c\x1f","é","a/b","\t","end","x\u{2028}y"];
    let long=format!("{}🦊{}{}","x".repeat(1023),"\0".repeat(2048),"\r\n\\\"é".repeat(900));
    check(&[(long.clone(),long.clone(),vec![long.clone(),String::new(),long.clone()])],&long);
    let scripts=[Scripted{case:Case{name:"one".into()}},Scripted{case:Case{name:"two".into()}}];
    let prepared=[Prepared{lean:"a".into()},Prepared{lean:"b".into()}];
    let lines=[vec!["line".to_string()],vec![]];
    for a in 0..=2 {for b in 0..=2 {for c in 0..=2 {
        let args=(&scripts[..a],&prepared[..b],&lines[..c]);
        let mut bytes=vec![];
        dt_encode_into(args.0,args.1,args.2,"",&programs(),&mut bytes).unwrap();
        assert_eq!(stock(args.0,args.1,args.2,"").unwrap().as_bytes(),bytes);
    }}}
    let mut seed=42;
    for i in 0..rounds {
        let mut pick=||pool[random(&mut seed,pool.len())].to_string();
        let items=(0..i%4).map(|j|(pick(),pick(),(0..(i+j)%5).map(|_|pick()).collect::<Vec<_>>())).collect::<Vec<_>>();
        let digest=pick();
        let mut strings=vec![];
        let mut cases=vec![];
        let mut counts=vec![];
        for (name,replay,lines) in &items {
            cases.push(json!({"name":name,"replay":replay,"lean":lines}));
            strings.push(name.clone());
            strings.push(replay.clone());
            strings.extend_from_slice(lines);
            counts.push(lines.len() as u8);
        }
        let programs=(0..(i/4)%3).map(|_|pick()).collect::<Vec<_>>();
        let expected=format!("{}\n",json!({"version":2,"cases":cases,"programs":programs,"inputs":digest}));
        strings.push(digest.clone());
        strings.extend_from_slice(&programs);
        let text=strings.concat();
        let sizes=strings.iter().map(|s|s.len() as u8).collect::<Vec<_>>();
        let mut sum=0;
        let ends=sizes.iter().map(|&len|{sum+=len as u32;sum}).collect::<Vec<_>>();
        let ns=counts.iter().map(|&n|n as u32).collect::<Vec<_>>();
        let mut buf=vec![0;expected.len()];
        let n=dt_ffi::dt_record(text.as_bytes(),&ends,&ns,&mut [0;64],&mut buf).unwrap();
        assert_eq!(n,buf.len() as i64,"{expected}");
        assert_eq!(buf,expected.as_bytes(),"{expected}");
        let scripts=items.iter().map(|(name,_,_)|Scripted{case:Case{name:name.clone()}}).collect::<Vec<_>>();
        let prepared=items.iter().map(|(_,replay,_)|Prepared{lean:replay.clone()}).collect::<Vec<_>>();
        let observations=items.iter().map(|(_,_,lines)|lines.clone()).collect::<Vec<_>>();
        let mut stream=vec![];
        dt_encode_into(&scripts,&prepared,&observations,&digest,&programs,&mut stream).unwrap();
        assert_eq!(stream,buf,"stream differed on {expected}");
        if i<32{
            check(&items,&digest);
            println!("{}\t{}\t{}\t{}",hex(text.as_bytes()),hex(&sizes),hex(&counts),hex(&buf));
        }
    }
    eprintln!("{} {}",real.len(),original.len());
}
