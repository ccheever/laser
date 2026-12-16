// Include unaltered private methods in the example so the oracle can
// construct channels and inventory without booting a real simulator.
use exact_apple_tool::{Failure, Result};
use serde_json::{Value, json};
use std::{process::{Child, Command}, sync::mpsc::{channel,Receiver}, time::Instant};
include!("private.inc");

pub fn run() {
    fixtures::run();
    let pin=exact_apple_tool::simulator::pin();
    let p=SimulatorPin {runtime:pin.runtime,device_type:pin.device_type};
    let raw=json!({"devices":{(pin.runtime):[
        {"udid":"phone","state":"Booted","deviceTypeIdentifier":pin.device_type},
        {"udid":"tablet","state":"Booted","deviceTypeIdentifier":"com.apple.CoreSimulator.SimDeviceType.iPad-Pro-13-inch-M5"},
        {"udid":"off","state":"Shutdown","deviceTypeIdentifier":pin.device_type}
    ]}});
    for id in ["phone","tablet","off","absent"] {
        let result=p.validate_booted(&raw,id);
        println!("{}",json!(["booted",raw.to_string(),p.runtime,p.device_type,id,result.is_err() as u32,result.err().map(|e|e.to_string()).unwrap_or_default()]));
    }
    for text in [
        r#"{"subsystem":"org.exact.launch","eventMessage":"["}"#,
        "noise","null","{}",r#"{"eventMessage":"Exact refuse"}"#,r#"{"eventMessage":"Exact refused"}"#,r#"{"eventMessage":"no matching message"}"#,
        r#"{"eventMessage":"Exact refused alertItem"}"#,
        r#"{"eventMessage":"system alertItem"}"#,
        r#"{"subsystem":"org.exact.skeleton","eventMessage":"{\"event\":\"handled\"}","processID":42}"#,
        r#"{"subsystem":"org.exact.launch","eventMessage":"null","processID":-4}"#,
        r#"{"subsystem":"org.exact.launch","eventMessage":"true","processID":4294967297}"#,
        r#"{"subsystem":"org.exact.launch","eventMessage":"false","processID":9223372036854775806}"#,
        r#"{"subsystem":"org.exact.launch","eventMessage":"false","processID":9223372036854775807}"#,
        r#"{"subsystem":"org.exact.launch","eventMessage":"false","processID":9223372036854775808}"#,
        r#"{"subsystem":"org.exact.launch","eventMessage":"[1,]"}"#,
        r#"{"subsystem":"org.exact.launch","eventMessage":"Exact refused"}"#,
        r#"{"subsystem":"org.exact.launch"}"#,
    ] {
        let (send,lines)=channel();
        send.send(text.to_owned()).unwrap();
        drop(send);
        let child=Command::new("true").spawn().unwrap();
        let events=Events{child,lines};
        let (tag,pid,message)=match events.next(Instant::now(),"resize") {
            Ok(Seen::App(v,pid))=>(0,pid,v.to_string()),
            Ok(Seen::Refusal(s))=>(1,0,s),
            Ok(Seen::SystemAlert(s))=>(2,0,s),
            Err(e)=>(4,0,e.to_string()),
        };
        println!("{}",json!(["event",text,tag,pid,message]));
    }
    for text in ["-1","0","foo: 123","a:b: 42","-2147483648","2147483647","2147483648","-2147483649","bad",":1\nnoise"] {
        println!("{}",json!(["start",text,parse_answer(text).ok()]));
    }
}

