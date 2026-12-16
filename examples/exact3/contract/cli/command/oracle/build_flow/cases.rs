use std::{fs,process::Command};
#[path="abi/build_flow.rs"]
mod k;

fn main() {
    let bin=std::env::args().nth(1).unwrap();
    let dir=std::env::current_dir().unwrap().join("flow");
    fs::create_dir_all(&dir).unwrap();
    for source in [SOURCE.to_owned(),SOURCE.replace("button \"save\"","button widht=3 \"save\"")] {
        fs::write(dir.join("app.contract"),source).unwrap();
        let mut errors=Vec::new();
        let mut warnings=Vec::new();
        for errors_only in [false,true] {
            let mut cmd=Command::new(&bin);
            cmd.current_dir(&dir).args(["build","app.contract","--json"]);
            if errors_only {cmd.arg("--errors-only");}
            let reply=cmd.output().unwrap();
            assert!(reply.stderr.is_empty());
            if !errors_only {
                let items:Vec<serde_json::Value>=serde_json::from_slice(&reply.stdout).unwrap();
                for item in items {
                    let dst=if item["severity"]=="warning" {&mut warnings} else {&mut errors};
                    dst.extend(serde_json::to_vec(&item).unwrap());
                    dst.push(0);
                }
                assert!(!warnings.is_empty());
            }
            let mut dst=vec![0;reply.stdout.len()];
            let n=k::cli_build_report(&errors,&warnings,errors_only,&mut dst).unwrap();
            assert_eq!(n,reply.stdout.len() as i64);
            assert_eq!(dst,reply.stdout);
            assert_eq!(reply.status.code(),Some(i32::from(!errors.is_empty())));
            let text=|b:&[u8]|String::from_utf8(b.to_vec()).unwrap();
            println!("{}",serde_json::json!([text(&errors),text(&warnings),errors_only,text(&reply.stdout)]));
        }
    }
}
