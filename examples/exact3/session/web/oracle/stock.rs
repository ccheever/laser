extern crate exact_session_web;
use serde_json::json;
include!("lookup.rs");
include!("pipe.rs");
include!("undo_cases.rs");
include!("restore_cases.rs");

fn main() {
    let dir = std::env::temp_dir().join(format!("lookup-{}", std::process::id()));
    for key in [json!("aF".repeat(32)),json!("f".repeat(63)),json!(null)] {
        println!("{}",json!(["adapter_key",key,build::key(&key)]));
    }
    restored_values();
    command_rows();
    shifts();
    for kind in ["closed","revisions"] {
        let value=json!({"at":{"applied":1,"presented":1},"result":{"Ok":kind}});
        let typed:Answer=serde_json::from_value(value).unwrap();
        println!("{}",json!(["typed",kind,typed]));
    }
    lookups(&dir);
    drive(&dir);
    std::fs::remove_dir_all(dir).unwrap();
}
fn command_rows() {
    // Additional cases exercise the original API's framing and serde escapes.
    for message in [
        json!({"position":"selection"}),
        json!({"edit_decision":{"id":9007199254740991u64,"accept":false}}),
        json!({"error":"é\n\"\\\u{1}\t\r🙂"}),
        json!({"reload_edit":{"baseline":true,"slot":"reopen-a","source_revision":"abc","url":"/x?name=\"b\""}}),
        json!({"reload_edit":{"baseline":false,"slot":"accepted-a","url":""}}),
        json!({"reload_edit":{"baseline":true,"slot":"reopen-b","source_revision":"def"}}),
    ] {
        let mut line=Vec::new();
        exact_session::api::send(&mut line,&message).unwrap();
        println!("{}",json!(["command",message,String::from_utf8(line).unwrap()]));
    }
}

fn shifts() {
    use exact_session_host::selection::{Identity,Place};
    let file="app.contract";
    for (before,after,start,end) in [
        ("abxyzcd","abcd",2,5), ("abcd","abxyzcd",2,2), ("aéb","a🌳b",1,3),
        ("abc","axc",1,2),
    ] {
        let shift=Shift::new(file,before,after,[start,end]);
        for reverse in [false,true] {
            let rev=|s:&str|exact_session_host::revision_of(&[],s.as_bytes());
            let source=if reverse {after} else {before};
            let last=source.len() as u32;
            for (name,at,to,fresh) in [(file,0,1,true),(file,start,end,true),(file,last-1,last,true),
                ("alt.contract",0,last,true),(file,0,last,false),(file,0,last,true)] {
                let revision=if fresh {rev(source)} else {"ffffffffffffffff".to_string()};
                let mut id=Identity{place:Place{file:name.into(),start:at,end:to},
                    revision:revision.clone(),keys:vec![],use_id:None,anchor:None,call:None,enclosing:None};
                let ok=if reverse {shift.revert(&mut id)} else {shift.apply(&mut id)}.is_ok();
                println!("{}",json!(["shift",before,after,start,end,reverse,name,at,to,revision,
                    rev(before),rev(after),ok,id.place.start,id.place.end,id.revision]));
            }
        }
    }
}
