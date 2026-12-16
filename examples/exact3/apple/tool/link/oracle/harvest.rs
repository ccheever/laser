use super::*;
use serde_json::json;

#[test]
fn harvest_link() {
    let dir = tempfile::tempdir().unwrap();
    let mut cases = Vec::new();
    for n in 0..8 {
        let (sim, native, account) = (n & 4 != 0, n & 2 != 0, n & 1 != 0);
        let mut args = Vec::new();
        let call = entitle_simulator_native_views(&mut args, &dir.path().join("Hello.app"),
            "org.exact.native", sim, native, account);
        if cfg!(target_os = "macos") { call.unwrap(); }
        cases.push(json!(["entitle", sim, native, account, !args.is_empty()]));
    }
    for (out, sdk) in [("target path", "/iPhone.sdk"), ("", ""), ("/a=b/🐦/", ".")] {
        let mut args = vec![];
        source_paths(&mut args, Path::new(out), sdk);
        let key = root().display().to_string();
        let normal = |args:Vec<String>| args.join("\0").replace(&key, "/checkout");
        cases.push(json!(["source",out,sdk,normal(args)]));
        let mut args = vec![];
        paths::link_paths(&mut args);
        cases.push(json!(["link",normal(args)]));
    }
    let path=dir.path().join("SDKSettings.json");
    let mut settings: Vec<String> = ["[","{","{}",r#"{"Version":"27.x"}"#,r#"{"Version":27}"#,
        r#"{"Version":"27.1","Version":"27.2"}"#,r#"{"Vers\u0069on":"27.1","a":[{}]}"#,
        r#"{"Version":"2\u0037.1"}"#,r#"["27.1"]"#,r#"["27.1",0]"#,r#"{"Version":"27.1"}x"#,
        r#"{"b":false,"Version":"27.1","a":{"x":[3.2,null]}}"#]
        .into_iter().map(String::from).collect();
    for version in ["26.5","27.0.2","27.1","27.10.1","28","0","27","+27.+1.x","27.",
        ".1","27..","","-1","4294967295","4294967296","27.4294967296","27.1.bad","27.01","27.0","26.4294967295"," 28"] {
        settings.push(json!({"Version":version}).to_string());
    }
    let mut seed=42u32;
    for _ in 0..30 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        settings.push(json!({"Version":format!("{}.{}.{}",24+seed%7,(seed>>12)%3,seed),"Ignored":[true,seed]}).to_string());
    }
    for data in settings {
        fs::write(&path,&data).unwrap();
        let answer=match paths::fold_sdk_source(dir.path().to_str().unwrap()){
            Ok(p)=>p.strip_prefix(root()).unwrap().display().to_string(),
            Err(Failure::Environment(e))=>e.strip_prefix(&format!("{}: ",path.display())).unwrap().to_owned(),
            Err(e)=>panic!("{e:?}")
        };
        cases.push(json!(["fold",data,answer]));
    }
    let data=dir.path().join("data");
    fs::create_dir(&data).unwrap();
    for bodies in [["1","2","3","4","5"],["","a\n","🍏","\0\u{1f}\t","\\\""]] {
        for (file,body) in ["page-1.json","page-2.json","page-3.json","page-4.json","search.json"].iter().zip(bodies){
            fs::write(data.join(file),body).unwrap();
        }
        cases.push(json!(["fixtures",bodies,paths::list_fixtures(dir.path()).unwrap()]));
    }
    for (sim,platform) in [(true,"simulator"),(false,"device")] {
        let home=PathBuf::from(std::env::var_os("EXACT_HOURLY_PRODUCTS").unwrap()).parent().unwrap().parent().unwrap().to_owned();
        let private=home.join(format!("prebuilt-apple-{platform}"));
        fs::create_dir_all(&private).unwrap();
        fs::write(private.join("stamp"),"private").unwrap();
        for (directory,piece) in [("rust","session"),("/absolute","shown"),("",""),("d/","inputs"),("a b","x/y")] {
            let p=paths::catalogue_archive(sim,directory,piece).unwrap();
            cases.push(json!(["archive",sim,directory,piece,p.display().to_string().replace(private.to_str().unwrap(),"/store")]));
        }
    }
    fs::write(std::env::var("LINK_VECTORS").unwrap(), serde_json::to_vec_pretty(&cases).unwrap()).unwrap();
}
