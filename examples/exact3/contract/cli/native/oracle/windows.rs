use serde_json::json;
use std::fs;
#[allow(dead_code)]
mod wire;
fn main(){
    let fixture=include_str!(concat!(env!("CARGO_MANIFEST_DIR"),"/tests/it/windows_shortcuts.rs"));
    let src=fixture.split_once("const SOURCE: &str = \"").unwrap().1.split_once("\";").unwrap().0.replace("\\\"", "\"");
    let file=contract_syntax::parse(src.as_str()).unwrap();
    let doc=wire::Doc::file(&file);
    let dir=std::env::current_dir().unwrap().join("window-case");
    let path=dir.join("app.contract");
    let mut manifests:Vec<_>=fixture.lines().filter_map(|s|Some(s.split_once("Some(r#\"")?.1.split_once("\"#")?.0)).collect();
    assert_eq!(manifests.len(),2);
    manifests.push("");
    for manifest in manifests {
        fs::create_dir_all(&dir).unwrap();
        fs::write(&path,&src).unwrap();
        if manifest.is_empty(){
            fs::create_dir_all(dir.join("windows")).unwrap();
            fs::write(dir.join("windows/Cargo.toml"),"").unwrap();
        }else{fs::write(dir.join("app.json"),manifest).unwrap();}
        let findings=contract::shortcut_findings(&path).unwrap();
        let mut expected=Vec::new();
        let mut add=|id:&str,span:contract_syntax::Span,text:&str|{
            let ix=doc.spans.iter().position(|s|s.line==span.line && s.col==span.col && s.end_col==span.end_col).unwrap();
            expected.extend(id.as_bytes());
            expected.push(0);
            expected.extend((ix as u32).to_le_bytes());
            expected.extend(text.as_bytes());
            expected.push(0);
        };
        for e in &findings{
            assert!(e.is_warning());
            add(&e.id,e.span,&e.message);
            for r in &e.related{add("",r.span,&r.note);}
        }
        println!("{}",json!([manifest,manifest.is_empty(),doc.data,expected,findings.len()]));
        fs::remove_dir_all(&dir).unwrap();
    }
}
