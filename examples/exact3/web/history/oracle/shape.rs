impl Settings {
    fn history_expected(raw:&Value,app:&str)->Vec<u8>{
        fn text(out:&mut Vec<u8>,s:&str){
            out.extend((s.len() as u32).to_le_bytes());out.extend(s.bytes());
        }
        let mut out=vec![0];
        match serde_json::from_value::<Settings>(raw.clone()){
            Err(e)=>{out[0]=1;out.extend(format!("web_settings: {e}").bytes())}
            Ok(v)=>{
                out.extend(v.version.get().to_le_bytes());
                text(&mut out,if raw.get("namespace").is_none(){app}else{&v.namespace});
                out.extend((v.slots.len() as u32).to_le_bytes());
                for (k,s) in &v.slots{
                    text(&mut out,k);
                    out.extend((s.from.len() as u32).to_le_bytes());
                    for l in &s.from{
                        text(&mut out,&l.key);
                        out.extend((l.path.len() as u32).to_le_bytes());
                        for p in &l.path{text(&mut out,p);}
                    }
                }
            }
        }
        out
    }
    pub(crate) fn sample_shape(){
        use serde_json::json;
        let mut cases=vec![json!({}),json!({"slots":{}}),json!({"version":12}),json!({"version":0}),
            json!({"z":0}),json!(["x",2,{}]),json!([]),json!(["x"]),json!(["x",4]),json!(["x",4,{},1]),
            json!({"version":4294967295u64,"slots":{"a":{},"b":{"from":[["🕊",[""]],{"key":"aa"}]}}}),
            json!({"namespace":"π","version":1,"slots":{"z":[[]]}})];
        for item in [json!(null),json!("\0\x01\x08\t\n\u{301}λ\u{200d}"),json!(1.0),json!(1e-12),json!(1e30),json!(true),json!(-1),json!(0),json!(1),json!(4294967296u64),json!(0.25),json!("hi\"\n"),
            json!({}),json!([]),json!(["x",[],1]),json!({"extra":1}),json!({"path":[]}),json!({"key":0}),
            json!({"key":"x","path":true}),json!({"key":"x","path":[false]}),
            // A digit string, a zero digit, ten digits past u32 and two Slot fields.
            json!("7"),json!(10),json!(42949672950u64),json!(u64::MAX),json!([[],[]]),json!("\r\\")]{
            cases.extend([item.clone(),json!({"namespace":item,"version":1,"slots":{}}),json!({"version":item,"slots":{}}),
                json!({"version":1,"slots":item}),json!({"version":1,"slots":{"x":item}}),
                json!({"version":1,"slots":{"x":{"from":item}}}),json!({"version":1,"slots":{"z":{"from":[item]}}})]);
        }
        for raw in cases {
            history_shape(&raw,"app").record("settings_shape",&Self::history_expected(&raw,"app"));
        }
    }
}
