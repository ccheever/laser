#[path = "cases/abi.rs"]
mod k;
use serde_json::{json, Value};
use std::collections::BTreeSet;
include!("cases/decisions.rs");

fn main() {
    let mut seed=0x291f27c5u32;
    let mut counts=[0usize; 7];
    let mut rejected=[0usize; 7];
    let mut tmp=[0u8;4096];
    let mut dst=[0u8;4096];
    let mut tape=[0u32;4096];
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let tag=(seed>>24) as u8;
        let key=format!("q{}-{}-{}",seed,char::from(tag),'雪');
        let item=json!({"itemId":key,"title":"","type":if seed&32==0{"product"}else{"subscription"},"price":{"currency":"USD","value":seed.to_string()}});
        let mut doc=json!([item,item]);
        doc[1]["itemId"]=json!(seed.to_string());
        match tag%11 {
            0=>doc=json!({}),1=>doc=json!([]),2=>doc[0]=Value::Null,
            3=>doc[1]=item,4=>doc[1]["itemId"]=json!(""),
            5=>doc[0]["price"]["currency"]=json!(0),6=>doc[1]["type"]=json!("x"),
            7=>doc[1]["title"]=Value::Null,_=>()
        }
        let encoded=doc.to_string();
        let want=check_catalog(&doc);
        let got=k::cli_reach_catalog(encoded.as_bytes(),&mut tape).unwrap();
        assert_eq!(got,want,"catalog {i} {encoded}");
        counts[0]+=1; rejected[0]+=usize::from(got!=0);

        let ty=["string","bool","number","object"][(seed>>9) as usize%4];
        let name="é".repeat([1,128,129,7][(seed>>12) as usize%4]);
        let desc=if seed%17==0{"\u{2003} "}else{"print"};
        let sig=json!({"description":desc,"parameters":[[key,ty]],"returns":if tag%17==0{"array"}else{"bool"},"consequence":if seed&16==0{"destroys"}else{"reads"}});
        let mut face=match tag%8 {
            0=>json!({"doors":["web","bogus"]}),1=>json!({"doors":[]}),
            2=>json!({"doors":["apple",null,"apple"]}),3=>json!({"doors":[2,true,"android","web"]}),
            4=>json!({"doors":["web"]}),_=>json!({})
        };
        let param=match (seed>>6)%7 {
            0=>json!({"type":"integer"}),1=>json!({"type":key}),2=>json!({"entity":"Book"}),
            3=>json!({"entity":"Missing"}),4=>json!({"entity":false}),_=>json!({})
        };
        face["parameters"]=if seed%19==0 {json!({"other":{}})} else {json!({key.clone():param})};
        let kinds=json!({"Book":{}});
        let want=check_face(&name,&sig,&face,&kinds);
        let mut info=[0;2];
        let got=k::cli_reach_face(name.as_bytes(),desc.as_bytes(),sig.to_string().as_bytes(),face.to_string().as_bytes(),kinds.to_string().as_bytes(),&mut info,&mut dst).unwrap();
        match want {
            Ok(doors)=>{assert!(got>=0,"face {i} {sig} {face} {got}");assert_eq!(&dst[..got as usize],doors.as_bytes(),"face {i} {sig} {face}");
                let n=k::cli_reach_doors(&dst[..got as usize],&mut tape).unwrap();
                let observed:Vec<_>=tape[..n as usize].iter().map(|&tag|DOORS[tag as usize-1]).collect();
                assert_eq!(json!(observed).to_string(),doors);},
            Err((id,msg))=>{
                let code=match id{
                    "intents-door"=>-4,"intents-destroys-door"=>-5,"intents-web-description"=>-6,
                    "intents-web-name"=>-7,_ if msg.contains("may only")=>-8,
                    _ if msg.contains("its entity kind")=>-9,_ if msg.contains("only a string")=>-10,
                    _ if msg.contains("a face's parameter")=>-11,_ if msg.contains("names parameter")=>-12,
                    _ if msg.contains("returns")=>-13,_=>panic!("{msg}")
                };
                assert_eq!(got,code,"face {i} {sig} {face} {msg}");
                let n=k::cli_reach_error(got,name.as_bytes(),sig.to_string().as_bytes(),face.to_string().as_bytes(),&info,&mut dst).unwrap();
                assert_eq!(&dst[..n as usize],format!("{id}: {msg}").as_bytes(),"face error {i}");
                rejected[1]+=1;
            }
        }
        counts[1]+=1;
        let mut sub=match tag%5 {0=>Value::Null,1=>json!({}),2=>json!({"shortcuts":null}),_=>json!({"manifest":42,"catalog":"old","shortcuts":[],"a":key})};
        let kind=if seed&1==0 {1}else{3};
        let bytes=sub.to_string();
        let update=json!([key,seed,{"b":[],"a":true}]);
        let n=k::cli_reach_substitute(kind,bytes.as_bytes(),update.to_string().as_bytes(),&mut tmp,&mut tape,&mut dst).unwrap();
        if kind==1 && sub["shortcuts"].is_null(){
            assert_eq!(n,0,"sub {i} {bytes}"); rejected[2]+=1;
        }else{
            sub[if kind==1{"manifest"}else{"catalog"}]=update;
            assert!(n>0,"sub {i} {bytes}");
            assert_eq!(&dst[..n as usize],sub.to_string().as_bytes(),"sub {i} {bytes}");
        }
        counts[2]+=1;
        let mut path=key.into_bytes();
        if i%11==0 {path.push(0xff)}
        let n=k::cli_publish_journal(0,1,seed&7,&path,b"slot",&mut dst).unwrap();
        if let Ok(s)=std::str::from_utf8(&path){
            let slot=if seed&4==0{""}else{r#","slot":"slot""#};
            let want=format!("exact-publication-journal 1\n[{{\"path\":{},\"had_file\":{},\"replace\":{}{slot}}}]",json!(s),seed&1!=0,seed&2!=0);
            assert!(n>0); assert_eq!(&dst[..n as usize],want.as_bytes(),"journal {i} {s:?}");
        }else{assert_eq!(n,-2);rejected[3]+=1}
        counts[3]+=1;
        let owner=seed&4!=0;
        let rows=[0,4,0,4];
        let len=tag as usize%5;
        let index=(seed>>8)%7;
        let file=match (seed>>16)%7{
            0=>format!("owned-{index}"),1=>index.to_string(),2=>"journal.pending".into(),
            3=>"journal".into(),4=>"exact-publication.owner".into(),5=>"ready".into(),_=>format!("{index}{}",char::from(tag))
        };
        let known=(owner && file=="exact-publication.owner") || if len==0{owner && file=="journal.pending"}else{
            file=="ready" || file=="journal" || (0..len).any(|j|file==if rows[j]==4{format!("owned-{j}")}else{j.to_string()})
        };
        assert_eq!(k::cli_publish_owned(file.as_bytes(),owner,&rows[..len]).unwrap(),known,"owned {i} {file:?}");
        counts[4]+=1; rejected[4]+=usize::from(!known);
        // The derived type is extracted from the unmodified pin, only in
        // this oracle. Exercise map and tuple forms and typed rejections.
        let quoted=json!(format!("{}{}",seed,char::from(tag))).to_string();
        let body=format!(r#"{{"path":{quoted},"had_file":true,"replace":false}}"#);
        let mut input=match tag%16 {
            0=>format!(r#"[[{quoted},false,true]]"#),
            1=>format!(r#"[[{quoted},true,false,null],{body}]"#),
            2=>format!(r#"[{{"slot":{quoted},"replace":true,"had_file":true,"p\u0061th":"q"}}]"#),
            3=>format!(r#"[{{"path":"a","path":{quoted},"replace":true,"had_file":true}}]"#),
            4=>format!(r#"[{{"path":{quoted},"had_file":false}}]"#),
            5=>format!(r#"[[{quoted},false,true,5]]"#),
            6=>format!(r#"[{body},[]]"#),
            7=>format!(r#"[{body}]x"#),
            8=>format!(r#"[{{"ignored":{}null{},"path":{quoted},"had_file":false,"replace":true}}]"#,"[".repeat(135),"]".repeat(135)),
            9=>format!(r#"[[{quoted},true,false,null,true]]"#),
            10=>format!(r#"[{{"path":{quoted},"replace":1,"had_file":false}}]"#),
            11=>format!(r#"[[{quoted},true,true,""]]"#),
            12=>format!(r#"[[{quoted},true,true,"q"],{body}]"#),
            _=>format!("[\n {body} \n]")
        }.into_bytes();
        if i%23==0 {let len=input.len();input[seed as usize%len]=i as u8}
        let want=serde_json::from_reader::<_,Vec<Artifact>>(input.as_slice());
        let n=k::cli_publish_decode(&input,&mut tape,&mut dst,&mut tmp).unwrap();
        match want {
            Ok(rows)=>{
                assert_eq!(n as usize,5*rows.len(),"decode {i} {input:?}");
                for (r,a) in tape[..n as usize].chunks_exact(5).zip(rows){
                    let field=|j:usize|&dst[r[j] as usize..(r[j]+r[j+1]) as usize];
                    assert_eq!(r[0],a.had_file as u32 | (a.replace as u32)<<1 | (a.slot.is_some() as u32)<<2,"decode {i} {input:?}");
                    assert_eq!(field(1),a.path.as_os_str().as_encoded_bytes(),"decode {i} {input:?}");
                    if let Some(slot)=a.slot {assert_eq!(field(3),slot.as_bytes(),"decode {i} {input:?}")}
                }
            }
            Err(e)=>{assert_eq!(n,-2,"decode {i} {input:?}: {e}");rejected[5]+=1;}
        }
        counts[5]+=1;
        let path=match tag%5 {0=>"/a".into(),1=>"/a.b".into(),2=>"/a/b".into(),3=>format!("/a/{seed}"),_=>format!("/{}-{seed}",char::from(b'a'+tag%26))};
        let paths=["/a","/a/b","/a.b","/a0","/b"].map(std::path::Path::new);
        let want=match paths.binary_search(&std::path::Path::new(&path)){Ok(i)=>-1-i as i64,Err(i)=>1+i as i64};
        let got=k::cli_publish_lock_index(b"/a/a/b/a.b/a0/b",&[0,2,2,4,6,4,10,3,13,2],path.as_bytes()).unwrap();
        assert_eq!(got,want,"lock {i} {path:?}");
        counts[6]+=1; rejected[6]+=usize::from(got<0);
    }
    println!("generated {counts:?} refused_or_skipped {rejected:?}");
}
