use exact_apple_tool::build::core_archive_recipe;
use select::SelectedPlan;
mod stock_pack;
mod k_pack;

// Share paths so even public I/O errors can be compared byte for byte.
// Observe the staging file after a refusal as well as after success.
fn compare_packs() {
    use std::fs;
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("pack");
    let archive = root.path().join("source.a");
    let builder = root.path().join("builder");
    let stage = root.path().join("stage");
    let staged = stage.join("host.a");
    let plan = contract::compile("component App:\n  view:\n    text \"Hi\"\n").unwrap();
    let selected = select::select_for_plan(&plan, &MacosAppConfig::defaults_for("hello"), true);
    fs::write(&archive,b"archive").unwrap();
    fs::write(&builder,b"builder").unwrap();
    fs::create_dir(&stage).unwrap();
    let mut count = 0;
    let snapshot = || (fs::read(dir.join("host.a")).ok(),fs::read(dir.join("host.json")).ok());
    for mode in 0..3 {
        let export = |original: bool| {
            if dir.exists() { fs::remove_dir_all(&dir).unwrap() }
            if mode == 1 { fs::create_dir(&dir).unwrap() }
            let input = if mode == 2 { root.path().join("absent") } else { archive.clone() };
            let result = if original { stock_pack::export } else { k_pack::export };
            (result(&builder, &dir, &selected, "link", &input),snapshot())
        };
        assert_eq!(export(true),export(false),"export {mode}");
        count += 1;
    }
    fs::remove_dir_all(&dir).unwrap();
    stock_pack::export(&builder,&dir,&selected,"link",&archive).unwrap();
    let original = fs::read(dir.join("host.json")).unwrap();
    let obj:serde_json::Value = serde_json::from_slice(&original).unwrap();
    let sequence = serde_json::to_vec(&[&obj["format"],&obj["builder"],&obj["recipe"],&obj["archive"]]).unwrap();
    let mut duplicate = br#"{"format":1,"#.to_vec();
    duplicate.extend_from_slice(&original[1..]);
    for (i,bytes) in [original.clone(),sequence,duplicate,b"{}".to_vec(),b"[".to_vec(),
        b"[1,\"b\",\"r\",\"a\"]".to_vec(),br#"{"extra":true}"#.to_vec(),
        b"[256,\"b\",\"r\",\"a\"]".to_vec(),vec![255]].into_iter().enumerate() {
        fs::write(dir.join("host.json"),bytes).unwrap();
        for link in ["link","other"] {
            let import = |original: bool| {
                if staged.exists() { fs::remove_file(&staged).unwrap() }
                let run = if original { stock_pack::import } else { k_pack::import };
                (run(&builder,&dir,&selected,link,&stage),fs::read(&staged).ok())
            };
            assert_eq!(import(true),import(false),"import {i} {link}");
            count += 1;
        }
    }
    fs::write(dir.join("host.json"),original).unwrap();
    for file in ["host.a","host.json"] {
        fs::remove_file(dir.join(file)).unwrap();
        assert_eq!(stock_pack::import(&builder,&dir,&selected,"link",&stage),
                   k_pack::import(&builder,&dir,&selected,"link",&stage));
        count += 1;
    }
    fs::write("pack_count",count.to_string()).unwrap();
}
