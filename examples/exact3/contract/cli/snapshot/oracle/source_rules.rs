use serde_json::Value;
mod k { include!("abi/source_rules.rs"); }
struct Line {path:String,span:u32}
struct Lines {lines:Vec<Line>}
struct Component {members:Lines}
struct Block {name:String,span:u32}
struct File {components:Vec<Component>,members:Option<Block>}
type CompileError=(String,u32);
fn name_error(id:&str, message:String, span:u32)->CompileError {
    (format!("{id}\0{message}"),span)
}
include!("rules_body.rs");
fn hex(s:&[u8])->String {s.iter().map(|x|format!("{x:02x}")).collect()}
fn source(path:Option<&str>,name:Option<&str>,test:bool) {
    let mut file=File{components:Vec::new(),members:name.map(|s|Block{name:s.into(),span:u32::MAX})};
    file.components.push(Component{members:Lines{lines:vec![]}});
    file.components.push(Component{members:Lines{lines:path.into_iter().map(|s|Line{path:s.into(),span:1}).collect()}});
    let (want,span)=standalone_members(&file).err().unwrap_or_default();
    if test {
        let mut dst=vec![0;want.len()];
        let mut origin=[0];
        let offsets=[u32::MAX,0,if path.is_some(){0}else{u32::MAX},path.unwrap_or("").len() as u32];
        let n=k::cli_snapshot_members(&offsets,path.unwrap_or("").as_bytes(),name.is_some(),
            name.unwrap_or("").as_bytes(),&mut origin,&mut dst).unwrap();
        assert_eq!((n,origin[0],&dst[..]),(want.len() as i64,span,want.as_bytes()),"{path:?} {name:?}");
    } else {
        let opt=|s:Option<&str>|s.map_or("-".to_owned(),|s|hex(s.as_bytes()));
        println!("source\t{}\t{}\t{}\t{span}",opt(path),opt(name),hex(want.as_bytes()));
    }
}
fn text(raw:&[u8],test:bool) {
    let input=std::str::from_utf8(raw).ok();
    let label=input.is_some_and(|x|swift_label(&Value::String(x.into())).is_some());
    let name=input.is_some_and(exact_plan::entry_identifier);
    if test {
        assert_eq!(k::cli_snapshot_label(raw).unwrap(),label,"{raw:?}");
        assert_eq!(k::cli_snapshot_identifier(raw).unwrap(),name,"{raw:?}");
    } else {println!("text\t{}\t{label}\t{name}",hex(raw));}
}
fn counts(watch:bool,counts:&[u64],test:bool) {
    let accepted=!watch||counts.iter().fold(1usize,|n,&m|n.saturating_mul(m as usize))<=64;
    if test {
        assert_eq!(k::cli_snapshot_recommendations(watch,counts).unwrap(),accepted,"{watch} {counts:?}");
    } else {println!("watch\t{watch}\t{}\t{accepted}",counts.iter().map(u64::to_string).collect::<Vec<_>>().join(","));}
}
fn main(){
    if let Some(limit)=std::env::args().nth(1) {
        let limit:usize=limit.parse().unwrap();
        let mut seed=0x9d4d34a9u32;
        let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
        for i in 0..limit {
            let mut bytes=[0u8;64];
            let n=(next()>>18)as usize%65;
            for b in &mut bytes[..n] {*b=(next()>>24)as u8;}
            if i%2==0 {for b in &mut bytes[..n] {*b=32+*b%95;}}
            if i<256 {text(&[i as u8],true);} else {text(&bytes[..n],true);}
            let sample=String::from_utf8_lossy(&bytes[..n]);
            source((i%3!=0).then_some(&sample),(i%5!=0).then_some(&sample),true);
            let factors=[u64::from(next()>>28),u64::from(next()>>28),u64::from(next()>>25),u64::MAX];
            counts(i%4!=0,&factors[..i%5],true);
        }
        println!("{limit}");
        return;
    }
    for s in [""," ","a","A","-a","a-b","a_b9","9","a\u{2028}b","a\u{2029}","\t","\u{a0}","\u{3000}","雪","x\u{85}","\u{7f}","\0","Next train","abc\n","../escape","train","Train","A-","a~"] {text(s.as_bytes(),false);}
    for b in [&[0xc0][..],&[0xe2,0x80],&[0xff]] {text(b,false);}
    for v in [&[][..],&[64],&[8,8],&[8,9],&[1,65],&[65,1],&[65,0],&[u64::MAX,2,0],&[u64::MAX,2],&[2,2,2,2,2,2,1]] {
        for w in [false,true] {counts(w,v,false);}
    }
    for path in [None,Some("./more.contract"),Some(""),Some("列車")] {
        for block in [None,Some("Card")] {source(path,block,false);}
    }
}
