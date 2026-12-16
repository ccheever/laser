#[path="abi/forma_edit.rs"] mod fe;
use serde_json::{Value,json};
use std::collections::BTreeMap;
include!("wire_bodies.rs");

fn main(){
    use fe_packet::try_write;
    let mut calls=0;
    assert_eq!(try_write::<()>(0,|dst|{
        calls+=1;
        if calls==1 {return Ok(-1)}
        assert_eq!(dst.len(),128);
        dst[0]=7;
        Ok(1)
    }).unwrap(),[7]);
    for n in [-2,-3,-4,65,i64::MAX]{assert!(try_write::<()>(0,|_|Ok(n)).is_err())}
    assert!(try_write(0,|_|Err(())).is_err());
    if usize::BITS>32 {assert!(try_write::<()>(usize::MAX,|_|panic!()).is_err())}

    let mut seed=0x1ee7bc31u32;
    let mut pick=|n:usize|{seed^=seed<<13; seed^=seed>>17; seed^=seed<<5; seed as usize%n};
    let kinds=["set-row","set-state","unset-state","remove-param","add-param","unknown","set-token"];
    let states=["hover",":checked","disabled","active","focus-visible","::hover","","\0"];
    let words=["x","_a-b","0x","a.b","","💬","/","a\nb","x\0z","column"];
    let attrs=["label","control","step","help","range","options","priority","group","range step","e",""];
    let fields=["style","state","file","value","name","kind","component","default","attrs","row","at","sha256","node","op"];
    let values=[json!(""),json!("é\n\t\u{1f}"),json!(null),json!(false),json!(true),json!(-0.0),json!(1.5),json!([null,{"q":false}]),json!({}),json!(0),json!(u32::MAX),json!(1u64<<32),json!("a"),json!(["\0"])];
    let mut counts=[0usize;6];
    let mut pkt=Vec::new();
    let mut backing=vec![0;16384];
    let mut iterations=0;
    for i in 0..1_000_000 {
        let mut op=json!({"op":kinds[pick(kinds.len())],"name":"n","kind":"length","component":"X",
            "default":"a\nb","file":"x.contract","style":"S","state":states[pick(states.len())],"value":"green","row":"color","sha256":"d"});
        if pick(3)==0 {
            op.as_object_mut().unwrap().remove("style");
            op["at"]=json!({"line":if pick(2)==0{json!(1)}else{values[pick(values.len())].clone()},"col":u32::MAX});
        }
        if pick(3)==0 {op["name"]=json!(words[pick(words.len())]);}
        for _ in 0..pick(4) {op["attrs"][attrs[pick(attrs.len())]]=values[pick(values.len())].clone();}
        for _ in 0..pick(4) {
            let key=fields[pick(fields.len())];
            if pick(3)==0{op.as_object_mut().unwrap().remove(key);}else{op[key]=values[pick(values.len())].clone();}
        }
        if i%8192==0 {op["default"]=json!("\u{1f}é\n".repeat(1024));}
        let p=forma_param_lines::line_of(&op);
        counts[0]+=p.is_ok() as usize;
        assert_eq!(format!("{p:?}"),format!("{:?}",via::line_of(&op)),"line_of {i} {op}");
        let mut items=vec![op];
        if pick(2)==0 {items.push(json!({"op":"remove-param","name":"next","component":"Q"}));}
        if pick(3)==0 {items.insert(0,values[pick(values.len())].clone());}
        let input=if pick(10)==0{values[pick(values.len())].clone()}else{Value::Array(items)};
        let split=forma_contract::split(&input);
        counts[1]+=split.is_ok() as usize;
        assert_eq!(format!("{split:?}"),format!("{:?}",via::split(&input)),"split {i} {input}");
        let v=values[pick(values.len())].clone();
        let mut request=json!({"key":v,"pairs":[{"file":"f","before":null,"after":"\n"}],"files":{"é":"d"}});
        match pick(5){
            0=>request["pairs"]=v.clone(),
            1=>request["pairs"][0]["before"]=v.clone(),
            2=>request["pairs"].as_array_mut().unwrap().push(json!({"file":"z","after":v})),
            3=>request["pairs"][0]["file"]=v.clone(),
            _=>{request.as_object_mut().unwrap().remove("key");}
        }
        if pick(3)==0{request["files"]=v.clone();}else{request["files"][words[pick(words.len())]]=v;}
        macro_rules! same {($index:expr,$call:ident,$($arg:expr),+)=>{
            {let a=$call($($arg),+);counts[$index]+=a.is_ok() as usize;
             assert_eq!(a,via::$call($($arg),+),"{} {i} {request}",stringify!($call));}
        }}
        same!(2,pairs,&request);
        same!(3,seen_files,&request,"files");
        same!(4,optional,&request,"key");
        same!(5,required,&request,"key");
        let files:Vec<_>=(0..pick(6)).map(|_|(words[pick(words.len())].to_owned(),String::new(),words[pick(words.len())].to_owned())).collect();
        assert_eq!(files_json(&files),via::files_json(&files),"files_json {i} {files:?}");
        // Malformed transport is outside the serde_json domain. Reject a
        // truncated node, every unknown tag and invalid UTF-8 before use.
        pkt.clear();
        pkt.extend([i as u8,1,0,0,0,0xff]);
        assert_eq!(fe::cli_split(&pkt,&mut backing),Ok(-2),"invalid tag {i}");
        pkt.pop();
        assert_eq!(fe::cli_line_of(&pkt,&mut backing),Ok(-2),"truncation {i}");
        iterations+=1;
    }
    println!("{}",json!({"iterations":iterations,"accepted":counts}));
}
