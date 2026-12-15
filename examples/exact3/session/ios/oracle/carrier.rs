pub fn capture() {
    for (i,text) in [r#"{"error":"busy"}"#,r#"{"error":"no","at":null}"#,
        r#"{"at":{"applied":0,"presented":0},"error":"bad"}"#,r#"{"error":"x","extra":1}"#,
        r#"{"error":"x","seq":1}"#,r#"{"error":1}"#,r#"{}"#,r#"{"error":"a","error":"b"}"#,
        r#"{"error":"foo"} trailing"#,r#"{"err\u006fr":"y"}"#,r#"{"seq":1,"at":{"applied":1,"presented":1},"appCalls":{"released":[],"cancelled":[],"verdict":null,"work":{"keys":0,"turns":0,"ticket_visits":0},"inspection":null}}"#].iter().enumerate() {
        let code=match decode_call_response("inspect",text.as_bytes()) {
            Ok(CallResponse::Batch{..})=>1,Ok(CallResponse::Rejected{..})=>2,Err(_)=>0
        };
        println!("pub fn test_ios_response_{i}() -> bool:\n\tfacets fuel\n\tvar spans: FixedArray[u32,8]=fixed_new()");
        println!("\treturn ios_response(s: b\"{}\", edit spans: spans.as_mut_slice())=={code}",crate::literal(text.as_bytes()));
    }
}
