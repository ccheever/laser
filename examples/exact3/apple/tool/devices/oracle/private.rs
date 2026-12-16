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
        "noise","null","{}",r#"{"eventMessage":"no matching message"}"#,
        r#"{"eventMessage":"Exact refused alertItem"}"#,
        r#"{"eventMessage":"system alertItem"}"#,
        r#"{"subsystem":"org.exact.skeleton","eventMessage":"{\"event\":\"handled\"}","processID":42}"#,
        r#"{"subsystem":"org.exact.launch","eventMessage":"null","processID":-4}"#,
        r#"{"subsystem":"org.exact.launch","eventMessage":"true","processID":4294967297}"#,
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
    }
}