mod fixtures {
    use serde_json::{Value,json};
    use std::collections::BTreeSet;
    type Check=Result<(),String>;
    fn check(ok:bool,message:&str)->Check {
        if ok {Ok(())} else {Err(message.into())}
    }
    include!("fixture.inc");
    fn compare(record:&Value,expected:&[Value])->Check {
        let row=&record["notes"][0];
        let result=compare_mode(record,expected,true);
        assert_eq!(result,shown_presses(row));
        println!("{}",json!(["press",row.to_string(),result.clone().err().unwrap_or_default()]));
        result
    }
    fn qualify_with(cases:&[Value],rows:&[Value],awaited:&[Value])->Vec<String> {
        let errors=original_qualify(cases,rows,awaited);
        let input=json!({"cases":cases,"rows":rows,"awaited":awaited});
        let text=errors.iter().map(|x|format!("{x}\n")).collect::<String>();
        println!("{}",json!(["qualify",input.to_string(),text]));
        errors
    }
    pub fn run() {
        expected_failure_cannot_hide_an_unrelated_failure_or_missing_case();
        shown_press_seed_fails_only_the_identity_check();
        let receipt=json!({"node":7,"revision":9,"generation":3});
        let shown=json!({"revision":9,"generation":3,"input":{"Press":{"node":7}}});
        let turn=|s:Value| json!({"cause":{"Event":{"Shown":s}}});
        let emit=|row:Value| println!("{}",json!(["press",row.to_string(),shown_presses(&row).err().unwrap_or_default()]));
        let empty=json!({"generation":3,"revision":9,"input":{"Press":{}}});
        for (want,got) in [
            (json!({"node":7,"revision":9,"generation":3,"extra":1}),shown.clone()),
            (json!({"node":null,"revision":9,"generation":3}),empty.clone()),
            (json!({"revision":9,"generation":3}),empty),
            (json!({"node":7,"revision":null,"generation":3}),json!({"generation":3,"input":{"Press":{"node":7}}})),
            (json!({"node":7,"revision":9,"generation":3.0}),shown.clone()),
            (json!({"node":false,"revision":9,"generation":3}),
             json!({"generation":3,"hint":42,"input":{"Press":{"node":false}},"revision":9})),
            (json!({"node":[-0.0,{"b":2,"a":1}],"revision":9,"generation":3}),
             json!({"revision":9,"generation":3,"input":{"Press":{"node":[0.0,{"a":1,"b":2}]}}})),
        ] { emit(json!({"presses":[want],"turns":[turn(got)]})); }
        for generation in [json!(-1),json!(3.0),json!(u64::MAX),json!(null)] {
            let mut want=receipt.clone();
            let mut got=shown.clone();
            want["generation"]=generation.clone();
            got["generation"]=generation;
            emit(json!({"presses":[want],"turns":[turn(got)]}));
        }
        emit(json!({"presses":true,"turns":[]}));
        emit(json!({"presses":false,"turns":[turn(shown)]}));
        emit(json!({"turns":{}}));
        let a=json!({"name":"a"});
        let b=json!({"name":"b"});
        qualify_with(&[b.clone(),a.clone()],&[],&[]);
        qualify_with(&[b.clone(),a.clone(),b.clone()],&[],&[]);
        qualify_with(&[json!({"name":""})],&[json!({}),json!({"name":42})],&[]);
        let awaited=json!({"case":"a","step":null,"diagnostic":"x0x1ae:0x0xF!"});
        for bad in [a.clone(),json!({"name":"a","failures":{}}),json!({"name":"a","failures":false})] {
            qualify_with(&[a.clone()],&[bad],&[awaited.clone()]);
        }
        for text in [json!("x0xBC:0x0x42!"),json!("x0xBC:0x0x42?"),json!(null),json!(4)] {
            let error=json!({"diagnostic":text});
            qualify_with(&[a.clone()],&[json!({"name":"a","failures":[error]})],&[awaited.clone()]);
        }
        qualify_with(&[a.clone()],&[json!({"name":"a","failures":[{"diagnostic":"a0x1"}]})],
                     &[json!({"case":"a","diagnostic":"a0xFF"})]);
        qualify_with(&[a],&[json!({"name":"a","failures":[{}]})],&[json!({"case":"a"})]);
        for input in [
            json!({"cases":[{}],"rows":[],"awaited":[]}),
            json!({"cases":[{"name":"a"}],"rows":[{"name":"a","failures":[{"diagnostic":"value"}]}],"awaited":[{"case":"a"}]}),
        ] {
            let outcome=std::panic::catch_unwind(|| original_qualify(
                input["cases"].as_array().unwrap(),input["rows"].as_array().unwrap(),input["awaited"].as_array().unwrap()));
            assert!(outcome.is_err());
            println!("{}",json!(["qualify_panic",input.to_string()]));
        }
    }
}
