use serde_json::json;

fn main() {
    let fixture=include_str!(concat!(env!("CARGO_MANIFEST_DIR"),"/tests/it/window_commands.rs"));
    let mut base=Vec::new();
    for line in fixture.lines() {
        if let Some(raw)=line.trim().strip_prefix("let src = ") {
            base.push(serde_json::from_str::<String>(raw.trim_end_matches(';')).unwrap());
        }
    }
    assert_eq!(base.len(),2);
    let mut inputs=base.clone();
    for line in fixture.lines() {
        if let Some(pair)=line.trim().strip_prefix("(\"") {
            if let Some((raw,_))=pair.split_once("\", \"type-") {
                let cmd:String=serde_json::from_str(&format!("\"{raw}\"")).unwrap();
                inputs.push(base[0].replace("exitFullscreen()",&cmd));
            }
        }
    }
    let bad=fixture.split_once("src.replace(\"hideWindow()\", \"").unwrap().1.split_once("\"").unwrap().0;
    inputs.push(base[1].replace("hideWindow()",bad));
    assert_eq!(inputs.len(),8);
    for src in inputs {
        let (id,msg)=match contract::compile(&src) {
            Ok(_)=>(String::new(),String::new()),
            Err(e)=>(e.id,e.message),
        };
        println!("{}",json!([src,id,msg]));
    }
}
