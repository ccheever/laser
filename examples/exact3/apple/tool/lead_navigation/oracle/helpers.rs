//! Exercise original helper bodies and replay the tab input loop on a hostless engine.
#![allow(dead_code,unused_variables)]
use std::{fs,path::PathBuf};
use serde_json::{json,Value};
use exact_engine_api::*;
use exact_session_host::Record;
mod applier_helpers;
mod wake_pair;

// ORIGINAL MEASURE
// ORIGINAL LABEL

fn extract(source:&str,n:usize)->String {
    use applier_helpers::*;
    [extract_applier_animation_helpers,extract_applier_departing_methods,extract_scene_content][n](source)
}

fn helpers() {
    for (n,file) in ["Applier.swift","Applier.swift","App.swift"].into_iter().enumerate(){
        let s=fs::read_to_string(exact_apple_tool::root().join("apple/swift").join(file)).unwrap();
        let value=extract(&s,n);
        println!("{}",json!(["swift",n,file,s,value]));
    }
    for i in 0..64 {
        let mut r=json!({"walk":[
            {"labels":[{"text":"Model: hello","shown":i&1==0}],"clockWakes":11,"clockRevision":4,"quietWakeRevision":if i&8==0{4}else{3}},
            {"labels":[{"text":"Model: CANCEL","shown":i&2==0}],"clockWakes":if i&4==0{13}else{10},"clockRevision":if i&16==0{7}else{4}}
        ]});
        if i&32!=0 {
            let (state,key)=[(0,"clockWakes"),(1,"clockWakes"),(0,"quietWakeRevision"),(0,"clockRevision"),(1,"clockRevision")][i%5];
            r["walk"][state][key]=Value::Null;
        }
        let mut findings=Vec::new();
        wake_pair::check_wake_pair(&r,&mut findings);
        println!("{}",json!(["wake",r,findings]));
    }
}

fn texts(stream:&mut Vec<Value>,id:&str)->Value {send(stream,json!({"texts":id}))}
fn send(stream:&mut Vec<Value>,message:Value)->Value {
    stream.push(message);
    Value::Null
}

fn tab_inputs(){
    let mut stream=vec![];
    // ORIGINAL TAB LOOP
    let source=exact_apple_tool::root().join("apps/apple-tabs/app.contract");
    let plan=contract::compile_path(&source).unwrap().encode();
    let mut engine=exact_apple_session::core_engine(&plan,1,Box::new(Measure),
        Viewport{width:390.,height:844.,font:17.}).unwrap();
    let mut work=vec![];
    for message in &stream {
        match serde_json::from_value::<Record>(message.clone()).unwrap() {
            Record::Open(url)=>{engine.open(&url).unwrap();work.extend(engine.take_work());}
            Record::Press(id)=>{
                let Answered::Node(Some(node))=engine.sync(Question::Find{test_id:id}).unwrap() else{panic!()};
                assert_eq!(engine.post(Event::Press{node}),Verdict::Queued);
                assert_eq!(engine.run(),Verdict::Accepted);
            }
            Record::Back=>{
                assert_eq!(engine.post(Event::Back),Verdict::Queued);
                assert_eq!(engine.run(),Verdict::Accepted);
            }
            Record::Texts(id) if id=="root"=>{
                let Answered::Node(Some(node))=engine.sync(Question::Find{test_id:id}).unwrap() else{panic!()};
                let Answered::Texts(text)=engine.sync(Question::Text{node}).unwrap() else{panic!()};
                println!("{}",json!(["root",text]));
            }
            Record::Texts(_)|Record::Requests=>{}
            _=>unreachable!(),
        }
    }
    assert_eq!(work.len(),1);
    fn info<E:Engine>(_:&E,k:&E::Capability)->exact_engine_api::CapabilityInfo{E::info(k)}
    let capability=serde_json::to_value(info(&engine,&work[0].capability)).unwrap();
    println!("{}",json!(["observed",capability]));
    // ORIGINAL REPLY
    let Record::Reply{reply,..}=serde_json::from_value(stream[stream.len()-2].clone()).unwrap() else{panic!()};
    assert_eq!(engine.deliver(&work[0].capability,reply),Verdict::Accepted);
    let Answered::Node(Some(node))=engine.sync(Question::Find{test_id:"root".into()}).unwrap() else{panic!()};
    let Answered::Texts(texts)=engine.sync(Question::Text{node}).unwrap() else{panic!()};
    assert!(texts.iter().any(|s|s.contains("Canvas tote")));
    for msg in stream{println!("{}",json!(["tab",msg.to_string()]));}
}
fn main(){helpers();tab_inputs()}
