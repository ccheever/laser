#![allow(dead_code)]
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
#[path = "ad_session.rs"]
mod adapted;
#[path = "session.rs"]
mod original;
mod ops {
    pub mod feedback {
        pub mod identity {
            pub fn mint_uuid_v4() -> String {
                "minted".to_owned()
            }
            pub fn git_toplevel(_: &std::path::Path) -> Option<std::path::PathBuf> {
                None
            }
        }
    }
}
use serde_json::{json, Value};
use std::{env, fs, path::Path};

macro_rules! side{
 ($module:ident,$path:expr,$scenario:expr)=>{{
 let dir=$path;
 let root=$module::feedback_root(dir);
 let ptr=root.join("active-session");
 let _=fs::remove_dir_all(dir);
 fs::create_dir_all(&root).unwrap();
 if $scenario==1{fs::write(root.join("sessions"),"blocked").unwrap();}
 if $scenario==2{fs::create_dir(&ptr).unwrap();}
 match $module::begin_session(dir,Some("β".into())){
 Err(e)=>json!({"begin_error":e}),
 Ok(mut meta)=>{
 let id=meta.session_id.clone();
 let original=fs::read_to_string($module::session_dir(dir,&id).join("meta.json")).unwrap();
 let before=fs::read_to_string(&ptr).ok();
 if $scenario==3{fs::write(&ptr,"other").unwrap()}
 if $scenario==4{fs::write(&ptr,format!("\u{2003}{id} \n")).unwrap()}
 if $scenario==6{fs::write(&ptr,id.to_ascii_uppercase()).unwrap()}
 if $scenario==5{
 let file=$module::session_dir(dir,&id).join("meta.json");
 fs::remove_file(&file).unwrap();fs::create_dir(&file).unwrap();
 }
 let result=$module::seal_session(dir,&mut meta);
 let sealed=fs::read_to_string($module::session_dir(dir,&id).join("meta.json")).ok();
 json!([original,before,meta,result,sealed,fs::read_to_string(&ptr).ok()])
 }
 }
 }};
}

macro_rules! files {
    ($module:ident,$path:expr) => {{
        let dir = $path;
        let _ = fs::remove_dir_all(dir);
        let file = dir.join("sub").join("unusual β");
        let mut log = vec![];
        let lock = dir.join("locks").join("x");
        let fail: Result<usize, _> =
            $module::with_file_lock(&lock, || Err("callback failed".to_string()));
        log.push(json!(fail));
        log.push(json!($module::with_file_lock(&lock, || Ok(123))));
        log.push(json!($module::write_atomic(&file, b"first")));
        log.push(json!($module::write_atomic(&file, b"second")));
        assert_eq!(fs::read(&file).unwrap(), b"second");
        log.push(json!($module::write_atomic(&file.join("bad"), b"no")));
        log.push(json!($module::with_file_lock(&file.join("bad"), || Ok(1))));
        fs::remove_file(&file).unwrap();
        fs::create_dir(&file).unwrap();
        log.push(json!($module::write_atomic(&file, b"no")));
        log.push(json!($module::with_file_lock(&file, || Ok(1))));
        assert_eq!(fs::read_dir(file.parent().unwrap()).unwrap().count(), 1);
        log
    }};
}
fn setting(name: &str, v: Option<&str>) {
    if let Some(x) = v {
        env::set_var(name, x)
    } else {
        env::remove_var(name)
    }
}
fn main() {
    let cwd = env::current_dir().unwrap();
    let root = cwd.join("life");
    env::set_var("GIT_CEILING_DIRECTORIES", &cwd);
    env::set_var("GIT_CONFIG_GLOBAL", "/dev/null");
    env::set_var("GIT_CONFIG_NOSYSTEM", "1");
    if let Some(v) = env::args().nth(1) {
        fs::create_dir_all(&root).unwrap();
        let path = root.join("state");
        let lock = root.join("lock");
        let bytes = [42; 4096];
        let mut size = 0;
        let start = std::time::Instant::now();
        for _ in 0..20 {
            if v == "k" {
                adapted::with_file_lock(&lock, || adapted::write_atomic(&path, &bytes)).unwrap()
            } else {
                original::with_file_lock(&lock, || original::write_atomic(&path, &bytes)).unwrap()
            }
            size += fs::metadata(&path).unwrap().len();
        }
        println!("{} {size}", start.elapsed().as_nanos());
        return;
    }
    for sid in [None, Some("abc"), Some(""), Some("../bad")] {
        setting("EXACT3_FEEDBACK_SESSION", sid);
        for run in [None, Some(" \u{2003}"), Some(" task ")] {
            setting("EXPO_FEEDBACK_RUN_ID", run);
            for scenario in 0..7 {
                let expected: Value = side!(original, &root, scenario);
                let actual: Value = side!(adapted, &root, scenario);
                assert_eq!(actual, expected, "sid={sid:?} run={run:?} case={scenario}");
                println!("{}", json!([sid, run, scenario, expected]));
            }
        }
    }
    assert_eq!(files!(original, &root), files!(adapted, &root));
}
