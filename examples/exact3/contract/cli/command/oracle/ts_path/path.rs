use std::path::PathBuf;

fn main() {
    let dir=std::env::current_dir().unwrap().canonicalize().unwrap();
    for name in ["exact/ts-tools/bin","tools/bin","cache/exact/ts-tools/bin","h/.cache/exact/ts-tools/bin",
                 "p/.cache/exact/ts-tools/bin",".cache/exact/ts-tools/bin","δ/bin"] {
        std::fs::create_dir_all(name).unwrap();
        std::fs::write(PathBuf::from(name).join("exact-ts-build"),b"").unwrap();
    }
    let cases:Vec<[Option<String>;4]>=serde_json::from_str(include_str!("paths.json")).unwrap();
    for row in cases {
        let entries=["EXACT_TS_TOOLS_DIR","XDG_CACHE_HOME","HOME","USERPROFILE"];
        for (key,value) in entries.iter().zip(&row) {
            // This test executable is single-threaded.
            unsafe {
                if let Some(text)=value {std::env::set_var(key,text)}
                else {std::env::remove_var(key)}
            }
        }
        let path=driver().map(|p|p.strip_prefix(&dir).unwrap().to_owned());
        println!("{}",serde_json::json!([row,path]));
    }
}
