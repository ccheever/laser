use std::{process::Command,path::Path,fs};
use serde_json::json;

fn main() {
    let exe=Path::new(env!("CARGO_TARGET_DIR")).join("release/contract");
    let root=env!("RUST_TREE");
    let src=include_str!(concat!(env!("CARGO_MANIFEST_DIR"),"/tests/it/migrate.rs"));
    let before=src.split_once("fn retired_spellings_are_reported_together").unwrap().1
        .split_once("let before = r#\"").unwrap().1.split_once("\"#;").unwrap().0;
    for (args,input) in [
        (vec![],None),(vec!["-h"],None),(vec!["--help"],None),(vec!["-"],None),
        (vec!["--bad"],None),(vec!["-h","app.contract"],None),
        (vec!["app.contract","second.contract"],None),(vec![""],None),
        (vec!["absent.contract"],None),
        (vec!["été.contract"],Some(before)),
        (vec!["same.contract"],Some("component App:\n  view:\n    text \"OK\"\n")),
        (vec!["bad.contract"],Some("component App\n  state =\n  view\n    text (\n")),
        (vec!["refuse.contract"],Some("component App:\n  state v = \"blue\"\n  view:\n    column --first=\"red\":\n      column --second=v\n")),
    ] {
        let file=args.first().copied().unwrap_or("");
        if let Some(text)=input { fs::write(file,text).unwrap(); }
        let out=Command::new(&exe).env("EXACT_ROOT",root).arg("migrate").args(&args).output().unwrap();
        let stdout=String::from_utf8(out.stdout).unwrap();
        let stderr=String::from_utf8(out.stderr).unwrap();
        let after=input.map(|_|fs::read_to_string(file).unwrap());
        let errors=input.map(|s|contract::CompileSession::new().migrate_path_source(Path::new(file),s)
            .err().unwrap_or_default().iter().map(|e|e.to_string()).collect::<Vec<_>>()).unwrap_or_default();
        let io=if input.is_none(){fs::read_to_string(file).err().unwrap().to_string()}else{String::new()};
        println!("{}",json!([args,input,after,errors,io,stdout,stderr,out.status.code().unwrap()]));
    }
}
