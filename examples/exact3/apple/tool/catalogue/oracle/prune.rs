struct Store { root:PathBuf, bytes:u64 }

fn prune_case(dir:&Path, rows:Vec<(String,i64,u32,Option<u64>)>, incoming:u64, budget:u64) {
    use std::os::unix::fs::MetadataExt;
    use std::time::{UNIX_EPOCH,Duration};
    let store=Store {root:dir.to_owned(),bytes:budget};
    fs::create_dir_all(dir).unwrap();
    for junk in [".pending","store.lock","README",&"r".repeat(64)] {
        fs::create_dir(dir.join(junk)).unwrap();
    }
    for (key,sec,nano,bytes) in &rows {
        let path=dir.join(key);
        fs::create_dir(&path).unwrap();
        if let Some(n)=bytes {File::create(path.join(ARCHIVE)).unwrap().set_len(*n).unwrap();}
        let t=if *sec>=0 { UNIX_EPOCH+Duration::from_secs(*sec as u64) }
              else { UNIX_EPOCH-Duration::from_secs(sec.unsigned_abs()) };
        File::open(&path).unwrap().set_modified(t+Duration::from_nanos(*nano as u64)).unwrap();
        let m=fs::metadata(&path).unwrap();
        assert_eq!((m.mtime(),m.mtime_nsec() as u32),(*sec,*nano));
    }
    store.prune(incoming).unwrap();
    for junk in [".pending","store.lock","README",&"r".repeat(64)] {
        assert!(dir.join(junk).is_dir());
    }
    let removed:Vec<_>=rows.iter().enumerate().filter_map(|(i,r)|
        (!dir.join(&r.0).try_exists().unwrap()).then_some(i)).collect();
    println!("{}",json!({"store":"prune","rows":rows,"incoming":incoming,"budget":budget,"removed":removed}));
    fs::remove_dir_all(dir).unwrap();
}

fn prune_cases() {
    let dir=Path::new("target").join(format!("at-evict-{}",std::process::id()));
    let example=include!("at_evict_inputs.in");
    for n in 0..example.len() {
        prune_case(&dir,example[..n].to_vec(),8,16);
    }
    for number in [0,1,2,3,4,5,6,7,8,9,10,14,15,16,17,30,31,32] {
        prune_case(&dir,vec![
            ("F".repeat(64), 3,1,Some(8)),("e".repeat(64),-2,998,Some(3)),
            ("A".repeat(64),3,0,Some(4)),("1".repeat(64),3,0,None),
            ("c".repeat(64),3,1,Some(1)),("b".repeat(64),3,1,Some(5)),
            ("d".repeat(64),-1,2,Some(7))],3,number);
    }
    for n in [254,255,256,257] {
        let rows=(0..n).rev().map(|i|(format!("{i:064x}"),42,0,Some(6))).collect();
        prune_case(&dir,rows,6,4096);
    }
    // An equal timestamp makes each of the 64 key positions decisive.
    let keys:Vec<_>=(0..64).map(|k|{
        let mut name="a".repeat(64);
        name.replace_range(k..k+1,"b");
        (name,7,1,Some(1))
    }).collect();
    for budget in [1,2,8,10,17,26,33,39,44,54,63,64,65] {
        prune_case(&dir,keys.clone(),1,budget);
    }
}
