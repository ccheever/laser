#[test]
fn aw_capture_store() {
    use crate::aw_bytes;
    let mut names=vec!["world","../x.y","a%2E","a.","","a-A_z09","🌍/é"];
    let ascii: String=(0..=127).map(char::from).collect();
    names.push(&ascii);
    let dir=std::env::temp_dir().join(format!("aw-probe-{}",std::process::id()));
    let s=SaveStore::open(&dir,"world").unwrap();
    for name in names {
        println!("AW aw_stem_case(name: {}, expected: {})",aw_bytes(name.as_bytes()),aw_bytes(stem(name).as_bytes()));
    }
    for slot in [0,1,2,9,10,100,u32::MAX] {
        let path=if slot==0 {s.save.clone()} else {s.aside_path(slot)};
        let suffix=path.file_name().unwrap().to_str().unwrap().strip_prefix("world").unwrap();
        println!("AW aw_suffix_case(slot: {slot}, expected: {})",aw_bytes(suffix.as_bytes()));
    }
    for (i,what) in ["be made","open its lock","take its lock","read its save","look for its set-aside save","read its set-aside save","write a save whole"].into_iter().enumerate() {
        let r=failure(Path::new("dir"),what,io::Error::other("reason")).0;
        println!("AW aw_failure_case(code: {}, expected: {})",i+1,aw_bytes(r.as_bytes()));
    }
    drop(s);
    fs::remove_dir_all(dir).unwrap();
}
