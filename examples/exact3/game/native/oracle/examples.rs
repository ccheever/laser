fn main(){
    keys();
    let root=std::env::temp_dir().join("shaders");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("ok"),b"test").unwrap();
    for (path,missing) in [(root.join("absent"),true),(root.join("ok"),false),(root,false)]{
        let status=match read(&path){Ok(Some(_))=>2,Ok(None)=>3,Err(_)=>5};
        println!("bundle {} {missing} {status}",status==2);
    }
    for size in [0,1,55,56,63,64,65,256]{
        let bytes=vec![0xbf;size];
        let hex=|v:&[u8]|if v.is_empty(){"-".into()}else{v.iter().map(|x|format!("{x:02x}")).collect::<String>()};
        let expected=hex(&sha256(&bytes));
        for p in [None,Some(""),Some(expected.as_str()),Some(&expected.to_uppercase()),Some(&"0".repeat(64))]{
            let code=match pin(&bytes,p){Ok(())=>0,Err(e) if e.contains("no Metal")=>1,Err(_)=>2};
            println!("pin {} {} {} {code}",hex(&bytes),p.is_some(),hex(p.unwrap_or("").as_bytes()));
        }
    }
}
