#[cfg(test)]
mod ses_origin_oracle {
    use super::*;
    use std::fmt::Write;
    use std::os::unix::ffi::OsStrExt;

    #[test]
    fn vectors() {
        let mut output=String::new();
        let dir=tempfile::tempdir().unwrap();
        let app=dir.path();
        let name="notes";
        let id="dev.exact.notes";
        let path=Path::new("/path/π");
        use exact_partition_writer::Refused as R;
        for (tag, why, detail) in [
            (0,Why::Envelope("empty".into()),"empty"),
            (1,Why::NoAppId,""),
            (2,Why::Catalog("bad".into()),"bad"),
            (3,Why::Engine("engine".into()),"engine"),
            (4,Why::AccountDirectory,""),
            (5,Why::AccountSource("reset".into()),"reset"),
            (7,Why::Descriptor,""),
            (8,Why::OtherApp{app:"dev.exact.other".into(),name:"kept".into()},"dev.exact.other"),
            (9,Why::Relative,""),
            (10,Why::AccountKey,""),
            (11,Why::Silent,""),
            (13,Why::Store(R::Store(ByteRefusal::DifferentStoreKind{found:exact_store_api::StoreKind::Sqlite})),"a SQLite store"),
            (13,Why::Store(R::Store(ByteRefusal::DifferentStoreKind{found:exact_store_api::StoreKind::NumberedFiles})),"numbered files of format 1"),
            (14,Why::Store(R::Store(ByteRefusal::DifferentPartition)),""),
            (15,Why::Store(R::Store(ByteRefusal::Busy)),""),
        ] {
            for generated in [false,true] {
                if generated && tag!=8{continue}
                if generated {
                    std::fs::create_dir(app.join(".shells")).unwrap();
                    std::fs::write(app.join(".shells/app.json"),"{}").unwrap();
                }
                let r=StartRefused{name:name.into(),path:path.into(),why:why.clone()};
                let text=rendered(app,id,r).replace(app.to_str().unwrap(),"/app");
                writeln!(output,"message\t{tag}\t{generated}\t{detail}\t{text}").unwrap();
            }
        }
        for s in ["/","/x","/a/.//b/","//./.x/../c","/π//a/./.","/..","/./././","///nested/dir/../.."] {
            let path=Path::new(s).components().collect::<PathBuf>();
            writeln!(output,"path\t{s}\t{}\t{}",path.display(),path.parent().map_or(0,|p|p.as_os_str().as_bytes().len())).unwrap();
        }
        use exact_session_host::{Record,StyleChange};
        use exact_studio::api::Op as Board;
        let host=|r|Op::Host{host:String::new(),record:serde_json::to_value(r).unwrap()};
        for (tag,child,op) in [
            (5,4,Op::Studio{op:Board::Edit{token:String::new(),value:String::new()},bounds:None}),
            (5,6,Op::Studio{op:Board::Read,bounds:None}),
            (8,4,Op::Sync(Question::SetToken{name:String::new(),value:String::new()})),
            (8,0,Op::Sync(Question::Find{test_id:String::new()})),
            (31,0,Op::Wait{until:api::Until::Presented(None),within_ms:1,host:None}),
            (32,0,Op::Reopen(String::new())),
            (33,0,Op::Style{test_id:String::new(),property:String::new()}),
            (34,0,Op::SetStyle{test_id:String::new(),property:String::new(),value:StyleChange::Remove}),
            (35,0,Op::EditStyle{host:None,test_id:None,property:String::new(),value:StyleChange::Remove,expect:None}),
            (36,0,Op::EditToken{name:String::new(),value:String::new()}),
            (37,0,Op::EditHostToken{host:String::new(),name:String::new(),value:String::new(),range:None}),
            (38,0,Op::UndoHost{host:String::new(),expect:None}),
            (39,20,host(Record::SetToken{name:String::new(),value:String::new(),range:None})),
            (39,21,host(Record::SetStyle{test_id:String::new(),property:String::new(),value:StyleChange::Remove})),
            (39,26,host(Record::Close)),
            (39,u32::MAX,Op::Host{host:String::new(),record:serde_json::Value::Null}),
            (40,0,Op::ReopenHost{host:String::new(),checkpoint:String::new()}),
            (41,0,Op::Close),
        ] {
            writeln!(output,"admit\t{tag}\t{child}\t{}",!writes(&op)).unwrap();
        }
        for (value,_) in [
            (serde_json::json!({"set_token":["n","v"]}),20),
            (serde_json::json!({"set_token":["n","v",null]}),20),
            (serde_json::json!({"set_token":["n","v",["0:1",null]]}),20),
            (serde_json::json!({"set_token":{"name":"n","value":"v","range":{"bounds":"x"}}}),20),
            (serde_json::json!({"set_token":{"name":"n","value":"v","range":null}}),20),
            (serde_json::json!({"set_style":["n","v","x"]}),21),
            (serde_json::json!({"set_style":["n","v",null]}),21),
            (serde_json::json!({"set_style":["n","v",0]}),u32::MAX),
            (serde_json::json!({"set_token":["n","v",["x"]]}),u32::MAX),
            (serde_json::json!({"set_token":{"name":"n","value":1}}),u32::MAX),
            (serde_json::json!({"set_token":{"name":"n","value":"v","range":["b",null]}}),20),
            (serde_json::json!({"set_token":{"name":"n","value":"v","range":["b"]}}),u32::MAX),
            (serde_json::json!({"set_style":{"test_id":"a","property":"v","value":"x"}}),21),
            (serde_json::json!({"set_style":{"test_id":"a","property":"v","value":null}}),21),
            (serde_json::json!({"set_token":{"name":"n","value":"v"},"extra":{}}),u32::MAX),
        ] {
            let text=value.to_string();
            let op=Op::Host{host:String::new(),record:value};
            writeln!(output,"host\t{text}\t{}",!writes(&op)).unwrap();
        }
        let fixture=Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/origin-notes/app.json");
        let manifest=std::fs::read_to_string(fixture).unwrap();
        let mut cases=vec![manifest.clone(),manifest.replace(id,"dev.exact.a"),manifest.replace(id,"dev.exact.b")];
        cases.extend([r#"{"name":"Notes"}"#,r#"{"app":{"id":"a","id":"b"}}"#,r#"{"app":{"id":""}}"#,
            r#"{"app":{"id":"a"},"app":null}"#,r#"{"app":{"id":1}}"#,r#"{"app":{"id":{"id":"b"}}}"#,
            r#"{"a\u0070p":{"\u0069d":"😺\n\u0000"}}"#,r#"{"app":[{"id":"a"}]}"#,r#"{"app":{"id":"a"},"foo":{"id":"x"}}"#,
            r#"{"app":{"id":"a"}} true"#,r#"{"app":{"id":"a"}"#,"[]","", "null"].map(str::to_owned));
        for s in cases {
            let r=serde_json::from_str::<serde_json::Value>(&s);
            let value=r.as_ref().ok().and_then(|v|v.pointer("/app/id")).and_then(|v|v.as_str()).unwrap_or("");
            writeln!(output,"json\t{}\t{}\t{}",r.is_ok(),serde_json::to_string(&s).unwrap(),serde_json::to_string(value).unwrap()).unwrap();
        }
        writeln!(output,"fixed\t{NO_REMAKE}").unwrap();
        std::fs::write(std::env::var("SES_VECTOR_PATH").unwrap(),output).unwrap();
    }
}
