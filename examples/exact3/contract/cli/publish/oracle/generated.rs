#[path = "cases/abi.rs"]
mod k;
use serde_json::{json, Value};
use std::collections::BTreeSet;
include!("cases/decisions.rs");

use contract::{BakeError,CompileError};
#[path="../src/surface.rs"] mod surface;
#[path="cases/plan_loan.rs"] mod plan_loan;
fn main() {
    let source=include_str!("../../corpus/surface.contract");
    let mut plans=[contract::compile(source).unwrap(),contract::compile(&source.replace("exactSurface","exactCanvasPerformance")).unwrap()];
    for p in &mut plans {p.resources.truncate(1);}
    let canvas=[plans[0].surfaces[0].name,plans[0].surfaces[1].name];
    let mut seed=0x291f27c5u32;
    let mut counts=[0usize; 11];
    let mut rejected=[0usize; 11];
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
        let mut path=key.clone().into_bytes();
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
        let path=match tag%10 {0=>"/a".into(),1=>"/a/b".into(),2=>"/a/../a".into(),3=>"/a/-b".into(),
            4=>"/a/..".into(),5=>"/a/..x".into(),6=>format!("/a/../{seed}"),7=>format!("/../{seed}"),
            8=>format!("/a/{seed}"),_=>format!("/{}-{seed}",char::from(b'a'+tag%26))};
        let mut paths=["/a","/a/b","/a.b","/a0","/b","/a/../a","/a/..x","/a/-b"].map(std::path::Path::new);
        paths.sort();
        let mut data=Vec::new();
        let mut rows=Vec::new();
        for p in paths {
            let bytes=p.as_os_str().as_encoded_bytes();
            rows.extend([data.len() as u32,bytes.len() as u32]);
            data.extend_from_slice(bytes);
        }
        let want=match paths.binary_search(&std::path::Path::new(&path)){Ok(i)=>-1-i as i64,Err(i)=>1+i as i64};
        let got=k::cli_publish_lock_index(&data,&rows,path.as_bytes()).unwrap();
        assert_eq!(got,want,"lock {i} {path:?}");
        counts[6]+=1; rejected[6]+=usize::from(got<0);
        // Compare the whole edited table and appended key, including
        // unchanged loans when an existing path is supplied.
        let offset=data.len() as u32;
        data.resize(data.len()+path.len(),0);
        let mut expected=data.clone();
        let mut ordered=rows.clone();
        rows.extend([0,0]);
        let inserted=k::cli_publish_lock_insert(&mut data,&mut rows,path.as_bytes()).unwrap();
        assert_eq!(inserted,want,"lock insert {i}");
        if want>0 {
            let slot=2*(want as usize-1);
            ordered.splice(slot..slot,[offset,path.len() as u32]);
            expected[offset as usize..].copy_from_slice(path.as_bytes());
        } else {ordered.extend([0,0]);}
        assert_eq!(data,expected,"lock bytes {i}");
        assert_eq!(rows,ordered,"lock order {i}");
        counts[9]+=1; rejected[9]+=usize::from(inserted<0);
        let names=["",key.as_str(),"é","é","read","Reader"];
        let target=match tag%8 {6=>"Read",7=>"absent",j=>names[j as usize]};
        let mut table=String::new();
        let ends=names.map(|v| {table.push_str(v);table.len() as u32});
        let expected=names.iter().position(|v| *v==target).map_or(0,|v|v as u32+1);
        let found=k::cli_reach_tool(table.as_bytes(),&ends,target.as_bytes()).unwrap();
        assert_eq!(found,expected,"tool lookup {i}");
        counts[10]+=1; rejected[10]+=usize::from(found==0);
        let p=&mut plans[usize::from(seed&4!=0)];
        let ty=p.resources[0].ty.0 as usize;
        p.resources[0].args.len=if tag%7==0{0}else{1};
        p.resources[0].args.start=(seed>>12)%3;
        p.types[ty].kind=if tag%9==0{exact_plan::TypeKind::Number}else{exact_plan::TypeKind::Record};
        p.types[ty].fields.len=(seed>>9)&1;
        p.surfaces[0].name=canvas[usize::from(seed&8!=0)];
        p.surfaces[1].name=canvas[usize::from(seed&16!=0)];
        let loan=plan_loan::surface_loan(p);
        let n=k::cli_surface_plan(&loan,&mut tmp,&mut dst).unwrap();
        match surface::shape(p){
            Ok(())=>assert_eq!(n,0,"plan {i} {seed} {loan:?}"),
            Err(BakeError::Lint{message,..})=>{
                assert!(n>0,"plan {i} {seed} {loan:?}");
                assert_eq!(&dst[..n as usize],message.as_bytes(),"plan {i} {seed} {loan:?}");
                rejected[7]+=1;
            }
            e=>panic!("plan {i} {seed} {e:?}")
        }
        counts[7]+=1;

        let extensions=[seed&3,(seed>>6)&3,(seed>>8)&3];
        let declared=tag%13!=0;
        let current=if tag%17==0{"other"}else{""};
        let nav=seed&256!=0;
        let mut manifest=json!({"unrelated":[true,{"shortcuts":["ignore"]}]});
        if seed&8!=0 {manifest["shortcuts"]=match tag%3 {0=>json!([]),1=>json!(true),_=>json!([seed,path])}}
        if seed&16!=0 {manifest["purchases"]=json!({"catalog":if tag%5==0{Value::Null}else{json!(path)}})}
        if seed&32!=0 {manifest["intents"]=json!({})}
        let doc=manifest.to_string();
        let mut steps=vec![];
        let mut state=[0;4];
        for _ in 0..18 {
            let op=k::cli_reach_next(&mut state,declared,current.as_bytes(),b"id",doc.as_bytes(),nav,&extensions).unwrap();
            if op==5 {assert_eq!(&doc[state[2] as usize..state[3] as usize],manifest["shortcuts"].to_string(),"manifest {i} {doc}")}
            if op==6 {assert!(doc[state[2] as usize..].starts_with(&json!(path).to_string()),"manifest {i} {doc}")}
            steps.push((op,if op==5 || op==7{state[1]}else{0}));
            if op==0 || op>=9 {break}
        }
        let want=manifest_steps(&manifest,declared,current,nav,&extensions);
        assert_eq!(steps,want,"manifest {i} {doc} {extensions:?} {declared} {current} {nav}");
        counts[8]+=1;rejected[8]+=usize::from(steps.last().unwrap().0>=10);
    }
    println!("generated {counts:?} refused_or_skipped {rejected:?}");
}

// Expected effect order on Value observations. All requested host calls succeed.
fn manifest_steps(doc:&Value,declared:bool,current:&str,nav:bool,extensions:&[u32])->Vec<(u32,u32)>{
    if !declared{return vec![(2,0),(0,0)]}
    if !current.is_empty() && current!="id" {return vec![(1,0),(10,0)]}
    let mut steps=vec![(1,0),(3,0),(4,0)];
    let shortcuts=doc.get("shortcuts").and_then(Value::as_array).is_some_and(|a|!a.is_empty());
    if !nav && (shortcuts || extensions.contains(&1)){steps.push((11,0));return steps}
    if !nav && extensions.contains(&2){steps.push((12,0));return steps}
    let modules=|kind,op|extensions.iter().enumerate().filter_map(move |(i,&ext)|(ext==kind).then_some((op,1+i as u32)));
    if shortcuts{steps.extend(modules(1,5))}
    if let Some(at)=doc.pointer("/purchases/catalog"){
        if !at.is_string(){steps.push((13,0));return steps}
        steps.push((6,0));steps.extend(modules(3,7))
    }
    if doc.get("intents").is_some(){steps.push((8,0))}
    steps.push((9,0));
    steps
}
