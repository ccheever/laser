fn holder(i:u64,v:u64) {
    let pid=v as u32;
    let process=format!("{}\t{}{v}\r\n",char::from_u32((v%0x110000) as u32).unwrap_or('\u{fffd}'),(i as u8) as char);
    let who=BuilderIdentity{pid,process:process.clone()};
    let encoded=serde_json::to_vec(&who).unwrap();
    assert_eq!(k_record(pid,&process).unwrap(),encoded,"{i} {who:?}");
    let quoted=serde_json::to_string(&process).unwrap();
    let mut raw=match i%24 {
        0=>format!("[{pid},{quoted}]"),
        1=>format!(r#"{{"extra":[{{"a":[]}}],"process":{quoted},"p\u0069d":{pid}}}"#),
        2=>format!(r#"{{"pid":{pid},"pid":2}}"#),
        3=>format!(r#"{{"process":{quoted}}}"#),
        4=>format!(r#"{{"pid":{pid}}}"#),
        5=>format!(r#"{{"pid":{},"process":"x"}}"#,v|1u64<<32),
        6=>format!(r#"{{"pid":-{}}}"#,pid.max(1)),
        7=>format!(r#"{{"process":{pid}}}"#),
        8=>format!(r#"{{"process":{quoted},"pid":0,"process":"x"}}"#),
        9=>format!("[{pid}]"),
        10=>format!("[{pid},{quoted},1]"),
        11=>format!(r#"{{"pid":null,"process":{quoted}}}"#),
        12=>format!(r#"{{"process":false,"pid":{pid}}}"#),
        13=>format!(r#"{{"pid":"{pid}"}}"#),
        14=>format!(r#"{{"process":{quoted},"pid":4294967295}}"#),
        15=>format!(r#"{{"process":{quoted},"pid":0}}"#),
        16=>format!(r#"{{"pid":{pid},"process":{{}}}}"#),
        17=>format!(r#"{{"ignored":{}null{},"pid":{pid},"process":{quoted}}}"#,"[".repeat((v%180)as usize),"]".repeat((v%180)as usize)),
        18=>format!(r#"{{"pid":1.0,"process":{quoted}}}"#),
        _=>String::from_utf8(encoded.clone()).unwrap(),
    }.into_bytes();
    if i==19 {raw=br#"{"x":[1,]}"#.to_vec()}
    if i%24==20 {raw.truncate(v as usize%raw.len())}
    if i%24==21 {raw.insert(raw.len()-2,v as u8)}
    if i%24==22 {raw.extend(b"\n!")}
    if i%24==23 {raw.splice(1..1,b"\"ignored\":\"\xff\",".iter().copied());}
    let want=serde_json::from_slice::<BuilderIdentity>(&raw).map_err(|e|e.to_string());
    let got=k_owner(&raw);
    assert_eq!(got,want,"holder seed 17 case {i} {raw:?}");
    if i<48 {
        let (tag,num,out)=match want {Ok(w)=>(0,w.pid,w.process.into_bytes()),Err(s)=>(1,0,s.into_bytes())};
        vector("holder",i,serde_json::json!([raw,tag,num,out]));
    }
}

mod inspection {
    use super::BuilderIdentity;
    use std::process::{Output,ExitStatus};
    use std::os::unix::process::ExitStatusExt;
    type Result<T>=std::result::Result<T,String>;
    thread_local!{static RESPONSE: std::cell::RefCell<Option<Output>>=const{std::cell::RefCell::new(None)};}
    struct Tool;
    fn tool_command(name:&str)->Tool{assert_eq!(name,"ps");Tool}
    impl Tool {
        fn args<const N:usize>(self,_:[&str;N])->Self{self}
        fn output(self)->std::io::Result<Output>{Ok(RESPONSE.with(|r|r.take().unwrap()))}
    }
    include!("inspect.rs");
    pub fn run(i:u64,v:u64) {
        let process=format!("Mon {v}");
        let state=["Z","S","Z+","R","R+","","S☂"][i as usize%7];
        let sep=[" ","\u{2003}","\r\n","\t",""][(v%5) as usize];
        let mut stdout=format!(" \t{state}{sep}{process} \r\n").into_bytes();
        if i%3==0 {stdout.push(v as u8);}
        let code=if i%11==0{1}else if i%13==0{2}else{0};
        let actual=super::k::at_prebuilt_running(code,&stdout,process.as_bytes()).unwrap();
        RESPONSE.with(|r|r.replace(Some(Output{status:ExitStatus::from_raw(code<<8),stdout:stdout.clone(),stderr:vec![]})));
        let answer=BuilderIdentity{pid:42,process}.still_running().map(|b|b as u32).unwrap_or(2);
        assert_eq!(actual,answer,"case {i} ps {stdout:?}");
    }
}
