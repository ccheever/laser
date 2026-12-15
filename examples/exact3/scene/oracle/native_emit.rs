use serde_json::{Value,json};
use std::{io::Write,env,fmt::Write as _};
include!(concat!(env!("TMPDIR"),"/native_emitter.rs"));
include!("adapter/native.rs");

fn main(){
    let table:Value=serde_json::from_slice(&std::fs::read(concat!(env!("RUST_TREE"),"/scene/tables/scene.json")).unwrap()).unwrap();
    let mut f=std::fs::File::create("ui.bin").unwrap();
    for variant in 0..6 {
        let mut t=table.clone();
        let fields=variant==2;
        if fields {env::set_var("CARGO_CFG_EXACT_CANVAS_FIELD_EVENTS","1")}
        else {env::remove_var("CARGO_CFG_EXACT_CANVAS_FIELD_EVENTS")}
        if variant==1 || fields {
            t["tables"]=json!([]);
            t["native_events"]=json!([["one",1],["start-thing",0],["stop_thing",5]]);
            t["native_field_events"]=json!([["text",2]]);
            t["native_commands"]=json!({"go":32});
            t["field_traits"]["content"]=json!([["nil", "nil"],["one two","item","14.5"]]);
        }
        if variant==3 {
            t["native_commands"]=Value::Null;
            t["native_events"]=Value::Null;
            t["field_traits"]=json!({});
        }
        if variant>=4 {
            t["tables"]=json!([]);
            t["native_events"]=json!([]);
            t["native_commands"]=json!({"a\"b\\c":7});
            t["field_traits"]=json!({"keyboard":[["a\"q","default"]]});
            if variant==5 {
                t["native_commands"]=json!({"a\"b\\c":1,"tab\there":2,"line\nbreak":3,"soft\u{ad}hyphen":4,"é":5,"'\0\r\u{7f}\u{301}\u{200d}":6});
            }
        }
        let (mut rust,mut swift)=(String::new(),String::new());
        native_build::generate(&t,&mut rust,&mut swift);
        for b in [native_packet(&t,fields),rust.into_bytes(),swift.into_bytes()]{
            f.write_all(&(b.len() as u32).to_le_bytes()).unwrap();
            f.write_all(&b).unwrap();
        }
    }
}
