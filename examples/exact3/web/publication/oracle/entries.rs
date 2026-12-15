use exact_static_web::{build_embed,build_in_session,build_unmeasured,Build,EmbedBuild,Measure};
use std::{fs,path::PathBuf};

fn hex(s:&str)->String {
    s.bytes().map(|b|format!("{b:02x}")).collect()
}
fn main() {
    let root=PathBuf::from(std::env::var_os("RUST_TREE").unwrap());
    let work=std::env::temp_dir().join(format!("entry-{}",std::process::id()));
    fs::create_dir(&work).unwrap();
    let mut options=Build { app:work.join("missing"),out:work.join("site"),development:false,fragment:None };
    for fragment in [false,true] {
        options.fragment=fragment.then(||"x".into());
        for tag in [None, Some(""), Some("x-notes-embed"),Some("a-"),Some("font-face"),Some("notvalid"),Some("a-\0\t\n\r\\\"'"),Some("x-\u{80}é\u{301}"),Some("z-🌉")] {
            let embed=EmbedBuild{ custom_element:tag.map(String::from), ..Default::default() };
            let result=build_embed(&options,&embed);
            let d=&result.findings[0];
            let text=if d.id=="web.usage" {&d.message[..]} else {""};
            println!("u\t{}\t{}\t{}\t{}",fragment,tag.is_some(),hex(tag.unwrap_or("")),hex(text));
        }
    }
    for (app,frag) in [(work.join("missing"),Some("-")), (root.join("apps/hello"),Some("x){}body{display:none}")), (root.join("web/tests/fixtures/active"),None)] {
        options.app=app;
        options.fragment=frag.map(String::from);
        let result=build_unmeasured(&options);
        assert!(!options.out.exists());
        println!("d\t{}\t{}",result.findings.iter().map(|d|d.id.clone()).collect::<Vec<_>>().join(","),hex(&result.text));
    }
    options.app=work.join("app");
    options.development=true;
    fs::create_dir(&options.app).unwrap();
    fs::write(options.app.join("app.json"),r#"{"name":"Preview","app":{"id":"test.preview","name":"Preview"}}"#).unwrap();
    let entry=options.app.join("app.contract");
    let good="component App\n  view\n    text \"Ready\"\n";
    let bad="component App\n  view\n    text missing\n";
    fs::write(&entry,good).unwrap();
    let mut session=contract::CompileSession::new();
    for overlay in [bad,good] {
        session.set_contract_overlay(&entry,overlay);
        let result=build_in_session(&options,&mut session,Measure::RawOnly);
        println!("o\t{}\t{}\t{}",result.exit_code==0,options.out.exists(),result.receipt.input["inputs_sha256"].is_string());
        if overlay==bad {
            assert!(!options.out.exists());
            println!("d\t{}\t{}",result.findings.iter().map(|d|d.id.clone()).collect::<Vec<_>>().join(","),hex(&result.text));
        } else {
            assert!(fs::read_to_string(options.out.join("index.html")).unwrap().contains("Ready"));
        }
    }
    fs::remove_dir_all(work).unwrap();
}
