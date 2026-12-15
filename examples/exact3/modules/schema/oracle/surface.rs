// Graphs constructed through the plan API exercise the public release
// boundary, including empty selections. Compare the full byte streams.
use exact_module_schema::*;
fn main(){
    let app=std::env::temp_dir().join("surface-app");
    std::fs::create_dir(&app).unwrap();
    let mut plan=exact_plan::Plan::default();
    assert!(local::release(&app,&plan,Target::Ios).unwrap().is_none());
    std::fs::write(app.join("app.json"),r#"{"app":{"id":"shop"},"packages":["local/one","local/two"]}"#).unwrap();
    for name in ["two","one"]{
        let dir=app.join("modules").join(name);
        std::fs::create_dir_all(dir.join("ios")).unwrap();
        std::fs::write(dir.join("module.contract"),format!("module:\n  value {name}: boolean\n")).unwrap();
        std::fs::write(dir.join("ios/Source.swift"),name).unwrap();
    }
    for (key,pkg) in [("init","external"),("one","local/one"),("two","local/two"),("two","external")] {
        plan.add_view("app-view",(key,pkg),true,&[],"");
        let inspection=local::inspect(&app,&plan,Target::Ios).unwrap();
        println!("{}",serde_json::to_string(&inspection).unwrap());
        let release=local::release(&app,&plan,Target::Ios).unwrap();
        println!("{}",serde_json::to_string(&release).unwrap());
    }
    let toml="package_id='local/one'\nkind='app-local'\nslices=[]\nproviders=[]\n";
    for text in [toml,"","kind='app-local'","package_id='x'\nkind='bogus'"] {
        println!("{}",serde_json::to_string(&ModuleSchema::from_toml(text)).unwrap());
        println!("{}",serde_json::to_string(&ProtocolSchema::from_toml(text)).unwrap());
    }
    let reversed="</application><application>";
    let panics=std::panic::catch_unwind(||android::assemble_android_manifest(reversed,[])).is_err();
    assert!(panics);
    println!("{panics}");
    let bad=BundleContribution::AndroidManifestFragment{path:"bad.xml".into(),xml:"".into()};
    println!("{}",android::assemble_android_manifest(reversed,[&bad]).unwrap_err());
    std::fs::remove_dir_all(app).unwrap();
}
