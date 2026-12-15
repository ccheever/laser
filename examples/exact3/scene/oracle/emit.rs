use serde_json::{Value,json};
use std::io::Write;
include!(concat!(env!("TMPDIR"),"/emitter.rs"));
fn word(b:&mut Vec<u8>,n:usize){b.extend((n as u32).to_le_bytes())}
fn text(b:&mut Vec<u8>,s:&str){word(b,s.len());b.extend(s.as_bytes())}
fn main(){
    if let Some(ty)=std::env::args().nth(1){
        let header=json!({"name":"Header","fields":[["session",ty]]});
        codegen_layout::records([&header],false);
        panic!("unknown type was accepted");
    }
    let mut dst=std::fs::File::create("emit.bin").unwrap();
    let mut rows=vec![
        json!({"name":"Header","fields":[["kind","u32"],["value","u64"],["end","f32"]]}),
        json!({"name":"Nested","fields":[["data","Header",{"repeat":2}],["title","str"]],"native_fields":[["rows","list"],["pad","u32"]]}),
        json!({"name":"Empty","fields":[]}),
        json!({"name":"Wide","fields":[["role","ColourRole"],["words","i64",{"repeat":32}],["x","u32"],["y","u64"]]}),
    ];
    let table:Value=serde_json::from_slice(&std::fs::read(concat!(env!("RUST_TREE"),"/scene/tables/scene.json")).unwrap()).unwrap();
    rows.extend(table["records"].as_array().unwrap().iter().filter(|r|list(&r["fields"]).iter().all(|f|
        matches!(s(&f[1]),"str"|"list"|"u32"|"u64"|"i64"|"ColourRole"|"f32"))).take(4).cloned());
    for native in [true,false] {
        let layouts=codegen_layout::records(&rows,native);
        let mut b=vec![];
        for (i,row) in layouts.iter().enumerate(){
            let mut input=vec![];
            let mut rust=String::new();
            let constant=if native{"NATIVE"}else{"CORE"};
            let module=if native{"crate"}else{"super"};
            text(&mut input,constant);text(&mut input,module);text(&mut input,row.name);
            word(&mut input,row.fields.len());
            for field in &row.fields {
                text(&mut input,&field.name);text(&mut input,field.ty);word(&mut input,field.count);
                let kind=match field.ty{"u32"|"f32"|"ColourRole"=>0,"u64"|"i64"=>1,_=>2+layouts[..i].iter().position(|v|v.name==field.ty).unwrap()};
                word(&mut input,kind)
            }
            row.rust(&mut rust);
            codegen_layout::rust_catalogue(&mut rust,constant,module,[&rows[i]],native);
            word(&mut b,input.len());b.extend(input);text(&mut b,&rust);
        }
        dst.write_all(&b).unwrap();
    }

    // Capture the stock panic text for the pointer-width mutants used
    // by kotlin_layout/review.rs. Tag these records before the input span.
    for ty in ["usize","*const u8"] {
        let refusal=std::process::Command::new(std::env::current_exe().unwrap())
            .arg(ty).env("RUST_BACKTRACE","0").output().unwrap();
        assert!(!refusal.status.success());
        let error=String::from_utf8(refusal.stderr).unwrap();
        let reason=error.lines().find(|line|line.starts_with("Header.session: ")).unwrap();
        let mut input=vec![];
        for name in ["ROWS","crate","Header"] {text(&mut input,name)}
        word(&mut input,1);text(&mut input,"session");text(&mut input,ty);
        word(&mut input,1);word(&mut input,u32::MAX as usize);
        let mut b=vec![];
        word(&mut b,input.len()|0x80000000);b.extend(input);text(&mut b,&reason);
        dst.write_all(&b).unwrap();
    }
}
