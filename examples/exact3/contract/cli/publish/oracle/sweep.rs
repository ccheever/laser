// Rust projections of the same two schema visitors, plus direct Path
// and journal-slot predicates. Seed and first divergent document are stable.
#[path = "cases/abi.rs"]
mod k;
use serde_json::Value;
use std::{collections::BTreeMap,ffi::OsStr,os::unix::ffi::OsStrExt,path::Path};

type Keys=BTreeMap<String,BTreeMap<String,Vec<String>>>;
fn arguments(s:&[u8])->Option<Vec<u8>>{
    let value:Value=serde_json::from_slice(s).ok()?;
    let mut map=BTreeMap::new();
    for (name,fields) in value.as_object()?{
        let mut list=Vec::new();
        for f in fields.as_array()?{list.push(f.get("name")?.as_str()?);}
        map.insert(name,list);
    }
    Some(serde_json::to_vec(&map).unwrap())
}
fn main(){
    let mut seed=0x3f17a29du32;
    let mut bad=0usize;
    let mut good=0usize;
    let mut counts=[0;6];
    let mut text=[0;4096];
    let mut key_successes=0;
    let mut tape=[0;4096];
    let mut buf=[0;4096];
    let mut dst=[0;4096];
    let mut invalid=0;
    for i in 0..1_000_000{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let tag=(seed>>24) as u8;
        let name=match i%6 {0=>"".into(),1=>"\\u0078".into(),2=>"♫🤝".into(),3=>"a\\n\\\"b".into(),_=>format!("{seed:x}")};
        let mut s=match i%10{
            0=>format!(r#"{{"z":[{{"name":"{name}","extra":{{"n":[1,true]}}}}],"a":[]}}"#),
            1=>format!(r#"{{"b":false,"b":[{{"name":"old","name":"{name}"}}]}}"#),
            2=>format!(r#"{{"{name}":{{"Ctrl":["one","two"]}}}}"#),
            3=>format!(r#"{{"k":{{"{name}":["x",null]}}}}"#),
            4=>format!("{{\n\t\"{name}\" : [ ]\r\n}}"),
            5=>format!(r#"{{"a":[{{"name":{seed}}}]}}"#),
            6=>format!(r#"{{"a":[{{"name":"{name}"}}]}}"#),
            7=>format!(r#"{{"k":{{"x":["{name}"]}},"k":{{"y":[]}}}}"#),
            8=>format!("{}null{}","[".repeat((tag%132) as usize),"]".repeat((tag%132) as usize)),
            _=>format!(r#"{{"{name}":[{{"n\u0061me":"value"}}]}}"#),
        }.into_bytes();
        if i%3==0 {let pos=(seed as usize)%s.len();s[pos]=tag;}
        if i%37==0 {s.truncate(seed as usize%(s.len()+1));}
        if std::str::from_utf8(&s).is_err(){invalid+=1}
        let want=arguments(&s);
        let n=k::cli_publish_json(&s,&mut tape,&mut buf).unwrap();
        let got=if n<0{None}else{
            let m=k::cli_surface_arguments(&buf[..n as usize],&mut dst).unwrap();
            if m<0 {None} else {Some(&dst[..m as usize])}
        };
        assert_eq!(got,want.as_deref(),"arguments {i} {s:?}");
        if got.is_some(){good+=1}else{bad+=1}
        counts[0]+=1;
        let keys=serde_json::from_slice::<Keys>(&s).unwrap_or_default();
        if !keys.is_empty(){key_successes+=1}
        let want=serde_json::to_vec(&keys).unwrap();
        let n=k::cli_surface_keys(&s,&mut tape,&mut dst).unwrap();
        let got=if n==0 {&b"{}"[..]}else{&dst[..n as usize]};
        assert_eq!(got,want,"keys {i} {s:?}");
        counts[1]+=1;
        for mode in [false,true] {
            let n=k::cli_surface_read(mode,1,&s,&mut tape,&mut buf,&mut dst,&mut text).unwrap();
            if mode {
                if n==-3 {assert!(keys.is_empty(),"keys {i} {s:?}");}
                else {
                    assert!(n>=0,"keys {i} {s:?} {n}");
                    let mut pos=0;
                    for (a,b) in &keys {
                        row(&tape,&text,&mut pos,1,a);
                        for (x,values) in b {
                            row(&tape,&text,&mut pos,2,x);
                            for v in values {row(&tape,&text,&mut pos,3,v);}
                        }
                    }
                    assert_eq!(pos,n as usize,"keys {i} {s:?}");
                }
            } else if let Some(expected)=arguments(&s) {
                let map=serde_json::from_slice::<BTreeMap<String,Vec<String>>>(&expected).unwrap();
                let mut pos=0;
                for (a,values) in map {
                    row(&tape,&text,&mut pos,1,&a);
                    for v in values {row(&tape,&text,&mut pos,3,&v);}
                }
                assert_eq!(n,pos as i64,"args {i} {s:?}");
            } else {
                let error=match serde_json::from_slice::<Value>(&s) {
                    Ok(_)=>"expected surface names mapped to argument declarations with a `name` string".to_owned(),
                    Err(e)=>e.to_string(),
                };
                assert_eq!(n,-2,"args {i} {s:?}");
                assert_eq!(std::str::from_utf8(&text[..tape[0] as usize]).unwrap(),error,"diagnostic {i} {s:?}");
            }
            counts[4+mode as usize]+=1;
        }
        let mut slot=format!(".exact-publication-{seed:x}").into_bytes();
        slot.push(tag);
        let rest=&slot[b".exact-publication-".len()..];
        let valid=rest.iter().all(|x|x.is_ascii_alphanumeric()||*x==b'-');
        assert_eq!(k::cli_publish_slot_valid(&slot).unwrap(),valid,"slot {i} {slot:?}");
        counts[2]+=1;
        let mut path=format!("logic/{seed:x}").into_bytes();
        if tag!=0 && tag!=47 {path.push(tag)}
        path.extend_from_slice([b".rs".as_slice(),b".rS",b"/Cargo.toml",b"/.rs",b"/x.rs",b"/MyCargo.toml",b"/xCargo.toml"][i%7]);
        if i==0 {path=b"logic/MyCargo.toml".to_vec()}
        let p=Path::new(OsStr::from_bytes(&path));
        let best=Path::new("logic/7.rs");
        let eligible=p.extension().is_some_and(|ext|ext=="rs")||p.ends_with("Cargo.toml");
        let ns=if i==0 {2} else {seed%3};
        let expected=eligible && (ns>1 || (ns==1 && p<best));
        assert_eq!(k::cli_surface_newer_rust_than(&path,1,ns,b"logic/7.rs",1,1).unwrap(),expected,"mtime {i} {path:?}");
        counts[3]+=1;
    }
    println!("sweep {:?} valid {good} refused {bad} key_maps {key_successes} invalid_utf8 {invalid}",counts);
}

fn row(rows:&[u32],strings:&[u8],at:&mut usize,tag:u32,expected:&str){
    let r=&rows[*at..*at+3];
    let start=r[1] as usize;
    assert_eq!(r[0],tag);
    assert_eq!(&strings[start..start+r[2] as usize],expected.as_bytes());
    *at+=3;
}
