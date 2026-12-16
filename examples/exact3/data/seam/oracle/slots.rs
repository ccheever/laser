// Hold a callable across host replacement, table publication and removal.
use exact_data_seam::{Native, SyncAnswers};
use std::sync::Arc;
use std::fmt::Write;

fn bytes(text: &[u8]) -> String {
    let mut s=String::from("b\"");
    for c in text { write!(s,"\\x{c:02x}").unwrap(); }
    s+"\""
}

fn main() {
    let native=Native::default();
    assert!(!native.synced() && native.hosted_call().is_none());
    native.host_call(Some(Arc::new(|_|Ok(b"old".to_vec()))));
    let old=native.hosted_call().unwrap();
    let other=native.clone();
    other.host_call(Some(Arc::new(|_|Ok(b"new".to_vec()))));
    let next=other.hosted_call().unwrap();
    other.host_call(None);
    assert!(native.hosted_call().is_none());
    let rows:SyncAnswers=[
        ("a.a",Some(vec![0,255])),("a.a#1",Some(vec![])),
        ("a.ab",None),("a.b",Some(b"b".to_vec())),("z.z",Some(b"last".to_vec())),
    ].into_iter().map(|(key,v)|(key.into(),v)).collect();
    let mut line=0;
    for stage in 0..3 {
        if stage==1 { other.sync(rows.clone()); }
        if stage==2 { native.sync(Default::default()); }
        assert_eq!(native.synced(),stage!=0);
        for (key,body) in [
            ("","{}"),("a.a",r#"{"extension":"a","sync":"a"}"#),
            ("a.a#1",r#"{"extension":"a","sync":"a","owner":"1"}"#),
            ("a.ab",r#"{"extension":"a","sync":"ab"}"#),
            ("a.b",r#"{"extension":"a","sync":"b"}"#),
            ("z.z",r#"{"extension":"z","sync":"z"}"#),
            (".",r#"{"extension":"","sync":""}"#),
            ("a.abc",r#"{"extension":"a","sync":"abc"}"#),
            ("a.",r#"{"extension":"a","sync":""}"#),
            ("z.zz",r#"{"extension":"z","sync":"zz"}"#)
        ] {
            let new_call=line%2==0;
            let value=if new_call { next(body.as_bytes()) } else { old(body.as_bytes()) }.unwrap();
            let action=match value.as_slice() {
                b"old"|b"new"=>1,
                br#"{"error":"NotSupportedError"}"#=>2,
                _=>3,
            };
            println!("stage: {stage},new_call: {new_call},key: {},action: {action},expected: {}",bytes(key.as_bytes()),bytes(&value));
            line+=1;
        }
    }
}
