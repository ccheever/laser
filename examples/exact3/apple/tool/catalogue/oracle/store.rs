use std::{fs::{self,File},io::{self,Read}};

fn archive_case(base:&Path, key:&str, record:Option<&[u8]>, archive:Option<&[u8]>,
                record_fault:bool, archive_fault:bool) {
    let root=base.join(key);
    fs::create_dir(&root).unwrap();
    for (path, data, fault) in [(CHECKSUM,record,record_fault),(ARCHIVE,archive,archive_fault)] {
        if fault { fs::create_dir(root.join(path)).unwrap(); }
        else if let Some(bytes)=data { fs::write(root.join(path),bytes).unwrap(); }
    }
    let (result,hit)=match check(&root) {
        Ok(None)=>(0,None),Ok(Some(text))=>(3,Some(text)),
        Err(e) if e.kind()==io::ErrorKind::IsADirectory=>(4,None),
        Err(e)=>panic!("{e:?}"),
    };
    let status=|data:Option<&[u8]>,fault|if fault {3} else if data.is_some() {1} else {2};
    let sha=if !archive_fault && archive.is_some() {digest(&root.join(ARCHIVE)).unwrap()} else {String::new()};
    if let Some(text)=hit {assert_eq!(text,sha);}
    println!("{}",json!({"store":"check","key":key,"record_status":status(record,record_fault),
        "archive_status":status(archive,archive_fault),"record":record.unwrap_or_default(),
        "archive":archive.unwrap_or_default(),"sha":sha,"result":result}));
    fs::remove_dir_all(root).unwrap();
}

fn store_cases() {
    let base=Path::new("target").join(format!("at-store-{}",std::process::id()));
    fs::create_dir_all(&base).unwrap();
    let (key,original,damaged)=include!("at_store_inputs.in");
    let file=base.join(ARCHIVE);
    fs::write(&file,original).unwrap();
    let sha=digest(&file).unwrap();
    let record=format!("{key}\n{sha}");
    for data in [Some(&original[..]),Some(&damaged[..]),None] {
        archive_case(&base,&key,Some(record.as_bytes()),data,false,false);
    }
    for text in ["".to_string(),key.clone(),format!("{key}\n"),format!("{record}\n"),
                 format!("{key}\n{}",sha.to_uppercase()),format!("{}\n{sha}","b".repeat(64)),
                 format!("{key}\n{}",&sha[1..]), format!("{key}\n\n{sha}")] {
        archive_case(&base,&key,Some(text.as_bytes()),Some(original),false,false);
    }
    let mut binary=record.as_bytes().to_vec();
    binary[0]=255;
    archive_case(&base,&key,Some(&binary),Some(original),false,false);
    archive_case(&base,&key,None,Some(original),false,false);
    archive_case(&base,&key,None,Some(original),true,false);
    for text in [key.as_str(), "different",record.as_str()] {
        archive_case(&base,&key,Some(text.as_bytes()),None,false,true);
    }
    for n in [0usize,1,2,7,55,56,57,63,64,65,119,120,127,128,129,255,131071,131072,131073,262151] {
        let bytes:Vec<_>=(0..n).map(|i|i.wrapping_mul(37).wrapping_add(11) as u8).collect();
        fs::write(&file,&bytes).unwrap();
        println!("{}",json!({"store":"digest","length":n,"sha":digest(&file).unwrap()}));
    }
    for name in [key,"b".repeat(64),"c".repeat(64),"0123456789ABCDEF".repeat(4),
                 "a".repeat(63), "a".repeat(65), format!("{}g","b".repeat(63)),
                 format!("/{}","1".repeat(63)), format!("é{}","2".repeat(62)),
                 "00".into(),"FF".into(),"fF".into()] {
        for dir in ["","/","store","relative//","dir with spaces/β"] {
            println!("{}",json!({"store":"path","name":name,"root":dir,
                "valid":entry_key(std::ffi::OsStr::new(&name)),
                "lock":build_lock(Path::new(dir),&name)}));
        }
    }
    fs::remove_dir_all(base).unwrap();
}
